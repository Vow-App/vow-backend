## Summary

<!-- Describe changes and link to db/graphql-mapping.md if this PR introduces GraphQL/schema work. -->

## Branch policy

- **PRs into `dev`** must come from a `feature/*` or `fix/*` branch.
- **PRs into `main`** must come from `dev` only (release path).

## Mapping / validation

- [ ] If DB/GraphQL: `db/graphql-mapping.md` and `db/validate-report.md` updated (or N/A).

## Commands to run locally

```bash
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Optional: set DATABASE_URL in .env, docker-compose up -d redis && make migrate && cargo run -p api
# scripts/e2e_graphql.sh
```

## CI checks

- [ ] **lint_test** (fmt, clippy, tests, coverage 70%) — required on all PRs.
- [ ] **trivy** (FS) and **gitleaks** — required on all PRs.
- [ ] On PRs into **main** only: **docker_build** and **trivy-image** must pass.
- [ ] `.github/workflows/ci-graphql.yml` green (if applicable, manual run).

## Required reviewers

- [ ] Backend lead
- [ ] Security (if auth/API surface changed)
