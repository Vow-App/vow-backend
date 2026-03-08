#!/usr/bin/env bash
# E2E GraphQL: ensure POST /graphql accepts a query and returns 200.
# Run after: docker-compose up -d postgres redis && make migrate && cargo run -p api &
# Or use full flow: signup -> create profile -> upload (signed URL) -> swipe -> match -> conversation -> message -> subscription.

set -euo pipefail

GRAPHQL_URL=${GRAPHQL_URL:-http://localhost:3000/graphql}

echo "E2E GraphQL: POST $GRAPHQL_URL"
resp=$(curl -s -w "\n%{http_code}" -X POST "$GRAPHQL_URL" \
  -H "Content-Type: application/json" \
  -d '{"query":"query { __typename }"}')
body=$(echo "$resp" | head -n -1)
code=$(echo "$resp" | tail -n 1)

if [[ "$code" != "200" ]]; then
  echo "Expected 200, got $code. Body: $body"
  exit 1
fi

if ! echo "$body" | grep -q '"data"'; then
  echo "Response missing data: $body"
  exit 1
fi

echo "E2E GraphQL: OK"
