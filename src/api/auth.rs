use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::identity::repository;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Endpoint POST /api/login
pub async fn login(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> Response {
    // 1. Verificar contraseña
    let is_valid =
        match repository::verify_password(&pool, &payload.username, &payload.password).await {
            Ok(v) => v,
            Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Error de BD").into_response(),
        };

    if !is_valid {
        return (StatusCode::UNAUTHORIZED, "Credenciales inválidas").into_response();
    }

    // 2. Buscar el ID del usuario para crear la sesión
    let user_row = sqlx::query!("SELECT id FROM users WHERE username = ?", payload.username)
        .fetch_one(&pool)
        .await
        .unwrap();

    // 3. Crear la sesión en la BD
    let token = repository::create_session(&pool, &user_row.id)
        .await
        .unwrap_or_else(|_| "error".to_string());

    if token == "error" {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Error al crear sesión").into_response();
    }

    // 4. Guardar el token en una Cookie HTTP-Only
    let cookie = Cookie::build(("session_token", token))
        .path("/")
        .http_only(true)
        .build();

    // 5. Devolver éxito con la cookie
    let updated_jar = jar.add(cookie);
    (StatusCode::OK, updated_jar, "Login exitoso").into_response()
}
