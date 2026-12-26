#!/usr/bin/env bash
# Release check for one system: package the crate, unpack it in a temporary folder, run
# `cargo test` (or `cross test`) there, then run the bit tests of the fixtures from the checkout.
# Usage: tools/release/release_ci_test.sh cargo
#        tools/release/release_ci_test.sh cross <target>
# The caller has fetched the dependencies (cargo fetch --locked); every cargo call is offline.
set -euo pipefail
tool=${1:?tool (cargo or cross) is needed}
target=${2:-}
case "$tool" in
  cargo) ;;
  cross) [ -n "$target" ] || { echo "release_ci_test: cross needs a target" >&2; exit 1; } ;;
  *) echo "release_ci_test: unknown tool $tool" >&2; exit 1 ;;
esac
repo=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
args=()
if [ -n "$target" ]; then args=(--target "$target"); fi

cd "$repo"
cargo package --no-verify --allow-dirty --offline --target-dir "$work/package"
mkdir "$work/unpacked"
tar -xf "$work"/package/package/ricemath-core-*.crate -C "$work/unpacked"
status=0
(
  cd "$work"/unpacked/ricemath-core-*/
  "$tool" test --offline --locked --no-fail-fast ${args[@]+"${args[@]}"} 2>&1 | tee "$work/unpacked.log"
) || status=1
python3 -I -c 'import re, sys
n = sum(int(m) for m in re.findall(r"^test result: ok\. (\d+) passed", open(sys.argv[1]).read(), re.M))
print("unpacked package: %d tests passed" % n)
sys.exit(0 if n > 0 else 1)' "$work/unpacked.log" || status=1

cd "$repo"
"$tool" test --offline --locked --no-fail-fast ${args[@]+"${args[@]}"} \
  --test float_bits --test function_fixtures --test fraction --test measured \
  --test dual_arithmetic --test dual_functions --test bulk || status=1
exit "$status"
