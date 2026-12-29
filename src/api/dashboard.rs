use axum::{extract::State, response::Html};
use sqlx::SqlitePool;

use crate::api::auth_middleware::require_role;
use crate::identity::model::User;
use axum::Extension;

/// Endpoint GET /api/dashboard/stats
pub async fn get_stats(
    State(pool): State<SqlitePool>,
    Extension(user): Extension<User>,
) -> Html<String> {
    // 1. Contar pacientes reales
    let total_patients: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM patients WHERE archived_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    // 2. Contar citas pendientes
    let appointments_today: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM appointments WHERE status = 'pending'")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    // 3. Contar productos
    let total_products: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM products WHERE archived_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    // 4. Sumar lo facturado este mes (sin las anuladas)
    let month_income: f64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0.0) FROM invoices
         WHERE status != 'cancelled' AND strftime('%Y-%m', created_at) = strftime('%Y-%m', 'now')",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(0.0);

    let total_income: f64 =
        sqlx::query_scalar("SELECT COALESCE(SUM(amount), 0.0) FROM invoices WHERE status = 'paid'")
            .fetch_one(&pool)
            .await
            .unwrap_or(0.0);

    // Consultas de los últimos 6 meses que tengan alguna
    let by_month: Vec<(String, i64)> = sqlx::query_as(
        "SELECT strftime('%m/%Y', consultation_date), COUNT(*) FROM consultations
         WHERE consultation_date >= date('now', 'start of month', '-5 months')
         GROUP BY strftime('%Y-%m', consultation_date)
         ORDER BY strftime('%Y-%m', consultation_date)",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let highest = by_month.iter().map(|(_, n)| *n).max().unwrap_or(1);
    let chart: String = if by_month.is_empty() {
        "<p>Sin consultas todavía.</p>".to_string()
    } else {
        by_month
            .iter()
            .map(|(month, n)| {
                format!(
                    "<div style=\"height: {}%;\" title=\"{month}: {n}\"></div>",
                    n * 100 / highest
                )
            })
            .collect()
    };

    // 5. Datos para los gráficos
    let perros: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM patients WHERE species_id = 'sp_dog' AND archived_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(0);

    let gatos: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM patients WHERE species_id = 'sp_cat' AND archived_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(0);

    let total_consultas: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM consultations")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    // El dinero solo lo ven admin y vet.
    let can_see_money = require_role(&user, &["admin", "vet"]).is_ok();
    let money = |value: f64| {
        if can_see_money {
            format!("${value:.2}")
        } else {
            "-".to_string()
        }
    };

    // 6. Generar el HTML con las tarjetas y los gráficos
    let html = format!(
        r#"
        <div class="stat-card" style="border-left: 4px solid #3182ce;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
                <h3>Pacientes registrados</h3>
                <span style="font-size: 1.5rem;">🐾</span>
            </div>
            <div class="number">{}</div>
        </div>
        <div class="stat-card" style="border-left: 4px solid #38a169;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
                <h3>Citas pendientes</h3>
                <span style="font-size: 1.5rem;">📅</span>
            </div>
            <div class="number">{}</div>
        </div>
        <div class="stat-card" style="border-left: 4px solid #805ad5;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
                <h3>Productos registrados</h3>
                <span style="font-size: 1.5rem;">📦</span>
            </div>
            <div class="number">{}</div>
        </div>
        <div class="stat-card" style="border-left: 4px solid #d69e2e;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
                <h3>Facturado este mes</h3>
                <span style="font-size: 1.5rem;">💰</span>
            </div>
            <div class="number">{}</div>
        </div>

                <!-- GRÁFICOS -->
        <div class="charts-grid">
            <div class="chart-card">
                <h3 style="margin-bottom: 0.5rem; color: #1a233a; font-size: 1rem;">Consultas por mes</h3>
                <div class="chart-bars">
                    {}
                </div>
            </div>
            <div class="chart-card">
                <h3 style="margin-bottom: 0.5rem; color: #1a233a; font-size: 1rem;">Distribución por especie</h3>
                <div style="display: flex; gap: 1.5rem; margin-top: 0.5rem; justify-content: center;">
                    <div style="text-align: center;">
                        <div style="font-size: 1.5rem;">🐾</div>
                        <div style="font-size: 1.2rem; font-weight: bold;">{}</div>
                        <div style="color: #718096; font-size: 0.8rem;">Perros</div>
                    </div>
                    <div style="text-align: center;">
                        <div style="font-size: 1.5rem;">🐱</div>
                        <div style="font-size: 1.2rem; font-weight: bold;">{}</div>
                        <div style="color: #718096; font-size: 0.8rem;">Gatos</div>
                    </div>
                    <div style="text-align: center;">
                        <div style="font-size: 1.5rem;">🩺</div>
                        <div style="font-size: 1.2rem; font-weight: bold;">{}</div>
                        <div style="color: #718096; font-size: 0.8rem;">Consultas</div>
                    </div>
                </div>
            </div>
        </div>
            <div style="flex: 1; background: white; padding: 1.5rem; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.02);">
                <h3 style="margin-bottom: 1rem; color: #1a233a;">Resumen financiero</h3>
                <p style="color: #718096; font-size: 0.9rem;">Total cobrado:</p>
                <p style="font-size: 1.8rem; font-weight: bold; color: #38a169;">{}</p>
            </div>
        </div>
        "#,
        total_patients,
        appointments_today,
        total_products,
        money(month_income),
        chart,
        perros,
        gatos,
        total_consultas,
        money(total_income)
    );

    Html(html)
}

/// Endpoint GET /api/notifications
pub async fn get_notifications(State(pool): State<SqlitePool>) -> Html<String> {
    let pending_appointments: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM appointments WHERE status = 'pending'")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);

    let low_stock: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM products WHERE stock <= min_stock AND archived_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(0);

    let html = format!(
        r#"
        <div style="padding: 1rem; background: white; border-radius: 8px; box-shadow: 0 4px 12px rgba(0,0,0,0.15); width: 280px;">
            <h4 style="margin-bottom: 0.5rem; color: #1a233a;">Notificaciones</h4>
            <hr style="border: 0; border-top: 1px solid #e2e8f0; margin: 0.5rem 0;">
            <p style="font-size: 0.9rem; margin: 0.5rem 0;">📅 <strong>{}</strong> citas pendientes</p>
            <p style="font-size: 0.9rem; margin: 0.5rem 0;">📦 <strong>{}</strong> productos con stock bajo</p>
            <a href="/appointments" style="display: block; text-align: center; margin-top: 0.5rem; font-size: 0.8rem; color: #3182ce; text-decoration: none;">Ver todo</a>
        </div>
        "#,
        pending_appointments, low_stock
    );

    Html(html)
}
