#!/usr/bin/env bash
set -euo pipefail

if ! command -v sqlx >/dev/null 2>&1; then
  echo "sqlx-cli not found. Install with: cargo install sqlx-cli --no-default-features --features postgres" >&2
  exit 127
fi

DATABASE_URL=${DATABASE_URL:-${SUPABASE_DATABASE_URL:-}}

if [[ -z "${DATABASE_URL}" ]]; then
  echo "DATABASE_URL or SUPABASE_DATABASE_URL must be set" >&2
  exit 1
fi

sqlx migrate run --source ./db/migrations
