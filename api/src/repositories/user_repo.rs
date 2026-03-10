//! vow.users repository. Location geography returned as WKT text.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::User;

/// Fetch user by id. Location selected as ST_AsText(location).
pub async fn get_user_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query_as::<_, User>(
        r#"
        SELECT id, email, phone_number, is_verified, account_status,
               ST_AsText(location) as location, is_deleted, created_at, updated_at
        FROM vow.users WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

/// Batch load users by ids; returns rows in the order of the input ids (missing ids omitted).
pub async fn get_users_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<User>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, User>(
        r#"
        SELECT id, email, phone_number, is_verified, account_status,
               ST_AsText(location) as location, is_deleted, created_at, updated_at
        FROM vow.users WHERE id = ANY($1) AND is_deleted = false
        "#,
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    // Preserve order of input ids
    let map: std::collections::HashMap<Uuid, User> = rows.into_iter().map(|u| (u.id, u)).collect();
    let ordered: Vec<User> = ids.iter().filter_map(|id| map.get(id).cloned()).collect();
    Ok(ordered)
}

/// Update a user's email (and updated_at). Returns the updated user.
pub async fn update_email(
    pool: &PgPool,
    id: Uuid,
    email: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        UPDATE vow.users
        SET email = $2, updated_at = now()
        WHERE id = $1 AND is_deleted = false
        RETURNING id, email, phone_number, is_verified, account_status,
                  ST_AsText(location) as location, is_deleted, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(email)
    .fetch_one(pool)
    .await
}

/// Update a user's phone number (and updated_at). Returns the updated user.
pub async fn update_phone_number(
    pool: &PgPool,
    id: Uuid,
    phone_number: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        UPDATE vow.users
        SET phone_number = $2, updated_at = now()
        WHERE id = $1 AND is_deleted = false
        RETURNING id, email, phone_number, is_verified, account_status,
                  ST_AsText(location) as location, is_deleted, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(phone_number)
    .fetch_one(pool)
    .await
}

/// Update a user's location from WKT (SRID 4326) or clear it when wkt is None.
pub async fn update_location(
    pool: &PgPool,
    id: Uuid,
    location_wkt: Option<&str>,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        UPDATE vow.users
        SET location = CASE
              WHEN $2 IS NULL THEN NULL
              ELSE ST_GeogFromText($2)
            END,
            updated_at = now()
        WHERE id = $1 AND is_deleted = false
        RETURNING id, email, phone_number, is_verified, account_status,
                  ST_AsText(location) as location, is_deleted, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(location_wkt)
    .fetch_one(pool)
    .await
}

/// Clear a user's email (set to NULL) and return the updated user.
pub async fn clear_email(pool: &PgPool, id: Uuid) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        UPDATE vow.users
        SET email = NULL, updated_at = now()
        WHERE id = $1 AND is_deleted = false
        RETURNING id, email, phone_number, is_verified, account_status,
                  ST_AsText(location) as location, is_deleted, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

/// Clear a user's phone number (set to NULL) and return the updated user.
pub async fn clear_phone_number(pool: &PgPool, id: Uuid) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        UPDATE vow.users
        SET phone_number = NULL, updated_at = now()
        WHERE id = $1 AND is_deleted = false
        RETURNING id, email, phone_number, is_verified, account_status,
                  ST_AsText(location) as location, is_deleted, created_at, updated_at
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    #[ignore] // needs DB
    async fn get_by_id_missing() {
        // let pool = PgPool::connect("...").await.unwrap();
        // let r = get_user_by_id(&pool, Uuid::nil()).await.unwrap();
        // assert!(r.is_none());
    }
}
