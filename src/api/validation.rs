//! Validación de los datos que llegan de formularios.

use crate::api::error::AppError;
use chrono::NaiveDateTime;

/// Texto obligatorio, sin espacios sobrantes.
pub fn required(text: &str) -> Result<&str, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::Validation("Faltan campos obligatorios"));
    }
    Ok(text)
}

/// Dinero: número finito y mayor o igual que cero.
pub fn money(text: &str) -> Result<f64, AppError> {
    match text.trim().parse::<f64>() {
        Ok(value) if value.is_finite() && value >= 0.0 => Ok(value),
        _ => Err(AppError::Validation("El monto no es válido")),
    }
}

/// Cantidad entera mayor o igual que cero.
pub fn quantity(text: &str) -> Result<i64, AppError> {
    match text.trim().parse::<i64>() {
        Ok(value) if value >= 0 => Ok(value),
        _ => Err(AppError::Validation("La cantidad no es válida")),
    }
}

/// Fecha y hora, normalizada a `AAAA-MM-DDTHH:MM` para poder compararlas.
pub fn date_time(text: &str) -> Result<String, AppError> {
    [
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
    ]
    .iter()
    .find_map(|format| NaiveDateTime::parse_from_str(text.trim(), format).ok())
    .map(|date| date.format("%Y-%m-%dT%H:%M").to_string())
    .ok_or(AppError::Validation("La fecha y hora no son válidas"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_numbers() {
        for text in ["", "abc", "-1", "NaN", "inf"] {
            assert!(money(text).is_err(), "{text}");
        }
        assert_eq!(money("12.50").unwrap(), 12.5);
        assert!(quantity("1.5").is_err());
    }

    #[test]
    fn normalizes_dates() {
        assert_eq!(
            date_time("2026-12-28 10:00:00").unwrap(),
            "2026-12-28T10:00"
        );
        assert!(date_time("mañana").is_err());
    }
}
