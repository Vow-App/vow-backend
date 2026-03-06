# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/moderation services/moderation
RUN cargo build -p moderation --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/moderation /app/moderation
USER app
EXPOSE 8090
ENTRYPOINT ["/app/moderation"]
