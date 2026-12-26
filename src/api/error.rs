//! Error común de los handlers: permite usar `?` en vez de repetir `match`.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug)]
pub enum AppError {
    /// El usuario envió datos que no son válidos.
    Validation(&'static str),
    /// La acción choca con el estado actual del registro.
    Conflict(&'static str),
    /// Falló la base de datos.
    Database(sqlx::Error),
}

// Gracias a esto, `?` convierte un `sqlx::Error` en `AppError` automáticamente.
impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Database(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg).into_response(),
            AppError::Database(error) => {
                // El detalle va al registro, no al navegador.
                eprintln!("Error de base de datos: {error}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Error interno").into_response()
            }
        }
    }
}
