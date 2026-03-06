# Vow Backend (Mono-repo)

## Prerequisites

- Rust (stable)
- Docker + Docker Compose
- `sqlx-cli`:

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

## Commands

- `make dev`
- `make migrate`
- `make test`

## Local services

- Identity: `http://localhost:8080`
- User: `http://localhost:8081`
- Profile: `http://localhost:8082`
- Matching: `http://localhost:8083`
- Interaction: `http://localhost:8084`
- Messaging API: `http://localhost:8085`
- Messaging Gateway: `http://localhost:8086`
- Media: `http://localhost:8087`
- Notification: `http://localhost:8088`
- Subscription: `http://localhost:8089`
- Moderation: `http://localhost:8090`
- Analytics: `http://localhost:8091`

Infra:

- Postgres: `localhost:5432`
- Redis: `localhost:6379`
- MinIO: `http://localhost:9000` (console `http://localhost:9001`)
- Prometheus: `http://localhost:9090`
- Grafana: `http://localhost:3000`

## Environment

See `.env.example`.

## Supabase access model

- Backend services connect to Postgres using the Supabase **service_role** connection string.
- Clients never access Supabase directly.
- Services validate client requests via JWTs issued by the Identity service (JWKS).