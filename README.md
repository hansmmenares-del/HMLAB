<p align="center">
  <img src="assets/banner.svg" alt="HMLAB · Laboratorio HM Dental banner" width="100%">
</p>

<h1 align="center">🦷 HMLAB · Laboratorio HM Dental</h1>

<p align="center">
  <b>Local web management system for a dental laboratory.</b><br>
  Fixed and removable prostheses · clinics · dentists · patients · technicians · capacity · prices · sequential workflow.
</p>

<p align="center">
  <a href="#overview"><img src="https://img.shields.io/badge/OVERVIEW-0B3C5D?style=for-the-badge" alt="Overview"></a>
  <a href="#who-uses-it"><img src="https://img.shields.io/badge/WHO%20USES%20IT-0F766E?style=for-the-badge" alt="Who uses it"></a>
  <a href="#features"><img src="https://img.shields.io/badge/FEATURES-4338CA?style=for-the-badge" alt="Features"></a>
  <a href="#business-rules"><img src="https://img.shields.io/badge/BUSINESS%20RULES-B45309?style=for-the-badge" alt="Business rules"></a>
  <a href="#architecture"><img src="https://img.shields.io/badge/ARCHITECTURE-6D28D9?style=for-the-badge" alt="Architecture"></a>
  <a href="#database"><img src="https://img.shields.io/badge/DATABASE-0369A1?style=for-the-badge" alt="Database"></a>
  <a href="#web-implementation"><img src="https://img.shields.io/badge/WEB%20UI-BE185D?style=for-the-badge" alt="Web implementation"></a>
  <a href="#quick-start"><img src="https://img.shields.io/badge/QUICK%20START-15803D?style=for-the-badge" alt="Quick start"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2021-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 2021">
  <img src="https://img.shields.io/badge/Axum-0.8-0F766E?style=for-the-badge" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/Tokio-1.x-1F2937?style=for-the-badge" alt="Tokio">
  <img src="https://img.shields.io/badge/MariaDB-11.8-003545?style=for-the-badge&logo=mariadb&logoColor=white" alt="MariaDB 11.8">
  <img src="https://img.shields.io/badge/Minijinja-2.x-B45309?style=for-the-badge" alt="Minijinja 2">
  <img src="https://img.shields.io/badge/Argon2-0.5-6D28D9?style=for-the-badge" alt="Argon2">
</p>

<p align="center">
  <a href="#quick-start"><img src="https://img.shields.io/badge/LAN%20ready-0.0.0.0%3A8080-0891B2?style=for-the-badge&logo=googlechrome&logoColor=white" alt="LAN ready"></a>
  <a href="#web-implementation"><img src="https://img.shields.io/badge/UI-Espa%C3%B1ol-BE185D?style=for-the-badge" alt="Spanish UI"></a>
  <a href="https://github.com/hansmmenares-del/HMLAB/stargazers"><img src="https://img.shields.io/github/stars/hansmmenares-del/HMLAB?style=for-the-badge&logo=github&color=F5C542" alt="GitHub stars"></a>
  <a href="https://github.com/hansmmenares-del/HMLAB/forks"><img src="https://img.shields.io/github/forks/hansmmenares-del/HMLAB?style=for-the-badge&logo=github&color=2563EB" alt="GitHub forks"></a>
  <a href="https://github.com/hansmmenares-del/HMLAB/commits/main"><img src="https://img.shields.io/github/last-commit/hansmmenares-del/HMLAB?style=for-the-badge&logo=git&color=16A34A" alt="Last commit"></a>
</p>

---

## Overview

**HMLAB** is the local web management system for **Laboratorio HM Dental**. It is a single Rust process that serves a server-rendered HTML application on the local network and uses **MariaDB** as the single source of truth.

Purpose, in direct technical terms:

> Centralize and control the complete operational workflow of the dental laboratory: clinics, dentists, patients, internal workers, dental works (fixed and removable prostheses), assigned technicians, prices, active counts, and sequential work states, through a multi-user LAN browser interface backed by one relational database.

The system replaces the single-workstation desktop workflow with a **browser-based client/server model**:

- **One backend process** written in Rust.
- **One database** (MariaDB, database `laboratorio_dental`).
- **Many browser clients** on the same LAN share sessions, data, validations, and concurrency rules.
- Apply [migration 001](migrations/001_operaciones.sql) before starting this version.
- The original domain model, DAO, repository, and controller layers are reused. The active presentation layer is now `src/web`, not the legacy desktop UI in `src/ui`.

