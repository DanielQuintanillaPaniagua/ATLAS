use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub type RateLimiter = Arc<Mutex<HashMap<String, (u32, Instant)>>>;

static LIMITER: OnceLock<RateLimiter> = OnceLock::new();

pub fn get_limiter() -> RateLimiter {
    LIMITER
        .get_or_init(|| Arc::new(Mutex::new(HashMap::new())))
        .clone()
}

pub async fn rate_limit(req: Request, next: Next) -> Response {
    let limiter = get_limiter();
    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();

    {
        let mut map = limiter.lock().unwrap();
        let now = Instant::now();
        let entry = map.entry(ip).or_insert((0, now));

        if now.duration_since(entry.1) > Duration::from_secs(60) {
            *entry = (0, now);
        }
        entry.0 += 1;
        if entry.0 > 100 {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                "Demasiadas peticiones, espera un minuto",
            )
                .into_response();
        }
    }

    next.run(req).await
}
