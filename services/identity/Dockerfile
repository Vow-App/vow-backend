# syntax=docker/dockerfile:1
FROM rust:1.77 as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/identity services/identity
RUN cargo build -p identity --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/identity /app/identity
USER app
EXPOSE 8080
ENTRYPOINT ["/app/identity"]
