# Changelog

Todos los cambios notables de este proyecto se documentan aquí.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es/1.1.0/)
y el proyecto adhiere a [SemVer](https://semver.org/lang/es/).

## [Unreleased]

## [0.2.0] - 2026-12-29

### Added in this release

- Búsqueda y paginación en pacientes, dueños y productos.
- Reprogramar citas.
- Editar, archivar y restaurar pacientes, dueños y productos, con auditoría.
- Cambio obligatorio de la contraseña inicial.

### Changed

- HTMX se sirve desde el propio programa: la interfaz funciona sin Internet.
- El bot requiere una `api_key` propia.
- Límite de peticiones por IP real, más estricto en el inicio de sesión.
- Requiere Rust 1.88 o superior.

### Added

- Marcar facturas como pagadas.
- Validación de montos, cantidades y fechas; los formularios muestran los errores.
- `AppError` para manejar errores con `?`.
- El dashboard usa datos reales.

- Ruta `POST /api/users` para crear usuarios.
- Pruebas de sesión y datos iniciales.
- Datos de SQLx sin conexión (`.sqlx/`) para compilar en CI.

### Fixed

- El bot confundía mascotas con el mismo nombre.
- Las consultas quedaban siempre a nombre de `admin`.

- Cada arranque duplicaba la clínica.
- "Cancelada" aparecía como "Completada"; una cita podía completarse dos veces.
- La lista de pacientes se borraba al vincular un dueño.

### Security

- Las rutas privadas exigen sesión; los PDF de finanzas exigen rol.
- Escape de HTML contra XSS.
- Las sesiones expiran y se borran al cerrar sesión.
- Se quitó la clave de API escrita en el código.

## [0.1.0] - 2026-12-04

### Added

- Fundación del proyecto (`MK-001`).
- Estructura modular `main.rs` / `lib.rs` / `config/`.
- Carga de configuración desde `config.toml` con `serde` + `toml`.
- Fallback a valores por defecto si el archivo no existe.
- Manejo de errores con `Result` y `?`.
- Tests unitarios e integración.
- CI con GitHub Actions (Windows + Linux).