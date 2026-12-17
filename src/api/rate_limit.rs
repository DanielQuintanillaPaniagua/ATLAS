use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub type RateLimiter = Arc<Mutex<HashMap<String, (u32, Instant)>>>;

pub fn new_rate_limiter() -> RateLimiter {
    Arc::new(Mutex::new(HashMap::new()))
}

pub async fn rate_limit(
    limiter: RateLimiter,
    req: Request,
    next: Next,
) -> Response {
    let ip = req.headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();

    let mut map = limiter.lock().unwrap();
    let now = Instant::now();
    let entry = map.entry(ip).or_insert((0, now));

    if now.duration_since(entry.1) > Duration::from_secs(60) {
        *entry = (0, now);
    }

    entry.0 += 1;
    if entry.0 > 100 {
        return (StatusCode::TOO_MANY_REQUESTS, "Demasiadas peticiones").into_response();
    }

    drop(map);
    next.run(req).await
}