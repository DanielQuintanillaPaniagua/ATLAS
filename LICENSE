<p align="center">
<img src="https://capsule-render.vercel.app/api?type=waving&color=0:0a0a0a,50:14506b,100:0a0a0a&height=220&section=header&text=ATLAS&fontSize=50&fontColor=7fd4f0&desc=Gesti%C3%B3n%20Veterinaria%20en%20Rust&descSize=20&descAlignY=75&animation=fadeIn"/>
</p>

<p align="center">
  <a href="https://github.com/DanielQuintanillaPaniagua/ATLAS/actions/workflows/ci.yml">
    <img src="https://github.com/DanielQuintanillaPaniagua/ATLAS/actions/workflows/ci.yml/badge.svg"/>
  </a>
  <img src="https://img.shields.io/badge/Language-Rust%201.85%2B-000000?style=for-the-badge&logo=rust&logoColor=white"/>
  <img src="https://img.shields.io/badge/Web-Axum%20%2B%20HTMX-14506b?style=for-the-badge"/>
  <img src="https://img.shields.io/badge/DB-SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white"/>
  <img src="https://img.shields.io/badge/License-Apache%202.0-blue?style=for-the-badge"/>
  <img src="https://img.shields.io/badge/Version-v0.1.0%20en%20desarrollo-7fd4f0?style=for-the-badge"/>
</p>

<p align="center">
  <b>Animal Treatment, Logistics and Administration System</b><br/>
  Pacientes, citas, consultas, inventario y facturación de una clínica veterinaria en un solo backend ligero.
</p>

