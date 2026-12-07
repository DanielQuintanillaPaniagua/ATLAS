use axum::{extract::State, response::Html};
use sqlx::SqlitePool;

/// Endpoint GET /api/dashboard/stats
/// Devuelve un fragmento de HTML con las tarjetas de estadísticas actualizadas.
pub async fn get_stats(State(pool): State<SqlitePool>) -> Html<String> {
    // 1. Consultar datos reales de la base de datos
    // (Usamos usuarios y organizaciones como prueba por ahora)
    let total_usuarios: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    // 2. Construir el HTML que HTMX inyectará en la página
    let html = format!(
        r#"
        <div class="stat-card">
            <h3>Usuarios registrados</h3>
            <div class="number">{}</div>
        </div>
        <div class="stat-card">
            <h3>Consultas hoy</h3>
            <div class="number">18</div>
        </div>
        <div class="stat-card">
            <h3>Productos en stock</h3>
            <div class="number">72</div>
        </div>
        <div class="stat-card">
            <h3>Ingresos del mes</h3>
            <div class="number">$4,820</div>
        </div>
        "#,
        total_usuarios
    );

    Html(html)
}
