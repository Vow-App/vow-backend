# DDL validation report

## Summary

The SQLx migrations implement the provided DDL semantics under schema `vow` without renaming tables/columns.

## Notable constraints/inconsistencies in the provided DDL

- `vow.profiles.birth_date` is `NOT NULL` but the CHECK constraint includes `birth_date is null OR ...`. This is redundant but valid; migrations keep it unchanged.

- `vow.message_reactions` has foreign keys but no primary key or unique constraint in the provided DDL. The migrations keep it unchanged to avoid changing semantics.

## Partitioning

Operationally, partitioning `vow.messages` by month conflicts with the provided DDL because Postgres requires partitioned tables to have PRIMARY KEY / UNIQUE constraints that include the partition key.

The provided DDL defines `messages_pkey` on `id` only and does not include `sent_at`, so the migrations keep `vow.messages` as a non-partitioned table.

A future migration can introduce partitioning by changing the primary key (for example, to include `sent_at`) which would be a semantic change and must be explicitly approved.

---

## feature/create-src: GraphQL and domain alignment (create-data.sql)

- **Mapping doc:** `db/graphql-mapping.md` — produced from `create-data.sql` (L1–620). Every table and enum is listed with exact Postgres types, nullability, defaults, PKs, FKs, and index recommendations.
- **Domain models:** No pre-existing Rust domain models at repo root; the new `api` crate introduces domain structs that mirror `create-data.sql` exactly. Enum variants use `#[sqlx(type_name = "...", rename_all = "lowercase")]` to match Postgres labels (e.g. `account_status_enum`: `activated`, `banned`, `deleted`).
- **message_reactions:** DDL has no primary key (create-data.sql L527–534). Implementations treat `(message_id, user_id)` as logical key for upserts; no schema change to create-data.sql.
- **profile_questions:** DDL has no primary key (L580–585); constraint name references `profile_id` but column is `user_id`. Implementations use `user_id` as primary key for single-row-per-user semantics; no change to create-data.sql.
- **top_picks:** `user_id` FK to `vow.users(id)` has no ON DELETE in DDL (L604); only `suggested_user_id` has ON DELETE CASCADE. Documented in mapping; behavior preserved.
- **profiles.birth_date:** CHECK allows `birth_date is null` while column is NOT NULL (L562–564); redundant but valid; no fix applied to DDL.
