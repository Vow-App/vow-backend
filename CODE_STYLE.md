# Code Style

## Rust

- Formatting: `cargo fmt --all`
- Linting: `cargo clippy --all-targets --all-features -- -D warnings`
- Error handling: avoid `unwrap()` / `expect()` in business logic.

## Logging

- Use structured JSON logs via `tracing`.
- Do not log secrets or PII.

## API errors

- Return structured error payloads.
- Prefer explicit error codes suitable for clients.
