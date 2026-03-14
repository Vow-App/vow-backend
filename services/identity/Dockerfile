# syntax=docker/dockerfile:1
FROM rustlang/rust:nightly as builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY api api
COPY crates crates
COPY services services
RUN cargo build -p identity --release

FROM debian:bookworm-slim
RUN useradd -m app
WORKDIR /app
COPY --from=builder /app/target/release/identity /app/identity
USER app
EXPOSE 8080
ENTRYPOINT ["/app/identity"]
