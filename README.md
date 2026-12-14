# Portfolio

Personal portfolio built with Laravel for Rust, Inertia, and Svelte 5.

## Stack

- Laravel for Rust `0.3` (`rust/`)
- Svelte 5 + Inertia v3
- SQLite database at `database/database.sqlite`
- Uploads at `storage/app/public/uploads`

## Structure

- `rust/src/` — routes, handlers, database access, and admin logic
- `rust/resources/js/` — Svelte pages and components
- `rust/database/migrations/` — SQLite schema migrations
- `.github/workflows/ci.yml` — Rust and frontend checks

## Change map

Files changed since `df7796c`, grouped by feature (line numbers at `6695a80`).

### Portfolio–embed link ("Link from Portfolio")

- `rust/resources/js/pages/Admin/Dashboard.svelte`: 124-127, 700-706, 718-720
- `rust/src/admin_data.rs`: 163, 178, 431-448, 458
- `rust/src/admin_data_tests.rs`: 22-105
- `rust/src/portfolio_data.rs`: 180-181, 254, 258, 305, 344, 387-392
- `rust/tests/public_portfolio.rs`: 55-80

### Unlinked embeds only on their own `/view/{slug}` page

- `rust/resources/js/pages/Admin/Dashboard.svelte`: 135
- `rust/src/portfolio_data.rs`: 259-265, 318-331
- `rust/tests/public_portfolio.rs`: 40-43, 69-72, 81-95

### Admin actions redirect to login instead of 403

- `rust/resources/js/pages/Admin/Dashboard.svelte`: 248-251, 292-295
- `rust/src/http/handlers/admin_crud.rs`: 27-29, 35-37, 43-45, 51-53, 59-61
- `rust/src/http/handlers/downloads.rs`: 3, 46-50
- `rust/src/http/handlers/images.rs`: 3, 23-26, 51
- `rust/src/http/handlers/portfolio_csv.rs`: 49
- `rust/tests/images.rs`: 50-62, 85-108

### Mermaid loading state

- `rust/resources/js/pages/View.svelte`: 8, 13, 21-30, 69-73

### New skills added at the top of the list

- `rust/resources/js/pages/Admin/Dashboard.svelte`: 488, 510

### PDF export on `/view/{slug}`

- `rust/resources/js/components/Navbar.svelte`: 126-128
- `rust/resources/js/download-pdf.js`: 1-3, 11-12, 20-25, 51, 64
- `rust/resources/js/pages/View.svelte`: 54-56, 70, 72, 74-77

### Image uploader delete

- `rust/resources/js/pages/Admin/Dashboard.svelte`: 205-219, 789
- `rust/src/http/handlers/images.rs`: 55, 70-98
- `rust/src/routes/web.rs`: 22
- `rust/tests/images.rs`: 49, 109-113, 230-285

## Development

```bash
npm ci --prefix rust
npm run build
cd rust
npm run start:ssr
# In a separate terminal, from rust/:
cargo run -- serve
```

Admin login uses `ADMIN_EMAIL` and `ADMIN_PASSWORD_HASH` from `rust/.env`.

## Production deployment

Build the Rust binary and both frontend bundles from `rust/`:

```bash
npm ci
npm run build
cargo build --release
```

Deploy the full repository layout, including `rust/public/`, `rust/resources/views/`,
`rust/bootstrap/ssr/`, and the production Node dependencies in `rust/node_modules/`.
Run commands from `rust/`; the application reads the SQLite database and uploaded
files from `../database/` and `../storage/`. Put both directories on persistent
storage and migrate the existing database and uploads before switching traffic.
SQLite requires a single server with reliable local persistent storage.

Set production environment variables securely:

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://your-domain.example
APP_KEY=base64:your-unique-production-key
ADMIN_EMAIL=your-admin-email
ADMIN_PASSWORD_HASH='your-bcrypt-password-hash'
DATABASE_URL=sqlite://../database/database.sqlite
INERTIA_SSR=true
SERVER_HOST=127.0.0.1
SERVER_PORT=8000
```

Generate a unique key with `target/release/laravel-rust-skeleton key:generate --show`.
Set a unique bcrypt hash for the administrator password; quote hashes in `.env`
files so `$` characters are not expanded. Do not reuse local credentials. Run
`target/release/laravel-rust-skeleton migrate --force` once per deployment.

Run `npm run start:ssr` and `target/release/laravel-rust-skeleton serve` as
separate supervised processes, starting SSR first. Restart both after each
deployment. Keep port 13714 private; expose the Rust server through an HTTPS
reverse proxy and configure trusted proxies for the actual proxy network.
The framework falls back to client rendering if SSR is unavailable, so monitor
both processes and check that the initial HTML contains page content.

The server, domain, HTTPS proxy, production secrets, process supervisor, backup
policy, and persistent volumes must be configured on the deployment host. Do not
deploy the local `.env` or expose the database and uploads as build artifacts.

## Verification

```bash
cargo fmt --manifest-path rust/Cargo.toml --check
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path rust/Cargo.toml --no-fail-fast
npm run build
```
