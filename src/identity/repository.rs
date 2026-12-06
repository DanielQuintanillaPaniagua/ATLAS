use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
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
/// Verifica si la contraseña ingresada coincide con el hash de la BD.
pub async fn verify_password(
    pool: &SqlitePool,
    username: &str,
    password: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let user_opt = sqlx::query!(
        "SELECT password_hash FROM users WHERE username = ?",
        username
    )
    .fetch_optional(pool)
    .await?;

    let user = match user_opt {
        Some(u) => u,
        None => return Ok(false),
    };

    let parsed_hash = PasswordHash::new(&user.password_hash)?;

    let is_valid = Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok();

    Ok(is_valid)
}
/// Crea una sesión en la base de datos y devuelve el token.
pub async fn create_session(
    pool: &SqlitePool,
    user_id: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let token = Uuid::new_v4().to_string();
    let session_id = Uuid::new_v4().to_string();

    // La sesión durará 24 horas
    let expires_at = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(24))
        .unwrap()
        .to_rfc3339();

    sqlx::query!(
        "INSERT INTO sessions (id, user_id, token, expires_at) VALUES (?, ?, ?, ?)",
        session_id,
        user_id,
        token,
        expires_at
    )
    .execute(pool)
    .await?;

    Ok(token)
}
