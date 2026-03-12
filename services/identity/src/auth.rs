use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{Duration, Utc};
use redis::AsyncCommands;
use sqlx::{PgPool, Row};
use tracing::warn;
use uuid::Uuid;

use crate::{
    config::IdentityConfig,
    jwks::JwtKeys,
    models::{LoginRequest, RefreshRequest, SignupRequest, TokenPair},
    rate_limit::rate_limit_simple,
    security,
};

#[derive(Clone)]
pub struct AppState {
    pub cfg: IdentityConfig,
    pub db: PgPool,
    pub redis: redis::Client,
    pub jwt: JwtKeys,
}

fn get_ip(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string())
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

pub async fn signup(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SignupRequest>,
) -> impl IntoResponse {
    let ip = get_ip(&headers);
    let login = req.email.clone();

    let mut redis_conn = match st.redis.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(e) => {
            warn!(error = %e, "Redis unavailable");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": "redis_unavailable" })),
            )
                .into_response();
        }
    };

    let rl_key = format!(
        "rl:signup:{}",
        ip.clone().unwrap_or_else(|| "unknown".to_string())
    );
    if let Ok(false) = rate_limit_simple(&mut redis_conn, &rl_key, 20, 60).await {
        return (StatusCode::TOO_MANY_REQUESTS, "rate_limited").into_response();
    }

    let password_hash = match security::hash_password(&st.cfg, &req.password) {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let mut tx = match st.db.begin().await {
        Ok(t) => t,
        Err(e) => {
            warn!(error = %e, "Database unavailable");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": "database_unavailable" })),
            )
                .into_response();
        }
    };

    let user_id: Uuid =
        match sqlx::query_scalar("insert into vow.users (email) values ($1) returning id")
            .bind(&login)
            .fetch_one(&mut *tx)
            .await
        {
            Ok(id) => id,
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };

    // Single source of truth for credentials: vow.authentication (used by Login).
    if sqlx::query(
        "insert into vow.authentication (user_id, login, password_hash) values ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(&login)
    .bind(password_hash)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let sess_id: Uuid = match sqlx::query_scalar(
        "insert into identity.sessions (user_id, device_id, user_agent, ip) values ($1, $2, $3, $4::inet) returning id"
    )
        .bind(user_id)
        .bind(req.device_id)
        .bind(user_agent(&headers))
        .bind(ip)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(id) => id,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let refresh_token = security::generate_refresh_token();
    let refresh_hash = match security::refresh_token_hash(&st.cfg, &refresh_token) {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let expires_at = Utc::now() + Duration::seconds(st.cfg.refresh_token_ttl_seconds);

    if let Err(e) = sqlx::query("insert into identity.refresh_tokens (session_id, user_id, token_hash, expires_at) values ($1, $2, $3, $4)")
        .bind(sess_id)
        .bind(user_id)
        .bind(refresh_hash)
        .bind(expires_at)
        .execute(&mut *tx)
        .await
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to insert refresh token: {}", e),
        )
        .into_response();
    }

    if tx.commit().await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let (access_token, expires_in) =
        match security::sign_access_token(&st.cfg, &st.jwt.encoding, user_id, sess_id) {
            Ok(v) => v,
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };

    Json(TokenPair {
        access_token,
        refresh_token,
        expires_in,
    })
    .into_response()
}

