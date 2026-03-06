#!/usr/bin/env bash
set -euo pipefail

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found on PATH" >&2
  exit 127
fi

CMD=${1:-all}

case "$CMD" in
  fmt)
    cargo fmt --all -- --check
    ;;
  clippy)
    cargo clippy --all-targets --all-features -- -D warnings
    ;;
  test)
    cargo test --all
    ;;
  all)
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test --all
    ;;
  *)
    echo "Unknown command: $CMD" >&2
    exit 1
    ;;
esac
