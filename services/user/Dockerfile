# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/user services/user
RUN cargo build -p user --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/user /app/user
USER app
EXPOSE 8081
ENTRYPOINT ["/app/user"]
