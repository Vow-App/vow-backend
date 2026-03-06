# Database

## Local migrations

Set `DATABASE_URL` and run:

- `sqlx migrate run`

For local Docker Compose, the default `DATABASE_URL` is:

- `postgresql://postgres:postgres@localhost:5432/vow`

## Supabase migrations

Use the Supabase Postgres connection string as `SUPABASE_DATABASE_URL` / `DATABASE_URL`.

Format:

- `postgresql://<user>:<password>@db.<project-ref>.supabase.co:5432/postgres?sslmode=require`

Project:

- `SUPABASE_PROJECT_ID=nsrfpmtisupgsrxsdnhu`

## Service role (staging/production)

This repository assumes a server-side microservices architecture:

- Backend services connect to Postgres using the Supabase **service_role** connection string.
- Supabase RLS is not used for core backend queries; authorization is implemented inside the services.

Operational notes:

- The service role connection string/key is a server secret and must never be exposed to clients.
- Clients must only call your backend APIs (and never access Supabase directly).

## Extensions

This schema requires:

- `pgcrypto` (for `gen_random_uuid()`)
- `postgis` (for `geography`)

In Supabase these are typically enabled by running `create extension if not exists ...` as a privileged role.

## Partitioning on Supabase

Supabase does not support `pg_partman`. If you later introduce native partitions (e.g. monthly), create each future partition manually with SQL executed against the database.

## RLS guidance

Do not modify the Supabase `auth` schema.

Even if RLS is not used for core backend queries, if you later need to link Supabase Auth users to application users, store the external auth UID in an application column (example pattern):

- `vow.users.auth_uid uuid` (new column) referencing `auth.users.id` is optional.

This repository migrations keep the provided DDL schema unchanged; any auth-link pattern should be added in a separate, explicitly reviewed migration.
