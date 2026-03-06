# Deployment Checklist (Staging -> Production)

## Secrets / env

- `SUPABASE_DATABASE_URL`
- `SUPABASE_PROJECT_ID=nsrfpmtisupgsrxsdnhu`
- `REDIS_URL`
- `S3_ENDPOINT`, `S3_BUCKET`, `S3_REGION`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`
- `JWT_PRIVATE_KEY` (PEM)
- `JWT_JWKS_URL`
- `ARGON2_SECRET_SALT`
- `OTEL_EXPORTER_URL`
- `RUST_LOG`

## Database

- Ensure `pgcrypto` + `postgis` extensions are enabled.
- Run migrations.
- Validate connection pool limits for Supabase.

## Observability

- Prometheus scraping configured.
- Tracing backend configured (via OTel collector or direct OTLP endpoint).

## Rollout

- Deploy identity first (JWKS consumers depend on it).
- Deploy remaining services.
- Run end-to-end scenario.
