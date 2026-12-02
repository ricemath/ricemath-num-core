#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "Python lint v1"
PY_FILES=$(find tools tests -name '*.py' 2>/dev/null | sort || true)
if [ -n "$PY_FILES" ] && have ruff; then ruff check --config tools/lint/ruff-baseline.toml $PY_FILES; fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test: default and force-soft-floats, fixtures and exact edge bits"
CHECK=$(mktemp -d "$PWD/target/compatibility.XXXXXX")
NUMCORE_BIT_TABLE="$CHECK/default.bits" cargo test --offline --locked $J --workspace
NUMCORE_BIT_TABLE="$CHECK/soft.bits" cargo test --offline --locked $J --workspace --features libm/force-soft-floats
cmp "$CHECK/default.bits" "$CHECK/soft.bits"

step "README dual_derivative_example doctest"
cargo build --offline --locked $J
rustdoc --test --edition=2024 README.md --extern ricemath_core=target/debug/libricemath_core.rlib -L dependency=target/debug/deps

step "offline package list and fresh unpacked build (not a crates.io publish check)"
cargo package --list --offline --locked --allow-dirty
cargo package --offline --locked --allow-dirty --no-verify --target-dir "$CHECK/package"
mkdir "$CHECK/unpacked"
tar -xf "$CHECK/package/package/ricemath-core-0.1.0.crate" -C "$CHECK/unpacked"
cargo build --offline --locked $J --manifest-path "$CHECK/unpacked/ricemath-core-0.1.0/Cargo.toml" --target-dir "$CHECK/build"

step "MSRV 1.85 check and compatibility tests"
MSRV=""
if have rustup; then MSRV=$(rustup toolchain list | awk '/^1\.85(\.|-)/ {print $1; exit}'); fi
if [ -n "$MSRV" ]; then
  cargo +"$MSRV" check --offline --locked $J --workspace --all-targets --target-dir "$CHECK/msrv"
  cargo +"$MSRV" test --offline --locked $J --test compatibility --target-dir "$CHECK/msrv"
else
  echo "SKIPPED: Rust 1.85 toolchain is not installed"
fi

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --target thumbv7em-none-eabihf
  rustc --edition=2024 --crate-type lib --emit=metadata tests/compatibility.rs \
    --target thumbv7em-none-eabihf \
    --extern ricemath_core=target/thumbv7em-none-eabihf/debug/libricemath_core.rlib \
    -L dependency=target/thumbv7em-none-eabihf/debug/deps -o "$CHECK/thumb-examples.rmeta"
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

printf '\nGATE GREEN\n'
