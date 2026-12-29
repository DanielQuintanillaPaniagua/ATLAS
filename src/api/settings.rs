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

use crate::api::auth_middleware::get_user_from_cookie;

#[derive(Deserialize)]
pub struct ChangePasswordForm {
    pub current_password: String,
    pub new_password: String,
}

/// Endpoint POST /api/settings/password
pub async fn change_password(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
    Form(payload): Form<ChangePasswordForm>,
) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };

    let is_valid = crate::identity::repository::verify_password(
        &pool,
        &user.username,
        &payload.current_password,
    )
    .await
    .unwrap_or(false);

    if !is_valid {
        return (StatusCode::UNAUTHORIZED, "Contraseña actual incorrecta").into_response();
    }

    let new_password = payload.new_password.as_str();
    if new_password.chars().count() < 8 || new_password == "superpassword123" {
        return (
            StatusCode::BAD_REQUEST,
            "Usa al menos 8 caracteres y una contraseña distinta a la inicial",
        )
            .into_response();
    }

    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = match argon2.hash_password(payload.new_password.as_bytes(), &salt) {
        Ok(h) => h.to_string(),
        Err(e) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response();
        }
    };

    let result = sqlx::query!(
        "UPDATE users SET password_hash = ?, must_change_password = 0 WHERE id = ?",
        password_hash,
        user.id
    )
    .execute(&pool)
    .await;

    match result {
        Ok(_) => {
            // Cierra las demás sesiones abiertas con la contraseña anterior.
            let token = jar.get("session_token").map(|c| c.value().to_string());
            let closed = sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token != ?")
                .bind(&user.id)
                .bind(token)
                .execute(&pool)
                .await;
            if let Err(e) = closed {
                eprintln!("No se pudieron cerrar las otras sesiones: {e}");
            }
            (StatusCode::OK, [("HX-Redirect", "/dashboard")]).into_response()
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Error: {}", e)).into_response(),
    }
}

/// Endpoint GET /api/settings/clinic
pub async fn get_clinic_info(State(pool): State<SqlitePool>) -> Response {
    let org = sqlx::query!("SELECT name, email, phone FROM organizations LIMIT 1")
        .fetch_one(&pool)
        .await;

    match org {
        Ok(o) => {
            let html = format!(
                "<p><strong>Nombre:</strong> {}</p>\
                 <p><strong>Email:</strong> {}</p>\
                 <p><strong>Teléfono:</strong> {}</p>",
                escape(&o.name),
                escape(o.email.as_deref().unwrap_or("-")),
                escape(o.phone.as_deref().unwrap_or("-"))
            );
            Html(html).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "No hay clínica registrada").into_response(),
    }
}
