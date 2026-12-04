# ATLAS

**Animal Treatment, Logistics and Administration System**

Sistema veterinario integral de administración y gestión clínica, construido en Rust.

## Stack

- **Backend:** Rust + (futuro) Axum + Tokio.
- **Base de datos:** SQLite + SQLx (futuro).
- **Configuración:** TOML.
- **UI:** HTML/CSS/JS + HTMX (futuro).

## Requisitos

- Rust 1.85 o superior (`rustc --version`).
- Windows o Linux.

## Compilar y ejecutar

```bash
cargo run
```

## Tests

```bash
cargo test
```

## Calidad

```bash
cargo fmt --check
cargo clippy -- -D warnings
```

## Licencia

Apache License 2.0 — ver [LICENSE](LICENSE).

## Estado

`MK-001` — Project Foundation. En desarrollo activo.
# Checklist de cierre de MK-001

Antes de declarar el hito cerrado, verifica:

- [ ] `Cargo.toml` con metadatos completos.
- [ ] `LICENSE` (Apache 2.0).
- [ ] `README.md` ampliado.
- [ ] `SECURITY.md`.
- [ ] `CONTRIBUTING.md`.
- [ ] `CHANGELOG.md`.
- [ ] `.gitignore` limpio.
- [ ] `src/main.rs` (delega).
- [ ] `src/lib.rs` (orquesta).
- [ ] `src/config/mod.rs` (módulo).
- [ ] `config.toml` local (no versionado).
- [ ] Tests unitarios e integración.
- [ ] `cargo fmt --check` pasa.
- [ ] `cargo clippy -- -D warnings` pasa.
- [ ] `cargo test` pasa.
- [ ] `.github/workflows/ci.yml` presente.

## Antes de dar MK-001 por cerrado

1. Ejecuta y revisa la salida de:

   ```bash
   cargo fmt --check
   cargo clippy -- -D warnings
   cargo test
   ```