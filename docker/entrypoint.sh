#!/bin/sh
set -e

cd /app/rust

DB_FILE="${DATABASE_URL#sqlite://}"
DB_FILE="${DB_FILE%%\?*}"
if [ "$DB_FILE" = "../database/database.sqlite" ]; then
    mkdir -p /app/database
    if [ ! -f /app/database/database.sqlite ]; then
        echo "Creating empty SQLite database at /app/database/database.sqlite"
        : > /app/database/database.sqlite
    fi
fi

if [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
    echo "Running migrations..."
    /app/rust/target/release/laravel-rust-skeleton migrate --force
fi

# Inertia SSR server (port 13714) runs next to the Rust server; the framework
# falls back to client-side rendering if it is not reachable.
if [ "${INERTIA_SSR}" = "true" ] && [ -f /app/rust/bootstrap/ssr/app.js ]; then
    node /app/rust/bootstrap/ssr/app.js &
    SSR_PID=$!
    trap 'kill $SSR_PID 2>/dev/null || true' TERM INT
fi

/app/rust/target/release/laravel-rust-skeleton serve &
APP_PID=$!

# Busy-wait on whichever process exits first, without bash-only `wait -n`.
while kill -0 "$APP_PID" 2>/dev/null && { [ -z "${SSR_PID:-}" ] || kill -0 "$SSR_PID" 2>/dev/null; }; do
    sleep 2
done

exit 0
