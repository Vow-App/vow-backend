# syntax=docker/dockerfile:1
FROM rustlang/rust:nightly as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services services
RUN cargo build -p profile --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/profile /app/profile
USER app
EXPOSE 8082
ENTRYPOINT ["/app/profile"]
