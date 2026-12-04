# Changelog

Todos los cambios notables de este proyecto se documentan aquí.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es/1.1.0/)
y el proyecto adhiere a [SemVer](https://semver.org/lang/es/).

## [Unreleased]

## [0.1.0] - 2026-12-04

### Added

- Fundación del proyecto (`MK-001`).
- Estructura modular `main.rs` / `lib.rs` / `config/`.
- Carga de configuración desde `config.toml` con `serde` + `toml`.
- Fallback a valores por defecto si el archivo no existe.
- Manejo de errores con `Result` y `?`.
- Tests unitarios e integración.
- CI con GitHub Actions (Windows + Linux).