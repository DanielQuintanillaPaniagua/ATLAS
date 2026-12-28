use atlas::{build_router, infrastructure::database::init_db, seed};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use sqlx::SqlitePool;
use tower::ServiceExt;

async fn test_app() -> (Router, SqlitePool, String) {
    let path = std::env::temp_dir().join(format!("atlas-test-{}.db", uuid::Uuid::new_v4()));
    let pool = init_db(path.to_str().unwrap()).await.unwrap();
    seed(&pool).await.unwrap();
    for sql in [
        "INSERT INTO clients (id, organization_id, full_name) SELECT 'c1', id, 'Ana' FROM organizations",
        "INSERT INTO products (id, organization_id, name, category) SELECT 'x1', id, 'Vacuna', 'Vacuna' FROM organizations",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let app = build_router(pool.clone());

    let request = Request::post("/api/login")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("username=admin&password=superpassword123"))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_string();

    (app, pool, cookie)
}

async fn post(app: &Router, uri: &str, cookie: &str, body: &str) -> StatusCode {
    let request = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

async fn count(pool: &SqlitePool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn client_can_be_archived_and_restored() {
    let (app, pool, admin) = test_app().await;
    let archived = "SELECT COUNT(*) FROM clients WHERE archived_at IS NOT NULL";

    let status = post(&app, "/api/clients/c1/archive", &admin, "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(count(&pool, archived).await, 1);

    let status = post(&app, "/api/clients/c1/restore", &admin, "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(count(&pool, archived).await, 0);
}

#[tokio::test]
async fn product_edit_is_validated_and_audited() {
    let (app, pool, admin) = test_app().await;
    let uri = "/api/inventory/x1/edit";

    let bad = "name=Vacuna&category=Vacuna&price=1&stock=-2&min_stock=1";
    assert_eq!(post(&app, uri, &admin, bad).await, StatusCode::BAD_REQUEST);

    let good = "name=Vacuna&category=Vacuna&price=1&stock=20&min_stock=1";
    assert_eq!(post(&app, uri, &admin, good).await, StatusCode::OK);
    assert_eq!(count(&pool, "SELECT stock FROM products").await, 20);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM audit_log").await, 1);
}
