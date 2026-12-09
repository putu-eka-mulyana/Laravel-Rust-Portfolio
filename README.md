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

## Development

```bash
npm ci --prefix rust
npm run build
cd rust
cargo run -- serve
```

Admin login uses `ADMIN_EMAIL` and `ADMIN_PASSWORD_HASH` from `rust/.env`.

## Verification

```bash
cargo fmt --manifest-path rust/Cargo.toml --check
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path rust/Cargo.toml --no-fail-fast
npm run build
```