> [!NOTE]
> The application interface is in **Spanish** because it matches the company's domain language. Technical documentation is in English.

### At a glance

| 🦀 Backend | 🌐 Interface | 🗄️ Persistence | 🔐 Access | 🧪 Quality |
|:---|:---|:---|:---|:---|
| Rust 2021 + Axum 0.8 + Tokio | Server-rendered HTML + responsive CSS + minimal JS | MariaDB 11.8 via `mysql` crate 26 | LAN web on `0.0.0.0:8080`, server-side sessions | Rust unit tests |

---

## Who uses it

| User | How they use HMLAB | Value for the company |
|:---|:---|:---|
| **Laboratory administrator / owner** | Reviews dashboard totals, capacity usage, work list, and master records (clinics, dentists, patients, workers). | Full operational overview from any browser in the lab. |
| **Reception / secretaría** | Registers work orders, updates records, advances works through states, and prints or consults work details. | Faster intake, fewer transcription errors, consistent data across shifts. |
| **Dental technicians** | Consult works and assigned technicians; manage technician assignments before production starts. | Clear responsibility and work assignment before `EN_PROCESO`. |
| **Transport / dispatch staff** | Check the withdrawal responsible party, work data, and dispatch/delivery states. | Traceable handoffs and fewer lost or misrouted works. |
| **Clinics, dentists, patients** | External reference entities stored in the system (not application users). | Single, validated record of who requested and received each work. |

> [!IMPORTANT]

### How it helps Laboratorio HM Dental

- **One shared operational database.** Staff work from the same data at the same time instead of relying on one computer.
- **Automatic, auditable pricing.** Prices are calculated with decimal arithmetic, not manual spreadsheet formulas.
- **Workflow discipline.** State changes follow a strict sequence and invalid transitions are rejected before touching the database.
- **Fewer related-data errors.** A dentist must belong to the work's clinic; foreign keys and validations enforce consistency.
- **Concurrency safety.** Two users cannot silently overwrite each other: stale edits are detected with a state fingerprint.
- **Low deployment cost.** No client installation: any device on the LAN with a modern browser works. The server runs on a local Linux machine with MariaDB.
- **Preserved investment.** Existing MariaDB data and the original Rust domain logic remain valid.

---

## Features

| Area | Included |
|:---|:---|
| 🔐 **Authentication** | Login with server-side sessions, logout, protected routes, `HttpOnly` + `SameSite=Lax` cookie, CSRF token per session, Argon2 password hashes. |
| 🦷 **Dental works** | Create, list with search/state/type filters, view detail, edit, delete; fixed and removable prostheses; automatic price; capacity counters. |
| 🏥 **Clinics** | List, create, edit, delete; associated dentists; active works count per clinic. |
| 👨‍⚕️ **Dentists** | List, create, edit, delete; clinic association; filtered read by clinic. |
| 🧑‍🦱 **Patients** | List, create, edit, delete; unique clinic identifier. |
| 👷 **Workers** | List, create, edit, delete; functions `TECNICO`, `SECRETARIA`, `ADMINISTRACION`, `TRANSPORTE`, `OTRO`. |
| 🛠️ **Technician assignment** | Add, replace, and remove technicians per work; only `TECNICO`; blocked after `REGISTRADO`. |
| 🔁 **Workflow** | Sequential state machine with 8 states; `ENTREGADO` is final; model rules for technicians, activities, dates, and responsible parties. |
| ⚡ **Concurrency** | In-process write lock, optimistic version fingerprints, 409 conflict on stale edits, row locks for technician changes. |
| 🖥️ **UI/UX** | Responsive layout, consistent navigation, tables, forms, success/error messages, delete confirmation, loading state, empty states, Spanish labels. |

---

## Business rules

### Jobs, accounts and billing

Job counts, technicians per job and positive prosthesis quantities have no application quota. A code starts with `LAB-` and at least six digits. Keep the unique index. Check the existing database for narrow columns, old check constraints or triggers before using larger values.

