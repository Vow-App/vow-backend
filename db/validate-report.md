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
