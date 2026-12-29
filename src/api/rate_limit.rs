//! Límite de peticiones por minuto, según la IP real de la conexión.

use axum::{
    extract::{ConnectInfo, Request},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(60);
const MAX_REQUESTS: u32 = 300;
const MAX_LOGINS: u32 = 10;

type Counters = Mutex<HashMap<String, (u32, Instant)>>;

static COUNTERS: OnceLock<Counters> = OnceLock::new();

/// Cuenta una petición y dice si todavía está dentro del límite.
fn allow(key: String, max: u32) -> bool {
    let mut map = COUNTERS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let now = Instant::now();
    map.retain(|_, (_, start)| now.duration_since(*start) <= WINDOW);
    let entry = map.entry(key).or_insert((0, now));
    entry.0 += 1;
    entry.0 <= max
}

pub async fn rate_limit(req: Request, next: Next) -> Response {
    // No se usa `x-forwarded-for`: el cliente puede inventarlo.
    let ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip().to_string());

    let allowed = match &ip {
        Some(ip) => {
            // Límite más estricto contra quien intenta adivinar contraseñas.
            (req.uri().path() != "/api/login" || allow(format!("login {ip}"), MAX_LOGINS))
                && allow(ip.clone(), MAX_REQUESTS)
        }
        // Sin IP solo ocurre en las pruebas, que no abren un puerto.
        None => true,
    };

    if !allowed {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Demasiadas peticiones, espera un minuto",
        )
            .into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::allow;

    #[test]
    fn blocks_after_the_limit() {
        assert!(allow("test".into(), 2));
        assert!(allow("test".into(), 2));
        assert!(!allow("test".into(), 2));
    }
}