1. Back up the existing MariaDB database. Apply [001_operaciones.sql](migrations/001_operaciones.sql) once with a migration account. This adds a nullable JSON receiver to dentists and creates the profile, account, tariff and bill tables. It requires the original tables. Give the runtime account SELECT, INSERT, UPDATE and DELETE on the application tables.
2. Set a strong, private `LABORATORIO_ADMIN_PASSWORD` through the server environment. The recovery account defaults to username `admin`. Start one server process and use **Accesos** to create individual logins with unique passwords of at least 12 characters. Profiles map to one of three permission sets. Reassign users before deleting their profile. Access changes invalidate all managed sessions. The recovery account is managed through the environment.
3. **Técnico** searches by job ID, LAB code, patient ID, clinic identifier or patient name in **Buscar**. The technician can read job details and update the description. This text prints on subsequent internal bills. Editing text never adds a charge automatically.
4. **Secretaría** manages operational records, job prices and additional tariffs. **Consultas** offers selectable tables, combined column filters, pickup date (fecha de retiro) and amount ranges, plus count or total by column in bar, pie and doughnut charts. Filters run in the browser on the selected dataset. Only give access to authorized staff.
5. Select visible jobs and choose **Crear cuenta con selección**. Review IDs and enter any additional tariff IDs. Each ID is charged once per list. **Cuentas** keeps a snapshot with the current descriptions, prices, technicians, clinic, patient and receiver. Choose which details to print or save as PDF. Visibility settings only affect printing. Protect these health records and backups.
6. **Administrador** includes operational access, user/profile management and SII upload. Use HTTPS and restrict access to the lab network.

### Chilean SII

Dentist forms require the invoice recipient's RUT with check digit, legal name, business activity, address, municipality, city and email. Complete older records before billing. Internal bills have no tax validity.

The administrator can upload an externally prepared, signed `EnvioDTE` XML from an internal bill. Provision the certificate, CAF, authorized folios and SII authentication separately. Set `SII_AMBIENTE=certificacion`, `SII_RUT_ENVIA` and `SII_RUT_EMISOR` (no dots, include hyphen and uppercase check digit), plus a current `SII_TOKEN` through secure server settings. Refresh the token and restart when it expires. The selected environment must match the server. Certification targets maullin.sii.cl. Only enable `produccion` (palena.sii.cl) after verifying the integration with SII and obtaining authorization.

The upload sends only the chosen XML and required transport fields. HMLAB does not generate or verify signatures, reconcile XML against bills, or track tax acceptance. Verify the file and recipient before submitting, omit clinical details, retain the SII response and check TRACKID before retrying. A successful HTTP response alone cannot establish tax acceptance. Live SII submission remains unverified.

### Pricing

| Prosthesis type | Formula | Example |
|:---|:---|:---|
| **Prótesis fija** | `30,000 + unidades × valor_unitario` | 3 units × `10,000.50` → **`$60,001.50`** |
| **Prótesis removible** | `35,000 + piezas × valor_unitario` | 1 piece × `10,000` → **`$45,000.00`** |

Prices use `rust_decimal::Decimal`; the database stores `DECIMAL(12,2)`. Invalid quantities and negative unit values are rejected.

### Work state machine

```mermaid
stateDiagram-v2
    direction LR
    [*] --> RETIRADO
    RETIRADO --> RECIBIDO
    RECIBIDO --> REGISTRADO
    REGISTRADO --> EN_PROCESO: ≥ 1 technician
    EN_PROCESO --> TERMINADO: all activities finished
    TERMINADO --> EN_SECRETARIA
    EN_SECRETARIA --> EN_DESPACHO: responsible party
    EN_DESPACHO --> ENTREGADO: responsible party
    ENTREGADO --> [*]
```

- Transitions are **strictly sequential**; jumps and backward moves are rejected.
- `ENTREGADO` is final. A delivered work cannot advance again.
- `EN_PROCESO` requires at least one assigned technician.
- `TERMINADO` requires all activities to be finished.
- `EN_DESPACHO` and `ENTREGADO` require a responsible party.
- The transition date cannot be earlier than the last registered event.
- State changes are persisted only after validation; `ENTREGADO` excludes a job from the active count.

### Other validated rules

- Work code format: `LAB-000001` (unique).
- Patient identifier per clinic is unique.
- The work dentist must be associated with the work clinic; the composite foreign key also enforces it in MariaDB.
- Special indications and optional phones are normalized: blank text becomes `NULL`.
- The work form can create missing patient, clinic, and dentist records in the same operation, and stores external transporters inline in the work.
- Deleting a clinic, dentist, patient, or worker with active references is rejected by foreign keys and shown as a friendly error.
- Deleting a work removes its prosthesis rows and technician assignments inside a transaction.

