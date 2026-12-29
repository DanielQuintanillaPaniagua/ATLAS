use atlas::{build_router_with_key, infrastructure::database::init_db, seed};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use sqlx::SqlitePool;
use tower::ServiceExt;

async fn test_app() -> (Router, SqlitePool) {
    let path = std::env::temp_dir().join(format!("atlas-test-{}.db", uuid::Uuid::new_v4()));
    let pool = init_db(path.to_str().unwrap()).await.unwrap();
    seed(&pool).await.unwrap();
    (
        build_router_with_key(pool.clone(), "clave-de-prueba".into()),
        pool,
    )
}

async fn post(app: &Router, uri: &str, header: (&str, &str), body: &str) -> StatusCode {
    let request = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header.0, header.1)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

/// Inicia sesión como admin y devuelve la cookie.
async fn login(app: &Router) -> String {
    let request = Request::post("/api/login")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("username=admin&password=superpassword123"))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_string()
}

async fn count(pool: &SqlitePool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn bot_does_not_mix_pets_with_the_same_name() {
    let (app, pool) = test_app().await;
    // Clave por defecto: las pruebas se ejecutan sin config.toml.
    let key = ("x-api-key", "clave-de-prueba");
    for chat in ["1", "2", "1"] {
        let body = format!(
            "telegram_chat_id={chat}&client_name=Ana&patient_name=Firulais&species=perro&reason=control&scheduled_start=2026-12-28T10:00"
        );
        let status = post(&app, "/api/integrations/appointment", key, &body).await;
        assert_eq!(status, StatusCode::OK);
    }
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM patients").await, 2);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM appointments").await, 3);
}

#[tokio::test]
async fn invalid_product_is_not_saved() {
    let (app, pool) = test_app().await;
    let cookie = login(&app).await;
    let body = "name=Vacuna&category=Vacuna&price=-5&stock=1&min_stock=1";
    let status = post(&app, "/api/inventory", ("cookie", &cookie), body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM products").await, 0);
}

#[tokio::test]
async fn invoice_can_only_be_paid_once() {
    let (app, pool) = test_app().await;
    let cookie = login(&app).await;
    sqlx::query(
        "INSERT INTO clients (id, organization_id, full_name)
         SELECT 'c1', id, 'Ana' FROM organizations",
    )
    .execute(&pool)
    .await
    .unwrap();
    let auth = ("cookie", cookie.as_str());
    post(&app, "/api/finance", auth, "client_id=c1&amount=10").await;
    let id: String = sqlx::query_scalar("SELECT id FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap();

    let uri = format!("/api/finance/{id}/pay");
    assert_eq!(post(&app, &uri, auth, "").await, StatusCode::OK);
    assert_eq!(post(&app, &uri, auth, "").await, StatusCode::CONFLICT);
}
