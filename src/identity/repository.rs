use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use sqlx::SqlitePool;
use uuid::Uuid;

//use crate::identity::model::User;

pub async fn create_user(
    pool: &SqlitePool,
    email: &str,
    username: &str,
    password: &str,
    full_name: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)?
        .to_string();

    let user_id = Uuid::new_v4().to_string();

    sqlx::query!(
        r#"
        INSERT INTO users (id, email, username, password_hash, full_name)
        VALUES (?, ?, ?, ?, ?)
        "#,
        user_id,
        email,
        username,
        password_hash,
        full_name
    )
    .execute(pool)
    .await?;

    Ok(user_id)
}