---

## Architecture

HMLAB follows a layered architecture. HTTP handlers do not contain SQL: they authenticate the request, call controllers/repositories, and render HTML.

```mermaid
flowchart TB
    subgraph Clients["LAN clients"]
        Browser["Browsers<br/>Admin · Secretaría · Técnicos · Transporte"]
    end

    subgraph Server["Rust process · Axum + Tokio · 0.0.0.0:8080"]
        direction TB
        Web["Web layer · src/web<br/>Auth · Sessions · CSRF · Handlers · Flash"]
        UI["Presentation<br/>templates/*.html · static/app.css · static/app.js"]
        Controller["Controllers · src/controller<br/>Primary · Secondary · Terciary"]
        Repository["Repository · src/repository<br/>LaboratorioRepository"]
        Model["Domain model · src/model<br/>Entities · Validations · Business rules"]
        DAO["DAO · src/dao<br/>Prepared SQL · Transactions · Locks"]
    end

    DB[("MariaDB 11.8<br/>laboratorio_dental")]
    Legacy["Legacy desktop UI · src/ui<br/>macroquad · compiled but inactive"]

    Browser -->|"HTTP :8080"| Web
    Web --> UI
    Web --> Controller
    Controller --> Model
    Controller --> Repository
    Repository --> Model
    Repository --> DAO
    DAO --> DB
    Legacy -.-> Controller
```

| Layer | Location | Responsibility |
|:---|:---|:---|
| Entry point | [`src/main.rs`](../src/main.rs) | Bind `0.0.0.0:8080`, print local/LAN URLs, graceful shutdown on Ctrl+C/SIGTERM. |
| Web | [`src/web/`](../src/web) | Routes, auth middleware, sessions, CSRF, flash messages, HTML rendering, concurrency fingerprints. |
| Templates/static | [`templates/`](../templates), [`static/`](../static) | Minijinja HTML templates, responsive CSS, progressive JavaScript. |
| Controllers | [`src/controller/`](../src/controller) | Orchestrate form/work flows and state decisions over the repository. |
| Repository | [`src/repository/`](../src/repository) | Data-access contract and implementation coordinating DAOs. |
| Domain model | [`src/model/`](../src/model) | Entities, enums, validations, pricing, capacity, state machine, responsible-party rules. |
| DAO | [`src/dao/`](../src/dao) | Parameterized SQL, row mapping, transactions, row locks. |
| Config | [`src/config/`](../src/config) | MariaDB connection settings from environment variables. |
| Legacy UI | [`src/ui/`](../src/ui) | Original macroquad desktop interface. Kept for reference; not started by `main.rs`. |

### Request lifecycle

1. **TCP accept** on `0.0.0.0:8080` by Axum/Hyper under Tokio.
2. **Auth middleware** reads the `lab_session` cookie and resolves a valid server-side session. Missing or expired sessions redirect to `/login`.
3. **CSRF check** on state-changing POST handlers compares `_csrf` with the per-session token using constant-time comparison.
4. **Async/blocking boundary**: synchronous `mysql` operations run inside `tokio::task::spawn_blocking`, so the async runtime is not blocked.
5. **Domain validation and persistence** run through controllers, repository, and DAO.
6. **Render**: Minijinja HTML with auto-escaping, or a `303` redirect with a flash message.

### Concurrency and consistency decisions

| Mechanism | Location | What it prevents |
|:---|:---|:---|
| `tokio::sync::Mutex<()>` write lock | `AppState::escritura` | Concurrent writes racing inside this server process. |
| Hidden version fingerprint (FNV-1a) | `src/web/concurrency.rs` | Stale edit/delete/advance overwriting newer data. Mismatch returns `409 Conflict` or an error flash. |
| `SELECT ... FOR UPDATE` row lock | Technician DAO operations | Concurrent technician assignment/replacement/removal on the same work. |
| Foreign keys (`RESTRICT` + `CASCADE`) | MariaDB schema | Orphan records, invalid clinic/dentist/patient references; automatic cleanup of prosthesis/technician rows when a work is deleted. |

---

## Web implementation

### Server

