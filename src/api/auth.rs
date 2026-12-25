use crate::api::html::escape;
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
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
    Form(payload): Form<LoginRequest>,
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

    // 2. Buscar el ID del usuario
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

    // 4. Guardar el token en una Cookie
    let cookie = Cookie::build(("session_token", token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .build();

    // 5. Redirigir a la ruta protegida del dashboard
    let updated_jar = jar.add(cookie);
    let mut response = (StatusCode::OK, updated_jar).into_response();

    response
        .headers_mut()
        .insert("HX-Redirect", "/dashboard".parse().unwrap());

    response
}

/// Endpoint GET /dashboard (Ruta Protegida)
pub async fn get_dashboard(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    // 1. Buscar la cookie del token
    let token = match jar.get("session_token") {
        Some(c) => c.value().to_string(),
        None => return (StatusCode::FOUND, [("Location", "/login.html")]).into_response(),
    };

    // 2. Verificar que el token exista en la BD
    let session = sqlx::query!(
        "SELECT id FROM sessions WHERE token = ? AND datetime(expires_at) > datetime('now')",
        token
    )
    .fetch_optional(&pool)
    .await;

    match session {
        Ok(Some(_)) => {
            // 3. Token válido, servimos el HTML DEL ARCHIVO FÍSICO
            match tokio::fs::read_to_string("frontend/dashboard.html").await {
                Ok(html) => Html(html).into_response(),
                Err(_) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error al cargar el dashboard",
                )
                    .into_response(),
            }
        }
        _ => (StatusCode::FOUND, [("Location", "/login.html")]).into_response(),
    }
}
/// Endpoint GET / (Ruta raíz)
/// Redirige al dashboard si hay sesión, o al login si no la hay.
pub async fn index(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    let token = match jar.get("session_token") {
        Some(c) => c.value().to_string(),
        None => return (StatusCode::FOUND, [("Location", "/login.html")]).into_response(),
    };

    let session = sqlx::query!(
        "SELECT id FROM sessions WHERE token = ? AND datetime(expires_at) > datetime('now')",
        token
    )
    .fetch_optional(&pool)
    .await;

    match session {
        Ok(Some(_)) => (StatusCode::FOUND, [("Location", "/dashboard")]).into_response(),
        _ => (StatusCode::FOUND, [("Location", "/login.html")]).into_response(),
    }
}
pub async fn logout(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    // Borrar la sesión en el servidor: quitar la cookie no invalida el token.
    if let Some(cookie) = jar.get("session_token") {
        let deleted = sqlx::query("DELETE FROM sessions WHERE token = ?")
            .bind(cookie.value())
            .execute(&pool)
            .await;
        if deleted.is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Error al cerrar sesión").into_response();
        }
    }
    let updated_jar = jar.remove(Cookie::build("session_token").path("/"));

    (
        StatusCode::FOUND,
        updated_jar,
        [("Location", "/login.html")],
    )
        .into_response()
}
/// Endpoint GET /api/me
/// Devuelve el nombre del usuario autenticado.
pub async fn get_me(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    let token = match jar.get("session_token") {
        Some(c) => c.value().to_string(),
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };

    let user = sqlx::query!(
        r#"
        SELECT u.full_name, u.role FROM users u
        INNER JOIN sessions s ON s.user_id = u.id
        WHERE s.token = ? AND datetime(s.expires_at) > datetime('now')
        "#,
        token
    )
    .fetch_optional(&pool)
    .await;

    match user {
        Ok(Some(u)) => {
            let html = format!(
                "<p>{}</p><span>{}</span>",
                escape(&u.full_name),
                match u.role.as_str() {
                    "admin" => "Administrador",
                    "receptionist" => "Recepcionista",
                    _ => "Veterinario",
                }
            );
            Html(html).into_response()
        }
        _ => (StatusCode::UNAUTHORIZED, "Sesión inválida").into_response(),
    }
}
