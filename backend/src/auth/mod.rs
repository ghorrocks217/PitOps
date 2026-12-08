use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::{
    Extension, Json, Router,
    extract::State,
    http::{Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use rand::{RngCore, rngs::OsRng};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

const SESSION_DURATION_SECONDS: i64 = 60 * 60 * 24 * 30;

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    token_hash: String,
}

#[derive(Debug, sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    display_name: String,
    password_hash: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub display_name: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

pub fn routes(pool: PgPool) -> Router<PgPool> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route(
            "/me",
            get(me).route_layer(middleware::from_fn_with_state(pool.clone(), require_auth)),
        )
        .route(
            "/logout",
            post(logout).route_layer(middleware::from_fn_with_state(pool.clone(), require_auth)),
        )
}

fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);

    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| error.to_string())
}

fn verify_password(password: &str, stored_hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(stored_hash) else {
        return false;
    };

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

fn generate_session_token() -> String {
    let mut bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn hash_session_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn session_cookie(token: &str) -> String {
    let secure = std::env::var("COOKIE_SECURE")
        .map(|value| value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let secure_flag = if secure { "; Secure" } else { "" };

    format!(
        "pitops_session={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_DURATION_SECONDS}{secure_flag}"
    )
}

fn clear_session_cookie() -> String {
    let secure = std::env::var("COOKIE_SECURE")
        .map(|value| value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let secure_flag = if secure { "; Secure" } else { "" };

    format!("pitops_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_flag}")
}

fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

pub async fn register(
    State(pool): State<PgPool>,
    Json(payload): Json<RegisterRequest>,
) -> Response {
    let email = payload.email.trim().to_lowercase();
    let display_name = payload.display_name.trim();

    if !email.contains('@') || email.len() > 255 {
        return error_response(StatusCode::BAD_REQUEST, "Invalid email address");
    }

    if display_name.is_empty() || display_name.len() > 120 {
        return error_response(StatusCode::BAD_REQUEST, "Invalid display name");
    }

    if payload.password.len() < 12 || payload.password.len() > 128 {
        return error_response(
            StatusCode::BAD_REQUEST,
            "Password must be between 12 and 128 bytes",
        );
    }

    let password_hash = match hash_password(&payload.password) {
        Ok(hash) => hash,
        Err(error) => {
            tracing::error!("Password hashing failed: {error}");
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create account",
            );
        }
    };

    let token = generate_session_token();
    let token_hash = hash_session_token(&token);

    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::error!("Registration transaction failed: {error}");
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create account",
            );
        }
    };

    let user = sqlx::query_as::<_, UserRow>(
        r#"
        INSERT INTO users (email, display_name, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, email, display_name, password_hash
        "#,
    )
    .bind(&email)
    .bind(display_name)
    .bind(&password_hash)
    .fetch_one(&mut *tx)
    .await;

    let user = match user {
        Ok(user) => user,
        Err(error) => {
            if error
                .as_database_error()
                .and_then(|database_error| database_error.code())
                .as_deref()
                == Some("23505")
            {
                return error_response(StatusCode::CONFLICT, "Email is already registered");
            }

            tracing::error!("User registration failed: {error}");
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create account",
            );
        }
    };

    let session_result = sqlx::query(
        r#"
        INSERT INTO sessions (user_id, token_hash, expires_at)
        VALUES ($1, $2, NOW() + INTERVAL '30 days')
        "#,
    )
    .bind(user.id)
    .bind(&token_hash)
    .execute(&mut *tx)
    .await;

    if let Err(error) = session_result {
        tracing::error!("Session creation failed: {error}");
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create session",
        );
    }

    if let Err(error) = tx.commit().await {
        tracing::error!("Registration commit failed: {error}");
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create account",
        );
    }

    (
        StatusCode::CREATED,
        [(header::SET_COOKIE, session_cookie(&token))],
        Json(json!({
            "user": {
                "id": user.id,
                "email": user.email,
                "display_name": user.display_name
            }
        })),
    )
        .into_response()
}

pub async fn login(State(pool): State<PgPool>, Json(payload): Json<LoginRequest>) -> Response {
    let email = payload.email.trim().to_lowercase();

    let user = match sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, email, display_name, password_hash
        FROM users
        WHERE LOWER(email) = $1
        "#,
    )
    .bind(&email)
    .fetch_optional(&pool)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => {
            return error_response(StatusCode::UNAUTHORIZED, "Invalid email or password");
        }
        Err(error) => {
            tracing::error!("Login lookup failed: {error}");
            return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Could not log in");
        }
    };

    let Some(stored_hash) = user.password_hash.as_deref() else {
        return error_response(StatusCode::UNAUTHORIZED, "Invalid email or password");
    };

    if !verify_password(&payload.password, stored_hash) {
        return error_response(StatusCode::UNAUTHORIZED, "Invalid email or password");
    }

    let token = generate_session_token();
    let token_hash = hash_session_token(&token);

    if let Err(error) = sqlx::query(
        r#"
        INSERT INTO sessions (user_id, token_hash, expires_at)
        VALUES ($1, $2, NOW() + INTERVAL '30 days')
        "#,
    )
    .bind(user.id)
    .bind(&token_hash)
    .execute(&pool)
    .await
    {
        tracing::error!("Session creation failed: {error}");
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create session",
        );
    }

    (
        StatusCode::OK,
        [(header::SET_COOKIE, session_cookie(&token))],
        Json(json!({
            "user": {
                "id": user.id,
                "email": user.email,
                "display_name": user.display_name
            }
        })),
    )
        .into_response()
}

pub async fn require_auth(
    State(pool): State<PgPool>,
    mut request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    let token = request
        .headers()
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|cookies| {
            cookies.split(';').find_map(|cookie| {
                let (name, value) = cookie.trim().split_once('=')?;
                (name == "pitops_session").then_some(value.to_string())
            })
        });

    let Some(token) = token else {
        return error_response(StatusCode::UNAUTHORIZED, "Authentication required");
    };

    let token_hash = hash_session_token(&token);

    let user = match sqlx::query_as::<_, UserRow>(
        r#"
        SELECT u.id, u.email, u.display_name, u.password_hash
        FROM sessions s
        INNER JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = $1
          AND s.expires_at > NOW()
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(&pool)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => {
            return error_response(StatusCode::UNAUTHORIZED, "Invalid or expired session");
        }
        Err(error) => {
            tracing::error!("Session validation failed: {error}");
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "Authentication service unavailable",
            );
        }
    };

    let authenticated_user = AuthenticatedUser {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        token_hash,
    };

    request.extensions_mut().insert(authenticated_user);

    next.run(request).await
}

pub async fn me(Extension(user): Extension<AuthenticatedUser>) -> Json<serde_json::Value> {
    Json(json!({
        "user": {
            "id": user.id,
            "email": user.email,
            "display_name": user.display_name
        }
    }))
}

pub async fn logout(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Response {
    if let Err(error) = sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(&user.token_hash)
        .execute(&pool)
        .await
    {
        tracing::error!("Session revocation failed: {error}");
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "Could not log out");
    }

    (
        StatusCode::OK,
        [(header::SET_COOKIE, clear_session_cookie())],
        Json(json!({ "message": "Logged out" })),
    )
        .into_response()
}
