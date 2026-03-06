# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/interaction services/interaction
RUN cargo build -p interaction --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/interaction /app/interaction
USER app
EXPOSE 8084
ENTRYPOINT ["/app/interaction"]
