#!/usr/bin/env bash
set -euo pipefail

cargo install sqlx-cli --no-default-features --features postgres
