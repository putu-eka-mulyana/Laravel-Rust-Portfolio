# syntax=docker/dockerfile:1

# ---- Rust binary -----------------------------------------------------------
FROM rust:1-bookworm AS rust

WORKDIR /build/rust

COPY rust/Cargo.toml rust/Cargo.lock rust/build.rs rust/rustfmt.toml ./
COPY rust/src ./src
COPY rust/database ./database
COPY rust/tests ./tests

RUN cargo build --locked --release --bin laravel-rust-skeleton

# ---- Frontend bundles (client + SSR) ---------------------------------------
FROM node:22-bookworm AS assets

WORKDIR /build/rust

COPY rust/package.json rust/package-lock.json ./
RUN npm ci

COPY rust/vite.config.js ./
COPY rust/resources ./resources
COPY rust/public ./public

RUN npm run build

# ---- Runtime ---------------------------------------------------------------
# The application expects to run from <repo>/rust and reads/writes:
#   ../database/database.sqlite   (SQLite)
#   ../storage/app/public         (uploads)
#   ../storage/app/private
FROM node:22-bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates sqlite3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=rust /build/rust/target/release/laravel-rust-skeleton /app/rust/target/release/laravel-rust-skeleton

COPY --from=assets /build/rust/bootstrap/ssr /app/rust/bootstrap/ssr
COPY --from=assets /build/rust/public/build /app/rust/public/build

COPY rust/package.json rust/package-lock.json /app/rust/
WORKDIR /app/rust
RUN npm ci --omit=dev && npm cache clean --force

COPY rust/vite.config.js ./vite.config.js
COPY rust/resources/views ./resources/views
COPY rust/database ./database
COPY rust/public/favicon.svg ./public/favicon.svg
COPY public /app/public

RUN mkdir -p /app/database /app/storage/app/public /app/storage/app/private /app/storage/logs

COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

WORKDIR /app/rust

ENV APP_ENV=production \
    APP_DEBUG=false \
    DATABASE_URL=sqlite://../database/database.sqlite \
    INERTIA_SSR=true \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    NODE_ENV=production

EXPOSE 8000

ENTRYPOINT ["entrypoint.sh"]
