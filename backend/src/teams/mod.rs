use anyhow::{Result, bail, ensure};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Team {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub frc_number: i32,
    pub name: String,
    pub nickname: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
pub enum TeamRole {
    Admin,
    Mentor,
    Student,
    Viewer,
}

impl TeamRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Mentor => "mentor",
            Self::Student => "student",
            Self::Viewer => "viewer",
        }
    }
}

pub struct TeamRepository;

impl TeamRepository {
    pub async fn create(
        pool: &PgPool,
        creator_id: Uuid,
        organization_id: Uuid,
        frc_number: i32,
        name: &str,
        nickname: Option<&str>,
    ) -> Result<Team> {
        ensure!(frc_number > 0, "FRC team number must be positive");
        ensure!(!name.trim().is_empty(), "Team name cannot be empty");

        let actor_role = Self::get_organization_role(pool, organization_id, creator_id).await?;

        ensure!(
            actor_role == "owner" || actor_role == "admin",
            "Only organization owners and admins can register teams"
        );

        let mut tx = pool.begin().await?;

        let team = sqlx::query_as::<_, Team>(
            r#"
            INSERT INTO teams
                (organization_id, frc_number, name, nickname)
            VALUES ($1, $2, $3, $4)
            RETURNING
                id,
                organization_id,
                frc_number,
                name,
                nickname,
                created_at
            "#,
        )
        .bind(organization_id)
        .bind(frc_number)
        .bind(name.trim())
        .bind(nickname.map(str::trim).filter(|s| !s.is_empty()))
        .fetch_one(&mut *tx)
        .await?;

        // The creator automatically becomes a team owner.
        sqlx::query(
            r#"
            INSERT INTO team_memberships (team_id, user_id, role)
            VALUES ($1, $2, 'owner')
            "#,
        )
        .bind(team.id)
        .bind(creator_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(team)
    }

    pub async fn get_by_id(pool: &PgPool, team_id: Uuid) -> Result<Option<Team>> {
        let team = sqlx::query_as::<_, Team>(
            r#"
            SELECT
                id,
                organization_id,
                frc_number,
                name,
                nickname,
                created_at
            FROM teams
            WHERE id = $1
            "#,
        )
        .bind(team_id)
        .fetch_optional(pool)
        .await?;

        Ok(team)
    }

    pub async fn list_for_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Team>> {
        let teams = sqlx::query_as::<_, Team>(
            r#"
            SELECT
                t.id,
                t.organization_id,
                t.frc_number,
                t.name,
                t.nickname,
                t.created_at
            FROM teams t
            INNER JOIN team_memberships tm
                ON tm.team_id = t.id
            WHERE tm.user_id = $1
            ORDER BY t.frc_number
            "#,
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

        Ok(teams)
    }

    pub async fn add_member(
        pool: &PgPool,
        actor_id: Uuid,
        team_id: Uuid,
        user_id: Uuid,
        role: TeamRole,
    ) -> Result<()> {
        let actor_role = Self::get_team_role(pool, team_id, actor_id).await?;

        ensure!(
            actor_role == "owner" || actor_role == "admin",
            "Only team owners and admins can manage team members"
        );

        // A team member must also belong to the parent organization.
        let organization_id: Uuid =
            sqlx::query_scalar("SELECT organization_id FROM teams WHERE id = $1")
                .bind(team_id)
                .fetch_optional(pool)
                .await?
                .ok_or_else(|| anyhow::anyhow!("Team does not exist"))?;

        let is_organization_member: bool = sqlx::query_scalar(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM organization_memberships
                WHERE organization_id = $1
                  AND user_id = $2
            )
            "#,
        )
        .bind(organization_id)
        .bind(user_id)
        .fetch_one(pool)
        .await?;

        ensure!(
            is_organization_member,
            "User must belong to the organization before joining its team"
        );

        sqlx::query(
            r#"
            INSERT INTO team_memberships (team_id, user_id, role)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(team_id)
        .bind(user_id)
        .bind(role.as_str())
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn remove_member(
        pool: &PgPool,
        actor_id: Uuid,
        team_id: Uuid,
        user_id: Uuid,
    ) -> Result<()> {
        let actor_role = Self::get_team_role(pool, team_id, actor_id).await?;

        ensure!(
            actor_role == "owner" || actor_role == "admin",
            "Only team owners and admins can manage team members"
        );

        let target_role = Self::get_team_role(pool, team_id, user_id).await?;

        ensure!(
            target_role != "owner" || actor_role == "owner",
            "Only a team owner can remove another owner"
        );

        if target_role == "owner" {
            let owner_count: i64 = sqlx::query_scalar(
                r#"
                SELECT COUNT(*)
                FROM team_memberships
                WHERE team_id = $1 AND role = 'owner'
                "#,
            )
            .bind(team_id)
            .fetch_one(pool)
            .await?;

            ensure!(owner_count > 1, "Cannot remove the last team owner");
        }

        sqlx::query(
            r#"
            DELETE FROM team_memberships
            WHERE team_id = $1 AND user_id = $2
            "#,
        )
        .bind(team_id)
        .bind(user_id)
        .execute(pool)
        .await?;

        Ok(())
    }

    async fn get_team_role(pool: &PgPool, team_id: Uuid, user_id: Uuid) -> Result<String> {
        let role = sqlx::query_scalar::<_, String>(
            r#"
            SELECT role
            FROM team_memberships
            WHERE team_id = $1 AND user_id = $2
            "#,
        )
        .bind(team_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        match role {
            Some(role) => Ok(role),
            None => bail!("User is not a member of this team"),
        }
    }

    async fn get_organization_role(
        pool: &PgPool,
        organization_id: Uuid,
        user_id: Uuid,
    ) -> Result<String> {
        let role = sqlx::query_scalar::<_, String>(
            r#"
            SELECT role
            FROM organization_memberships
            WHERE organization_id = $1 AND user_id = $2
            "#,
        )
        .bind(organization_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        match role {
            Some(role) => Ok(role),
            None => bail!("User is not a member of this organization"),
        }
    }
}
