use crate::identity::model::User;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;
use sqlx::SqlitePool;

pub async fn require_auth(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
    mut req: Request,
    next: Next,
) -> Response {
    let token = match jar.get("session_token") {
        Some(c) => c.value().to_string(),
        None => return (StatusCode::FOUND, [("Location", "/login.html")]).into_response(),
    };

    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT u.* FROM users u
        INNER JOIN sessions s ON s.user_id = u.id
        WHERE s.token = ?
        "#,
    )
    .bind(&token)
    .fetch_optional(&pool)
    .await;

    match user {
        Ok(Some(u)) => {
            req.extensions_mut().insert(u);
            next.run(req).await
        }
        _ => (StatusCode::FOUND, [("Location", "/login.html")]).into_response(),
    }
}

pub fn require_role(user: &User, allowed: &[&str]) -> Result<(), (StatusCode, &'static str)> {
    if allowed.contains(&user.role.as_str()) {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "No tienes permiso para esta accion"))
    }
}
/// Obtiene el usuario desde la cookie de sesión.
/// Devuelve None si no hay sesión válida.
pub async fn get_user_from_cookie(
    pool: &SqlitePool,
    jar: &CookieJar,
) -> Option<crate::identity::model::User> {
    let token = jar.get("session_token")?.value().to_string();
    sqlx::query_as::<_, crate::identity::model::User>(
        r#"
        SELECT u.* FROM users u
        INNER JOIN sessions s ON s.user_id = u.id
        WHERE s.token = ?
        "#,
    )
    .bind(&token)
    .fetch_optional(pool)
    .await
    .ok()?
}
