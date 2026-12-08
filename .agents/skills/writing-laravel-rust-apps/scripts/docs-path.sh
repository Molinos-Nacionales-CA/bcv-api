#!/bin/sh
set -eu

find_docs() {
    find /usr/local/cargo/registry/src -type d -path '*/laravel-rust-*/docs' 2>/dev/null | sort -V | tail -n 1
}

if [ -d /usr/local/cargo/registry/src ]; then
    docs="$(find_docs)"
else
    cd "$(dirname "$0")/../../../.."
    docs="$(docker compose exec -T app sh -c "find /usr/local/cargo/registry/src -type d -path '*/laravel-rust-*/docs' 2>/dev/null | sort -V | tail -n 1" | tr -d '\r')"
fi

if [ -z "$docs" ]; then
    echo "laravel-rust docs not found; is the app container running?" >&2
    exit 1
fi

printf '%s\n' "$docs"