- Framework: **Axum 0.8** on **Tokio 1**.
- Default bind: `0.0.0.0:8080` — reachable as `http://localhost:8080` and `http://<LAN_IP>:8080`.
- Overrides: `LABORATORIO_WEB_HOST`, `LABORATORIO_WEB_PORT`.
- Graceful shutdown on `Ctrl+C` or Unix `SIGTERM`.
- Startup prints local URL, detected LAN URL, and stop instructions.

### Routes

| Method | Path | Description |
|:---|:---|:---|
| `GET/POST` | `/login` | Login page and credential check. |
| `POST` | `/logout` | Destroy session and clear cookie (CSRF required). |
| `GET` | `/` | Dashboard with capacity and entity counters. |
| `GET/POST` | `/trabajos` | Work list/filter and work creation. |
| `GET` | `/trabajos/nuevo` | New work form. |
| `GET/POST` | `/trabajos/{id}` | Work detail and update. |
| `GET` | `/trabajos/{id}/editar` | Edit form. |
| `POST` | `/trabajos/{id}/estado` | Advance to the next state. |
| `POST` | `/trabajos/{id}/eliminar` | Delete work. |
| `GET/POST` | `/trabajos/{id}/tecnicos[...]` | Technician view, add, replace, remove. |
| `GET/POST` | `/clinicas[...]` | Clinic CRUD. |
| `GET/POST` | `/dentistas[...]` | Dentist CRUD. |
| `GET/POST` | `/pacientes[...]` | Patient CRUD. |
| `GET/POST` | `/trabajadores[...]` | Worker CRUD. |
| `GET` | `/static/app.css`, `/static/app.js` | Static assets. |

All routes except `/login` and static assets are protected by the session middleware.

### Authentication and session design

- The recovery username defaults to `admin`. Set `LABORATORIO_ADMIN_PASSWORD` before startup.
- At startup the password is hashed with **Argon2** and kept in memory. It is **not stored in MariaDB**.
- Successful login generates a 64-hex-character random session token from `rand`/`OsRng`.
- Cookie: `lab_session=<token>; Path=/; HttpOnly; SameSite=Lax; Max-Age=28800` (8 hours).
- Sessions are stored in a server-side `Mutex<HashMap<String, Sesion>>`.
- Each session has its own random CSRF token, embedded as `_csrf` in protected forms.
- Flash messages are stored in the session and consumed on the next rendered page.
- Invalid login waits 250 ms and returns `401`; missing fields return `400`.
- No session ID or credential is ever placed in a URL.

> [!WARNING]
> Cookies do **not** include the `Secure` flag because the app is served over plain HTTP on a LAN. Do not expose this server to the internet.

### Frontend

- **Server-side rendering** with Minijinja 2 and auto-escaping; 16 templates in [`templates/`](../templates).
- **Responsive CSS** in [`static/app.css`](../static/app.css): CSS variables, grid cards, scrollable tables, mobile breakpoint at 760 px.
- **Progressive JS** in [`static/app.js`](../static/app.js):
  - confirmation dialog for delete forms (`data-confirm`);
  - submit button disabled state with `Procesando...`;
  - conditional fields for prosthesis type and responsible party;
  - restore button state on browser back navigation.
- Interface includes success/error alerts, empty states, capacity summaries, filter bar, state badges, and mobile navigation.

### Error handling

- `400` bad form data, `401` invalid login, `403` invalid CSRF, `404` missing page/record, `409` stale edit conflict, `500` database/internal errors.
- Database errors are translated into friendly Spanish messages (duplicate entry, foreign key, data too long, missing required value).
- Domain errors are separated from infrastructure errors via `ErrorDominio` and `PersistenciaError`.

---

## Database

**Engine:** MariaDB 11.8 (`11.8.9-MariaDB` on Debian).  
**Driver:** Rust `mysql` crate 26.  
**Database name:** `laboratorio_dental`.

The base database and tables must already exist. Apply migration 001 manually.

### Entity-relationship overview

```mermaid
erDiagram
    CLINICA ||--o{ DENTISTA : "has"
    CLINICA ||--o{ TRABAJO_DENTAL : "requests"
    DENTISTA ||--o{ TRABAJO_DENTAL : "refers"
    PACIENTE ||--o{ TRABAJO_DENTAL : "receives"
    TRABAJO_DENTAL ||--o| PROTESIS_FIJA : "fixed detail"
    TRABAJO_DENTAL ||--o| PROTESIS_REMOVIBLE : "removable detail"
    TRABAJO_DENTAL ||--o{ TRABAJO_TECNICO : "assigns"
    TRABAJADOR ||--o{ TRABAJO_TECNICO : "works on"
    TRABAJADOR |o--o{ TRABAJO_DENTAL : "withdrawal responsible"
```

