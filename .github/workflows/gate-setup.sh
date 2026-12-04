#!/usr/bin/env bash
# Install prerequisites before the offline gate runs.
set -euo pipefail
cd "$(dirname "$0")/../.."
rustup target add thumbv7em-none-eabihf
python3 -m pip install --user --break-system-packages ruff==0.17.6
cargo fetch --locked