> ⚠️ **Proyecto en desarrollo. No lo uses todavía con datos reales ni lo expongas a una red.** Varias páginas y endpoints responden sin iniciar sesión. Ver [Limitaciones](#-limitaciones).

---

```text
   navegador  ─►  ATLAS (Rust + Axum)  ─►  SQLite
                        ▲
   Telegram ─► n8n ─► Gemini   (opcional)
```

---

## 🌍 La idea

Atlas sostiene el mundo. ATLAS quiere sostener el día a día de una clínica veterinaria: quién es cada paciente, cuándo vuelve, qué se le hizo, qué queda en bodega y qué se cobró, sin montar un servidor pesado.

---

## 🔍 Qué incluye

| Módulo | Qué hace |
|---|---|
| **Dueños** | Registro y contacto |
| **Pacientes** | Mascotas, especie, vínculo con su dueño y ficha en PDF |
| **Citas** | Agenda y cambio de estado |
| **Consultas** | Historial clínico |
| **Inventario** | Productos y stock |
| **Finanzas** | Facturas y reportes en PDF |
| **Dashboard** | Estadísticas y notificaciones |
| **Usuarios** | Sesiones y roles (`admin`, `vet`, `receptionist`) |
| **Telegram** | Creación de citas desde un bot (vía n8n) |

---

## ✨ Características

```bash
✓ Monolito modular en Rust (Axum + Tokio)
✓ SQLite con migraciones embebidas en el binario
✓ Plantillas Askama compiladas + HTMX
✓ Contraseñas con Argon2
✓ Exportación a PDF (printpdf)
✓ Límite de peticiones por minuto
✓ Configuración en config.toml
✓ CI en Windows y Linux (GitHub Actions)
✓ Apache 2.0
```

---

## 🚀 Instalación

Necesitas Rust 1.85 o superior. SQLx revisa las consultas al compilar, así que primero hay que crear una base de datos de desarrollo.

```bash
git clone https://github.com/DanielQuintanillaPaniagua/ATLAS.git
cd ATLAS

# Herramienta de SQLx (una sola vez)
cargo install sqlx-cli --version "^0.7" --no-default-features --features sqlite

export DATABASE_URL="sqlite://dev.db"     # PowerShell: $env:DATABASE_URL = "sqlite://dev.db"
sqlx database create
sqlx migrate run

cargo run --release
```

Abre <http://127.0.0.1:8080>.

### Primer inicio de sesión

| Usuario | Contraseña |
|---|---|
| `admin` | `superpassword123` |

> ⚠️ Esta contraseña es pública. Cámbiala en **Configuración** apenas entres.

---

## ⚙️ Configuración

Crea un `config.toml` junto al ejecutable. Si no existe, se usan los valores por defecto.

```toml
[app]
name = "ATLAS"
environment = "development"

[server]
host = "127.0.0.1"
port = 8080

[database]
path = "atlas.db"

[integrations]
api_key = "cambia_esta_clave"
```

`config.toml` está en `.gitignore`. Cambia siempre `api_key`.

---

## 📦 Despliegue

Tras `cargo build --release`, copia en una carpeta:

```text
dist/
├── atlas(.exe)     ← de target/release/
├── frontend/       ← se lee desde disco
└── config.toml
```

Las plantillas y las migraciones ya van dentro del binario.

---

## 🤖 Bot de Telegram (opcional)

1. Crea un bot con [@BotFather](https://t.me/BotFather).
2. Ejecuta `ngrok http 5678` y copia la URL.
3. Inicia n8n con esa URL:

```bash
docker run -it --rm --name n8n -p 5678:5678 \
  -e WEBHOOK_URL="https://tu-url-de-ngrok/" \
  -v n8n_data:/home/node/.n8n \
  docker.n8n.io/n8nio/n8n
```

4. En n8n: **Telegram Trigger → Gemini → Switch → ATLAS → Telegram**.

Para crear la cita, envía `POST /api/integrations/appointment` con el header `x-api-key` y los datos como **formulario** (`application/x-www-form-urlencoded`), no como JSON:

| Campo | Contenido |
|---|---|
| `telegram_chat_id` | ID del chat |
| `client_name` | Nombre del dueño |
| `patient_name` | Nombre de la mascota |
| `species` | Si contiene `gato` se registra como gato; si no, como perro |
| `reason` | Motivo |
| `scheduled_start` | Fecha y hora, p. ej. `2026-12-28T10:00` |

Desde Docker, ATLAS se alcanza en `http://host.docker.internal:8080` (Docker Desktop).

---

## 🧭 Limitaciones

- **Falta proteger rutas.** El middleware `require_auth` existe pero no está aplicado. Sin sesión responden, entre otras, `/patients`, `/api/patients`, `/api/clients` y el reporte financiero en PDF.
- **Clave fija en disponibilidad.** `GET /api/integrations/availability` usa una clave escrita en el código, no la de `config.toml`.
- **HTMX se carga desde unpkg.** La interfaz necesita Internet para funcionar por completo.
- **Sin HTTPS.** Úsalo solo en el mismo equipo.

---

## 📊 Rendimiento

| Métrica | Valor |
|---|---|
| RAM en reposo | ~1.7 MB |
| Binario (release, Windows) | ~7.8 MB |
| Arranque | < 1 segundo |

---

## 📁 Estructura del proyecto

```text
ATLAS/
├── src/
│   ├── api/              ← Endpoints HTTP
│   ├── identity/         ← Usuarios y contraseñas
│   ├── organization/     ← Organizaciones y sucursales
│   ├── patients/ clients/ appointments/
│   ├── consultations/ inventory/ finance/
│   ├── config/           ← Carga de config.toml
│   └── infrastructure/   ← Base de datos
├── templates/            ← Plantillas Askama
├── frontend/             ← Login, dashboard, CSS e imágenes
├── migrations/           ← Migraciones SQL
├── tests/                ← Pruebas de integración
└── docs/                 ← Decisiones de arquitectura
```

---

## 🛠️ Desarrollo

Con `DATABASE_URL` definida:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

Ver [`CONTRIBUTING.md`](CONTRIBUTING.md), [`CHANGELOG.md`](CHANGELOG.md) y [`SECURITY.md`](SECURITY.md).

---

## 👨‍💻 Autor

**Daniel Quintanilla Paniagua**
Estudiante de Ingeniería en Sistemas y Redes Informáticas — UGB, El Salvador 🇸🇻

<p align="center">
  <a href="https://github.com/DanielQuintanillaPaniagua">
    <img src="https://img.shields.io/badge/GitHub-DanielQuintanillaPaniagua-100000?style=for-the-badge&logo=github&logoColor=white"/>
  </a>
</p>

---

## 📄 Licencia

Apache License 2.0. Ver [`LICENSE`](LICENSE).

---

<p align="center">
<img src="https://capsule-render.vercel.app/api?type=waving&color=0:0a0a0a,50:14506b,100:0a0a0a&height=120&section=footer"/>
</p>