| Table | Purpose | Key columns and constraints |
|:---|:---|:---|
| `clinica` | Client dental clinics | `id` PK, `razon_social`, `direccion`, `comuna`, `telefono` |
| `dentista` | Dentists associated with one clinic | `id` PK, `clinica_id` FK → `clinica.id`, `nombre_completo`, `telefono` |
| `paciente` | Patients | `id` PK, `identificador_clinica` UNIQUE, `nombre_completo` |
| `trabajador` | Internal workers and technicians | `id` PK, `nombre_completo`, `funcion` (`TECNICO`, `SECRETARIA`, `ADMINISTRACION`, `TRANSPORTE`, `OTRO`) |
| `trabajo_dental` | Work orders | `id` PK, `codigo` UNIQUE, FKs to clinic/patient/dentist/worker, `descripcion`, `indicaciones_especiales`, `fecha_retiro`, withdrawal responsible fields, `tipo` (`FIJA`/`REMOVIBLE`), `estado` |
| `protesis_fija` | Fixed prosthesis detail (1:1 with work) | `trabajo_id` PK/FK → `trabajo_dental.id` ON DELETE CASCADE, `material`, `cantidad_unidades`, `valor_unitario DECIMAL(12,2)` |
| `protesis_removible` | Removable prosthesis detail (1:1 with work) | `trabajo_id` PK/FK → `trabajo_dental.id` ON DELETE CASCADE, `estructura`, `cantidad_piezas`, `valor_unitario DECIMAL(12,2)` |
| `trabajo_tecnico` | Technicians assigned to works (N:M) | Composite PK (`trabajo_id`, `trabajador_id`), FKs → `trabajo_dental.id` ON DELETE CASCADE and `trabajador.id` RESTRICT |

### Data access decisions

- All queries use **parameterized statements** via the `mysql` crate; values are passed as parameters, not string-concatenated SQL.
- Work creation, update, and deletion use **transactions**.
- The composite foreign key `(dentista_id, clinica_id)` → `dentista(id, clinica_id)` guarantees at database level that the work dentist belongs to the work clinic.
- Row mapping handles MariaDB typed `DATETIME` values (`Value::Date`) as well as string dates.
- Each operation opens and closes its own connection (same model as the original application); there is no connection pool yet.

### Database configuration

| Variable | Default | Description |
|:---|:---|:---|
| `LABORATORIO_DB_HOST` | `localhost` | MariaDB host |
| `LABORATORIO_DB_PORT` | `3306` | MariaDB port |
| `LABORATORIO_DB_USER` | `root` | Database user |
| `LABORATORIO_DB_PASSWORD` | empty | Database password |
| `LABORATORIO_DB_NAME` | `laboratorio_dental` | Database name |

---

## Quick start

### Requirements

- Rust stable toolchain with Cargo (edition 2021).
- MariaDB 11.x running locally or reachable on the LAN.
- Existing `laboratorio_dental` schema and data.

### Setup

```bash
# 1. Clone the repository
git clone https://github.com/hansmmenares-del/HMLAB.git
cd HMLAB

# 2. Configure the database account and recovery password
export LABORATORIO_DB_HOST=localhost
export LABORATORIO_DB_PORT=3306
export LABORATORIO_DB_USER=hmlab
export LABORATORIO_DB_PASSWORD='your-database-password'
export LABORATORIO_DB_NAME=laboratorio_dental
export LABORATORIO_ADMIN_USER=admin
export LABORATORIO_ADMIN_PASSWORD='change-this-password'

# 3. Apply once with a migration account, then start
mariadb -h "$LABORATORIO_DB_HOST" -P "$LABORATORIO_DB_PORT" -u migration_user -p "$LABORATORIO_DB_NAME" < migrations/001_operaciones.sql
mariadb -h "$LABORATORIO_DB_HOST" -P "$LABORATORIO_DB_PORT" -u migration_user -p "$LABORATORIO_DB_NAME" < migrations/002_arancel_y_laboratorio.sql
mariadb -h "$LABORATORIO_DB_HOST" -P "$LABORATORIO_DB_PORT" -u migration_user -p "$LABORATORIO_DB_NAME" < migrations/003_secuencias_demo.sql
cargo run --release
```

