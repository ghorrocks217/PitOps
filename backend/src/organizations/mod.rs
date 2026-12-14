use anyhow::{Result, bail, ensure};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
pub enum OrganizationRole {
    Owner,
    Admin,
    Member,
}

impl OrganizationRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Member => "member",
        }
    }
}

pub struct OrganizationRepository;

impl OrganizationRepository {
    pub async fn create(
        pool: &PgPool,
        creator_id: Uuid,
        name: &str,
        slug: &str,
    ) -> Result<Organization> {
        ensure!(!name.trim().is_empty(), "Organization name cannot be empty");
        ensure!(!slug.trim().is_empty(), "Organization slug cannot be empty");

        let slug = slug.trim().to_lowercase();

        ensure!(
            slug.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "Slug may only contain lowercase letters, numbers, and hyphens"
        );

        let mut tx = pool.begin().await?;

        let organization = sqlx::query_as::<_, Organization>(
            r#"
            INSERT INTO organizations (name, slug)
            VALUES ($1, $2)
            RETURNING id, name, slug, created_at
            "#,
        )
        .bind(name.trim())
        .bind(&slug)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO organization_memberships
                (organization_id, user_id, role)
            VALUES ($1, $2, 'owner')
            "#,
        )
        .bind(organization.id)
        .bind(creator_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(organization)
    }

    pub async fn get_by_id(pool: &PgPool, organization_id: Uuid) -> Result<Option<Organization>> {
        let organization = sqlx::query_as::<_, Organization>(
            r#"
            SELECT id, name, slug, created_at
            FROM organizations
            WHERE id = $1
            "#,
        )
        .bind(organization_id)
        .fetch_optional(pool)
        .await?;

        Ok(organization)
    }

    pub async fn list_for_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Organization>> {
        let organizations = sqlx::query_as::<_, Organization>(
            r#"
            SELECT o.id, o.name, o.slug, o.created_at
            FROM organizations o
            INNER JOIN organization_memberships om
                ON om.organization_id = o.id
            WHERE om.user_id = $1
            ORDER BY o.name
            "#,
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

        Ok(organizations)
    }

    pub async fn add_member(
        pool: &PgPool,
        actor_id: Uuid,
        organization_id: Uuid,
        user_id: Uuid,
        role: OrganizationRole,
    ) -> Result<()> {
        let actor_role = Self::get_member_role(pool, organization_id, actor_id).await?;

        ensure!(
            actor_role == "owner" || actor_role == "admin",
            "You do not have permission to manage organization members"
        );

        if !matches!(role, OrganizationRole::Member) {
            ensure!(
                actor_role == "owner",
                "Only organization owners can assign owner or admin roles"
            );
        }

        sqlx::query(
            r#"
            INSERT INTO organization_memberships
                (organization_id, user_id, role)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(organization_id)
        .bind(user_id)
        .bind(role.as_str())
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn remove_member(
        pool: &PgPool,
        actor_id: Uuid,
        organization_id: Uuid,
        user_id: Uuid,
    ) -> Result<()> {
        let actor_role = Self::get_member_role(pool, organization_id, actor_id).await?;

        ensure!(
            actor_role == "owner" || actor_role == "admin",
            "You do not have permission to manage organization members"
        );

        let target_role = Self::get_member_role(pool, organization_id, user_id).await?;

        ensure!(
            target_role != "owner" || actor_role == "owner",
            "Only an owner can remove another owner"
        );

        if target_role == "owner" {
            let owner_count: i64 = sqlx::query_scalar(
                r#"
                SELECT COUNT(*)
                FROM organization_memberships
                WHERE organization_id = $1
                  AND role = 'owner'
                "#,
            )
            .bind(organization_id)
            .fetch_one(pool)
            .await?;

            ensure!(owner_count > 1, "Cannot remove the last organization owner");
        }

        sqlx::query(
            r#"
            DELETE FROM organization_memberships
            WHERE organization_id = $1 AND user_id = $2
            "#,
        )
        .bind(organization_id)
        .bind(user_id)
        .execute(pool)
        .await?;

        Ok(())
    }

    async fn get_member_role(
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
