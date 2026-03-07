# syntax=docker/dockerfile:1
FROM rustlang/rust:nightly as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services services
RUN cargo build -p messaging-api --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/messaging-api /app/messaging-api
USER app
EXPOSE 8085
ENTRYPOINT ["/app/messaging-api"]
