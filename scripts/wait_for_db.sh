#!/usr/bin/env bash
set -euo pipefail

DATABASE_URL=${DATABASE_URL:-${SUPABASE_DATABASE_URL:-postgresql://postgres:postgres@localhost:5432/vow}}

until sqlx database setup --database-url "$DATABASE_URL" >/dev/null 2>&1; do
  sleep 1
done
