use crate::identity::model::User;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{Html, IntoResponse, Response},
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
        WHERE s.token = ? AND datetime(s.expires_at) > datetime('now')
        "#,
    )
    .bind(&token)
    .fetch_optional(&pool)
    .await;

    match user {
        Ok(Some(u)) => {
            let allowed = [
                "/settings",
                "/api/settings/password",
                "/api/settings/clinic",
            ];
            if u.must_change_password && !allowed.contains(&req.uri().path()) {
                return (StatusCode::FOUND, [("Location", "/settings")]).into_response();
            }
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
        WHERE s.token = ? AND datetime(s.expires_at) > datetime('now')
        "#,
    )
    .bind(&token)
    .fetch_optional(pool)
    .await
    .ok()?
}

/// Endpoint GET /api/nav
/// Devuelve el menú lateral según el rol del usuario.
pub async fn get_nav(State(pool): State<SqlitePool>, jar: CookieJar) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };

    let mut html = String::from(
        r#"
        <a href="/dashboard" class="nav-item">Inicio</a>
        <a href="/patients" class="nav-item">Pacientes</a>
        <a href="/clients" class="nav-item">Dueños</a>
        <a href="/consultations" class="nav-item">Consultas</a>
        <a href="/appointments" class="nav-item">Agenda</a>
        <a href="/inventory" class="nav-item">Inventario</a>
    "#,
    );

    // Solo admin y vet ven Finanzas
    if ["admin", "vet"].contains(&user.role.as_str()) {
        html.push_str(r#"<a href="/finance" class="nav-item">Finanzas</a>"#);
    }

    // Solo admin ve Usuarios
    if user.role == "admin" {
        html.push_str(r#"<a href="/users" class="nav-item">Usuarios</a>"#);
    }

    Html(html).into_response()
}
