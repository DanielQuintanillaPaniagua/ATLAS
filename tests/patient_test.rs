use atlas::{build_router, infrastructure::database::init_db, seed};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use sqlx::SqlitePool;
use tower::ServiceExt;

/// App temporal con un paciente `p1` y un usuario veterinario.
async fn test_app() -> (Router, SqlitePool) {
    let path = std::env::temp_dir().join(format!("atlas-test-{}.db", uuid::Uuid::new_v4()));
    let pool = init_db(path.to_str().unwrap()).await.unwrap();
    seed(&pool).await.unwrap();
    atlas::identity::repository::create_user(&pool, "v@a.com", "vet", "clave123", "Vet")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO patients (id, organization_id, name, species_id)
         SELECT 'p1', id, 'Firulais', 'sp_dog' FROM organizations",
    )
    .execute(&pool)
    .await
    .unwrap();
    (build_router(pool.clone()), pool)
}

async fn post(app: &Router, uri: &str, cookie: &str, body: &str) -> StatusCode {
    let request = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

async fn login(app: &Router, user: &str, password: &str) -> String {
    let request = Request::post("/api/login")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!("username={user}&password={password}")))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_string()
}

async fn text(pool: &SqlitePool, sql: &str) -> String {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn editing_keeps_the_previous_value() {
    let (app, pool) = test_app().await;
    let vet = login(&app, "vet", "clave123").await;
    let body = "name=Rex&species_id=sp_dog&breed=&sex=M&weight=8.5";
    let status = post(&app, "/api/patients/p1/edit", &vet, body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(text(&pool, "SELECT name FROM patients").await, "Rex");
    let old = text(&pool, "SELECT old_value FROM audit_log").await;
    assert!(old.contains("Firulais"));
}

#[tokio::test]
async fn only_admin_can_archive() {
    let (app, pool) = test_app().await;
    let vet = login(&app, "vet", "clave123").await;
    let status = post(&app, "/api/patients/p1/archive", &vet, "").await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let admin = login(&app, "admin", "superpassword123").await;
    let status = post(&app, "/api/patients/p1/archive", &admin, "").await;
    assert_eq!(status, StatusCode::OK);
    let status = post(&app, "/api/patients/p1/archive", &admin, "").await;
    assert_eq!(status, StatusCode::CONFLICT);
    // El registro sigue en la base: archivar no es borrar.
    assert_eq!(text(&pool, "SELECT name FROM patients").await, "Firulais");

    let status = post(&app, "/api/patients/p1/restore", &admin, "").await;
    assert_eq!(status, StatusCode::OK);
    let actions = text(&pool, "SELECT group_concat(action) FROM audit_log").await;
    assert_eq!(actions, "archive,restore");
}
