use atlas::{build_router, infrastructure::database::init_db, seed};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use tower::ServiceExt; // para `oneshot`

/// Crea una app con una base de datos temporal y propia.
async fn test_app() -> (Router, sqlx::SqlitePool) {
    let path = std::env::temp_dir().join(format!("atlas-test-{}.db", uuid::Uuid::new_v4()));
    let pool = init_db(path.to_str().unwrap()).await.unwrap();
    seed(&pool).await.unwrap();
    (build_router(pool.clone()), pool)
}

async fn get(app: &Router, uri: &str, cookie: &str) -> StatusCode {
    let request = Request::get(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

async fn login(app: &Router) -> String {
    let request = Request::post("/api/login")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("username=admin&password=superpassword123"))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn private_routes_require_a_session() {
    let (app, _) = test_app().await;
    for uri in [
        "/patients",
        "/api/patients",
        "/api/clients",
        "/api/finance/report-pdf",
        "/api/settings/clinic",
    ] {
        assert_eq!(get(&app, uri, "").await, StatusCode::FOUND, "{uri}");
    }
}

#[tokio::test]
async fn logout_invalidates_the_token() {
    let (app, _) = test_app().await;
    let cookie = login(&app).await;
    assert_eq!(get(&app, "/api/patients", &cookie).await, StatusCode::OK);
    get(&app, "/logout", &cookie).await;
    assert_eq!(get(&app, "/api/patients", &cookie).await, StatusCode::FOUND);
}

#[tokio::test]
async fn expired_sessions_are_rejected() {
    let (app, pool) = test_app().await;
    let cookie = login(&app).await;
    sqlx::query("UPDATE sessions SET expires_at = '2000-01-01T00:00:00+00:00'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(get(&app, "/api/patients", &cookie).await, StatusCode::FOUND);
}

#[tokio::test]
async fn seed_does_not_duplicate_the_clinic() {
    let (_, pool) = test_app().await;
    seed(&pool).await.unwrap();
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM organizations")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, 1);
}
