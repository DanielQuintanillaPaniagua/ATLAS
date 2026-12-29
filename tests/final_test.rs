use atlas::{build_router, flag_default_password, infrastructure::database::init_db, seed};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use sqlx::SqlitePool;
use tower::ServiceExt;

async fn test_app() -> (Router, SqlitePool) {
    let path = std::env::temp_dir().join(format!("atlas-test-{}.db", uuid::Uuid::new_v4()));
    let pool = init_db(path.to_str().unwrap()).await.unwrap();
    seed(&pool).await.unwrap();
    (build_router(pool.clone()), pool)
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: &str,
) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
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
async fn default_password_must_be_changed() {
    let (app, pool) = test_app().await;
    flag_default_password(&pool).await.unwrap();
    let cookie = login(&app).await;

    let (status, _) = send(&app, "GET", "/api/patients", &cookie, "").await;
    assert_eq!(status, StatusCode::FOUND);

    let form = "current_password=superpassword123&new_password=otra-clave-segura";
    let (status, _) = send(&app, "POST", "/api/settings/password", &cookie, form).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, "GET", "/api/patients", &cookie, "").await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn search_and_pagination() {
    let (app, pool) = test_app().await;
    let cookie = login(&app).await;
    for n in 1..=12 {
        sqlx::query(
            "INSERT INTO clients (id, organization_id, full_name)
             SELECT ?, id, ? FROM organizations",
        )
        .bind(format!("c{n}"))
        .bind(format!("Cliente {n:02}"))
        .execute(&pool)
        .await
        .unwrap();
    }

    let (_, first) = send(&app, "GET", "/api/clients", &cookie, "").await;
    assert!(first.contains("Cliente 10") && !first.contains("Cliente 11"));
    let (_, second) = send(&app, "GET", "/api/clients?page=2", &cookie, "").await;
    assert!(second.contains("Cliente 11"));
    let (_, found) = send(&app, "GET", "/api/clients?q=cliente%2012", &cookie, "").await;
    assert!(found.contains("Cliente 12") && !found.contains("Cliente 01"));
}

#[tokio::test]
async fn appointment_can_be_rescheduled_only_while_pending() {
    let (app, pool) = test_app().await;
    let cookie = login(&app).await;
    for sql in [
        "INSERT INTO patients (id, organization_id, name, species_id) SELECT 'p1', id, 'Rex', 'sp_dog' FROM organizations",
        "INSERT INTO appointments (id, organization_id, patient_id, scheduled_start, reason) SELECT 'a1', id, 'p1', '2027-01-05T10:00', 'Control' FROM organizations",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let edit = "scheduled_start=2027-01-06T11:00&reason=Vacuna";

    let (status, _) = send(&app, "POST", "/api/appointments/a1/edit", &cookie, edit).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, "POST", "/api/appointments/a1/complete", &cookie, "").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, "POST", "/api/appointments/a1/edit", &cookie, edit).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = send(
        &app,
        "POST",
        "/api/appointments/a1/status",
        &cookie,
        "status=cancelled",
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}
