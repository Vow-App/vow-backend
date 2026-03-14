# Database

## Local migrations

Set `DATABASE_URL` (typically your Supabase connection string) and run:

- `sqlx migrate run`

There is no Postgres container in this repo's Docker Compose; the backend uses **Supabase** for the database. If you run your own Postgres locally, use a URL like `postgresql://postgres:postgres@localhost:5432/vow`.

## Seed data (insert-data.sql)

`db/insert-data.sql` inserts a demo dataset into the **vow** schema (~1000 users, profiles, matches, messages, etc.). Run it **after** migrations, in the Supabase SQL editor or via `psql`:

- `psql "$DATABASE_URL" -f db/insert-data.sql`

**Note:** The script stores a **MD5-based** `password_hash` in `vow.authentication` (function `hash_password_from_email`). The **Identity** service expects **Argon2** hashes (same `ARGON2_SECRET_SALT` as in .env). To log in via Identity with these users, either re-seed auth via Identity Signup for the emails you need, or replace the hash generation in the script with Argon2 and the same salt.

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