Expected startup output:

```text
Servidor del Laboratorio Dental iniciado.
  Local:  http://localhost:8080
  Red:    http://192.168.0.88:8080
Presione Ctrl+C para detener el servidor.
```

### Access

| Destination | URL |
|:---|:---|
| Local browser | `http://localhost:8080` |
| Another device on the LAN | `http://<SERVER_LAN_IP>:8080` |
| Login | Recovery admin or an account created in Accesos |
| Stop server | `Ctrl+C` in the terminal, or `SIGTERM` |

### LAN checklist

1. Find the server IP: `hostname -I` or `ip -4 addr show`.
2. Connect the client device to the same LAN/Wi-Fi (not a guest network with client isolation).
3. Allow inbound TCP port `8080` if a firewall is active.
4. Open `http://<SERVER_LAN_IP>:8080/login`.

---

## Security and limitations

| Topic | Current state |
|:---|:---|
| **Password storage** | Argon2 hashes for managed users in MariaDB. The recovery password comes from the environment. |
| **Transport security** | Plain HTTP on the LAN. No TLS, no HSTS, cookie has no `Secure` flag. Use only on a trusted local network; never port-forward to the internet. |
| **Sessions** | In memory, 8-hour lifetime, invalidated on logout and server restart. Restart logs out all users. |
| **CSRF** | Protected POST forms require a per-session token. Login POST is not CSRF-protected. |
| **Brute force** | Failed login waits 250 ms; there is no account lockout or rate limiter. Argon2 also slows guessing. |
| **Concurrency scope** | Locks and version fingerprints protect one running server process. Direct database edits or a second server process are outside this protection. |
| **Activities/history** | Domain model includes history and activity logic, but the schema has no activity/history table. Work detail shows model history/activity data read-only; activity write methods are covered by unit tests. |
| **Connection management** | One connection per operation; no pool. Adequate for a small LAN, not for high request rates. |
| **Legacy code** | `src/ui` (macroquad desktop UI) remains compiled but inactive, so the dependency stays in `Cargo.toml`. |
| **Database scripts** | Migration 001 extends an existing HMLAB database. |

---

## Project structure

```text
.
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── src/
│   ├── main.rs                  # Web server entry point + graceful shutdown
│   ├── config/                  # MariaDB connection configuration
│   ├── model/                   # Domain entities, enums, validations, rules
│   ├── controller/              # Primary, Secondary, Terciary controllers
│   ├── repository/              # LaboratorioRepository + implementation
│   ├── dao/                     # MariaDB DAO implementations + SQL helpers
│   ├── web/                     # Axum handlers, auth, sessions, CSRF, render
│   ├── ui/                      # Legacy macroquad desktop UI (inactive)
│   ├── assets/                  # SVG banner used by this README
│   └── README.md                # This file
├── templates/                   # 16 Minijinja HTML templates (Spanish UI)
├── static/
│   ├── app.css                  # Responsive styles
│   └── app.js                   # Confirm, loading, conditional fields
└── target/                      # Build output (ignored by Git)
```

---

## Verification

| Check | Result |
|:---|:---|
| `cargo check --all-targets` | **0 warnings, 0 errors** |
| `cargo test` | **35 passed, 0 failed** |
| `cargo build` | Passed |


---

## Roadmap

- [ ] HTTPS/TLS support and `Secure` cookies.
- [ ] Database connection pool.
- [ ] Activity and history persistence tables plus UI.
- [ ] Remove legacy `src/ui` and `macroquad` when the desktop UI is no longer needed.

---

<p align="center">
  <b>HMLAB · Laboratorio HM Dental</b><br>
  Built with Rust, Axum, Tokio, Minijinja, and MariaDB.
</p>

<p align="center">
  <a href="https://github.com/hansmmenares-del/HMLAB"><img src="https://img.shields.io/badge/GitHub-HMLAB-181717?style=for-the-badge&logo=github&logoColor=white" alt="GitHub HMLAB"></a>
  <a href="https://github.com/hansmmenares-del/HMLAB/issues"><img src="https://img.shields.io/badge/Issues-Report%20a%20bug-E11D48?style=for-the-badge&logo=githubissues&logoColor=white" alt="Report an issue"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Powered%20by-Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Powered by Rust"></a>
</p>
