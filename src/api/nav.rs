use axum::{
    extract::State,
    response::{Html, IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;
use sqlx::SqlitePool;

/// Endpoint GET /api/nav
/// Devuelve el HTML del menú lateral según el rol del usuario.
pub async fn get_nav(
    State(pool): State<SqlitePool>,
    jar: CookieJar,
) -> Response {
    let user = match get_user_from_cookie(&pool, &jar).await {
        Some(u) => u,
        None => return (StatusCode::UNAUTHORIZED, "No autenticado").into_response(),
    };

    // Menú base (todos los roles)
    let mut html = String::from(r#"
        <a href="/dashboard" class="nav-item">Inicio</a>
        <a href="/patients" class="nav-item">Pacientes</a>
        <a href="/clients" class="nav-item">Dueños</a>
        <a href="/consultations" class="nav-item">Consultas</a>
        <a href="/appointments" class="nav-item">Agenda</a>
        <a href="/inventory" class="nav-item">Inventario</a>
    "#);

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