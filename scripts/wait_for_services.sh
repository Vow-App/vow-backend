#!/usr/bin/env bash
# Wait for Postgres, Redis (and optionally MinIO). Use after docker-compose up -d.

set -euo pipefail

POSTGRES_URL=${DATABASE_URL:-${SUPABASE_DATABASE_URL:-postgresql://postgres:postgres@localhost:5432/vow}}
REDIS_URL=${REDIS_URL:-redis://localhost:6379}

echo "Waiting for Postgres..."
until sqlx database setup --database-url "$POSTGRES_URL" 2>/dev/null; do
  sleep 1
done
echo "Postgres ready."

echo "Waiting for Redis..."
until redis-cli -u "$REDIS_URL" ping 2>/dev/null | grep -q PONG; do
  sleep 1
done
echo "Redis ready."

echo "Services ready."