pub async fn login(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let ip = get_ip(&headers);
    let mut redis_conn = match st.redis.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(e) => {
            warn!(error = %e, "Redis unavailable");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": "redis_unavailable" })),
            )
                .into_response();
        }
    };

    let rl_key = format!(
        "rl:login:{}",
        ip.clone().unwrap_or_else(|| "unknown".to_string())
    );
    if let Ok(false) = rate_limit_simple(&mut redis_conn, &rl_key, 30, 60).await {
        return (StatusCode::TOO_MANY_REQUESTS, "rate_limited").into_response();
    }

    // Credentials are stored in vow.authentication (shared with app); Identity validates and issues tokens.
    let row_result =
        sqlx::query("select user_id, password_hash from vow.authentication where login = $1")
            .bind(&req.login)
            .fetch_optional(&st.db)
            .await;

    let row = match row_result {
        Ok(Some(r)) => r,
        Ok(None) => {
            let _: () = redis_conn
                .set_ex::<_, _, ()>(
                    format!("login_attempt:{}", ip.clone().unwrap_or_default()),
                    1,
                    60,
                )
                .await
                .unwrap_or(());
            return (StatusCode::UNAUTHORIZED, "invalid_credentials").into_response();
        }
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let user_id: Uuid = match row.try_get("user_id") {
        Ok(uid) => uid,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let password_hash: String = match row.try_get("password_hash") {
        Ok(ph) => ph,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    // Support both Argon2 (native Identity hashes) and legacy MD5 hashes from db/insert-data.sql.
    // For seeded users created by insert-data.sql, the default password is the local-part of the email (before '@').
    let ok = if security::is_argon2_hash(&password_hash) {
        security::verify_password(&st.cfg, &req.password, &password_hash).unwrap_or_default()
    } else {
        // Legacy MD5 path: compare with md5(password || 'vow_salt_2024').
        let expected_md5 = security::legacy_md5_hash_for_seed(&req.password);
        if expected_md5 == password_hash {
            // On first successful legacy login, migrate the hash to Argon2 for future logins.
            if let Ok(new_hash) = security::hash_password(&st.cfg, &req.password) {
                let _ = sqlx::query(
                    "update vow.authentication set password_hash = $1 where user_id = $2",
                )
                .bind(&new_hash)
                .bind(user_id)
                .execute(&st.db)
                .await;
            }
            true
        } else {
            false
        }
    };

    let _ = sqlx::query(
        "insert into identity.login_attempts (login, ip, success) values ($1, $2::inet, $3)",
    )
    .bind(&req.login)
    .bind(ip.clone())
    .bind(ok)
    .execute(&st.db)
    .await;

    if !ok {
        return (StatusCode::UNAUTHORIZED, "invalid_credentials").into_response();
    }

    let mut tx = match st.db.begin().await {
        Ok(t) => t,
        Err(e) => {
            warn!(error = %e, "Database unavailable");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": "database_unavailable" })),
            )
                .into_response();
        }
    };

    let sess_id: Uuid = match sqlx::query_scalar(
        "insert into identity.sessions (user_id, device_id, user_agent, ip) values ($1, $2, $3, $4::inet) returning id"
    )
    .bind(user_id)
    .bind(req.device_id.clone())
    .bind(user_agent(&headers))
    .bind(ip.clone())
    .fetch_one(&mut *tx)
    .await
    {
        Ok(id) => id,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let refresh_token = security::generate_refresh_token();
    let refresh_hash = match security::refresh_token_hash(&st.cfg, &refresh_token) {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    let expires_at = Utc::now() + Duration::seconds(st.cfg.refresh_token_ttl_seconds);

    if sqlx::query("insert into identity.refresh_tokens (session_id, user_id, token_hash, expires_at) values ($1, $2, $3, $4)")
        .bind(sess_id)
        .bind(user_id)
        .bind(refresh_hash)
        .bind(expires_at)
        .execute(&mut *tx)
        .await.is_err()
    {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    if tx.commit().await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let (access_token, expires_in) =
        match security::sign_access_token(&st.cfg, &st.jwt.encoding, user_id, sess_id) {
            Ok(v) => v,
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };

    Json(TokenPair {
        access_token,
        refresh_token,
        expires_in,
    })
    .into_response()
}

pub async fn refresh(
    State(st): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> impl IntoResponse {
    let token_hash = match security::refresh_token_hash(&st.cfg, &req.refresh_token) {
        Ok(h) => h,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };

    let mut tx = match st.db.begin().await {
        Ok(t) => t,
        Err(e) => {
            warn!(error = %e, "Database unavailable");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "error": "database_unavailable" })),
            )
                .into_response();
        }
    };

    let row_result = sqlx::query("select id, session_id, user_id, revoked_at, reuse_detected_at, expires_at from identity.refresh_tokens where token_hash = $1")
        .bind(token_hash)
        .fetch_optional(&mut *tx)
        .await;

    let row = match row_result {
        Ok(Some(r)) => r,
        Ok(None) => return (StatusCode::UNAUTHORIZED, "invalid_refresh").into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let id: Uuid = row.try_get("id").unwrap_or_default();
    let session_id: Uuid = row.try_get("session_id").unwrap_or_default();
    let user_id: Uuid = row.try_get("user_id").unwrap_or_default();
    let revoked_at: Option<chrono::DateTime<Utc>> = row.try_get("revoked_at").ok();
    let reuse_detected_at: Option<chrono::DateTime<Utc>> = row.try_get("reuse_detected_at").ok();
    let expires_at: chrono::DateTime<Utc> = row.try_get("expires_at").unwrap_or(Utc::now());

    if expires_at < Utc::now() {
        return (StatusCode::UNAUTHORIZED, "expired_refresh").into_response();
    }

    if revoked_at.is_some() || reuse_detected_at.is_some() {
        let _ = sqlx::query("update identity.refresh_tokens set reuse_detected_at = coalesce(reuse_detected_at, now()) where id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await;

        let _ = sqlx::query(
            "update identity.sessions set revoked_at = coalesce(revoked_at, now()) where id = $1",
        )
        .bind(session_id)
        .execute(&mut *tx)
        .await;

        let _ = sqlx::query("update identity.refresh_tokens set revoked_at = coalesce(revoked_at, now()) where session_id = $1")
            .bind(session_id)
            .execute(&mut *tx)
            .await;

        let _ = tx.commit().await;
        return (StatusCode::UNAUTHORIZED, "refresh_reuse_detected").into_response();
    }

    let _ = sqlx::query("update identity.refresh_tokens set revoked_at = now() where id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await;

    let new_refresh = security::generate_refresh_token();
    let new_hash = match security::refresh_token_hash(&st.cfg, &new_refresh) {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let new_expires = Utc::now() + Duration::seconds(st.cfg.refresh_token_ttl_seconds);

    let _ = sqlx::query("insert into identity.refresh_tokens (session_id, user_id, token_hash, rotated_from, expires_at) values ($1, $2, $3, $4, $5)")
        .bind(session_id)
        .bind(user_id)
        .bind(new_hash)
        .bind(id)
        .bind(new_expires)
        .execute(&mut *tx)
        .await;

    let _ = sqlx::query("update identity.sessions set last_seen_at = now() where id = $1")
        .bind(session_id)
        .execute(&mut *tx)
        .await;

    if tx.commit().await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let (access_token, expires_in) =
        match security::sign_access_token(&st.cfg, &st.jwt.encoding, user_id, session_id) {
            Ok(v) => v,
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };

    Json(TokenPair {
        access_token,
        refresh_token: new_refresh,
        expires_in,
    })
    .into_response()
}

pub async fn logout(
    State(st): State<AppState>,
    user_id: Uuid,
    session_id: Uuid,
) -> impl IntoResponse {
    let _ = sqlx::query(
        "update identity.sessions set revoked_at = now() where id = $1 and user_id = $2",
    )
    .bind(session_id)
    .bind(user_id)
    .execute(&st.db)
    .await;

    let _ = sqlx::query("update identity.refresh_tokens set revoked_at = now() where session_id = $1 and user_id = $2")
        .bind(session_id)
        .bind(user_id)
        .execute(&st.db)
        .await;

    (StatusCode::OK, Json(serde_json::json!({ "ok": true })))
}
