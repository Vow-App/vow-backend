# syntax=docker/dockerfile:1
FROM rustlang/rust:nightly as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services services
RUN cargo build -p matching --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/matching /app/matching
USER app
EXPOSE 8083
ENTRYPOINT ["/app/matching"]
