#!/usr/bin/env bash
set -euo pipefail
cargo run -p xrbridge-analyzer -- "$1"
