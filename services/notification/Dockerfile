# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/notification services/notification
RUN cargo build -p notification --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/notification /app/notification
USER app
EXPOSE 8088
ENTRYPOINT ["/app/notification"]
