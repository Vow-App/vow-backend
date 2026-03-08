## Summary

<!-- Describe changes and link to db/graphql-mapping.md if this PR introduces GraphQL/schema work. -->

## Mapping / validation

- [ ] If DB/GraphQL: `db/graphql-mapping.md` and `db/validate-report.md` updated (or N/A).

## Commands to run locally

```bash
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Optional: docker-compose up -d postgres redis && make migrate && cargo run -p api
# scripts/e2e_graphql.sh
```

## CI checks

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `.github/workflows/ci-graphql.yml` green (if applicable)

## Required reviewers

- [ ] Backend lead
- [ ] Security (if auth/API surface changed)
