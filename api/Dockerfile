# syntax=docker/dockerfile:1
FROM rustlang/rust:nightly AS builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY api api
COPY services services
RUN cargo build -p api --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/api /app/api
USER app
EXPOSE 3000
ENTRYPOINT ["/app/api"]
