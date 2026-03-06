# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/messaging/gateway services/messaging/gateway
RUN cargo build -p messaging-gateway --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/messaging-gateway /app/messaging-gateway
USER app
EXPOSE 8086
ENTRYPOINT ["/app/messaging-gateway"]
