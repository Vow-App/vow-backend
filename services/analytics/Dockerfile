# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/analytics services/analytics
RUN cargo build -p analytics --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/analytics /app/analytics
USER app
EXPOSE 8091
ENTRYPOINT ["/app/analytics"]
