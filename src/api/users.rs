use crate::api::html::escape;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::auth_middleware::get_user_from_cookie;

#[derive(Deserialize)]
pub struct NewUserForm {
    pub username: String,
    pub email: String,
    pub password: String,
    pub full_name: String,
    pub role: String,
}

pub async fn list_users(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };
    if user.role != "admin" {
        return (StatusCode::FORBIDDEN, "Solo administradores").into_response();
    }

    let users = sqlx::query!("SELECT id, username, email, full_name, role FROM users")
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    let mut html = String::from(
        "<table class='patient-table'><thead><tr><th>Usuario</th><th>Email</th><th>Nombre</th><th>Rol</th></tr></thead><tbody>",
    );
    for u in users {
        html.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(&u.username),
            escape(&u.email),
            escape(&u.full_name),
            escape(&u.role)
        ));
    }
    html.push_str("</tbody></table>");
    Html(html).into_response()
}

pub async fn create_user(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
    Form(payload): Form<NewUserForm>,
) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };
    if user.role != "admin" {
        return (
            StatusCode::FORBIDDEN,
            "Solo administradores pueden crear usuarios",
        )
            .into_response();
    }

    if payload.password.chars().count() < 8 {
        return (
            StatusCode::BAD_REQUEST,
            "La contraseña necesita al menos 8 caracteres",
        )
            .into_response();
    }

    // 1. Hash de contraseña
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = match argon2.hash_password(payload.password.as_bytes(), &salt) {
        Ok(h) => h.to_string(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error hash: {}", e),
            )
                .into_response();
        }
    };

    // 2. Insertar en BD
    let user_id = Uuid::new_v4().to_string();
    let result = sqlx::query!(
        "INSERT INTO users (id, email, username, password_hash, full_name, role) VALUES (?, ?, ?, ?, ?, ?)",
        user_id, payload.email, payload.username, password_hash, payload.full_name, payload.role
    )
    .execute(&pool)
    .await;

    match result {
        Ok(_) => (StatusCode::OK, [("HX-Trigger", "userCreated")]).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response(),
    }
}
