# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/subscription services/subscription
RUN cargo build -p subscription --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/subscription /app/subscription
USER app
EXPOSE 8089
ENTRYPOINT ["/app/subscription"]
