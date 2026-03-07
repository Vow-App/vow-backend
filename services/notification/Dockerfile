# syntax=docker/dockerfile:1
FROM rustlang/rust:nightly as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services services
RUN cargo build -p notification --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/notification /app/notification
USER app
EXPOSE 8088
ENTRYPOINT ["/app/notification"]
