#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local targets target
  targets=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return 0; fi
  done <<< "$targets"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

# Channel 1.85 and release 1.85.0 are different rustup toolchain names. Accept either.
# A missing 1.85 toolchain is an error: this gate has no skip path.
resolve_msrv() {
  local show=${1:-quiet} line name
  MSRV=
  # bash only: the prerequisite tests run this before cargo, with a PATH that has no awk.
  while IFS= read -r line; do
    name=${line%% *}
    case "$name" in
      1.85.*|1.85-*) MSRV=$name; break ;;
    esac
  done < <(rustup toolchain list)
  if rustup run 1.85 rustc --version >/dev/null 2>&1; then
    [ -n "$MSRV" ] || MSRV=1.85
    if [ "$show" = show ]; then rustup run 1.85 rustc --version; fi
    return 0
  fi
  if [ -n "$MSRV" ] && rustup run "$MSRV" rustc --version >/dev/null 2>&1; then
    if [ "$show" = show ]; then rustup run "$MSRV" rustc --version; fi
    return 0
  fi
  fail "required Rust toolchain 1.85 is not installed (rustup toolchain install 1.85 --profile minimal)"
}

for tool in node cargo ruff rustup; do require_tool "$tool"; done
require_target thumbv7em-none-eabihf
resolve_msrv
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[\w.-]+\/[\w.-]+(?:\/[\w.-]+)*@[0-9a-fA-F]{40} # \S+\s*$/;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
        console.error(`gate: ERROR: workflow actions must be pinned by full commit hash: ${folder}/${name}:${index + 1}`);
        process.exitCode = 1;
      }
    }
  }
}
JS

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY'
import json
import pathlib
import re
import sys

try:
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))

    def field(name):
        matches = re.findall(rf"^{name}:\s*(.*?)\s*$", citation, re.MULTILINE)
        if len(matches) != 1:
            raise ValueError(f"CITATION.cff needs one {name}")
        value = matches[0]
        return json.loads(value) if value.startswith('"') else value

    if field("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff cff-version must be 1.2.0")
    title = field("title")
    if not title or zenodo.get("title") != title:
        raise ValueError("release titles must be nonempty and equal")
    license_name = "MIT OR Apache-2.0"
    if field("license") != license_name or zenodo.get("license") != license_name:
        raise ValueError("release licenses must be MIT OR Apache-2.0")
    for name in ("doi", "publication_date"):
        if zenodo.get(name) != "":
            raise ValueError(f".zenodo.json {name} must be empty")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json needs creators")
    if any(not isinstance(creator, dict) or creator.get("orcid") != ""
           for creator in creators):
        raise ValueError(".zenodo.json creator orcid must be empty")
    for match in re.finditer(
        r'^\s*(?:-\s*)?(orcid|doi|date-released):[^\S\n]*(.*)$', citation, re.MULTILINE
    ):
        if match[2].strip() != '""':
            raise ValueError(f"CITATION.cff {match[1]} must be absent or empty quotes")
except (OSError, ValueError, AttributeError, TypeError) as error:
    print(f"gate: ERROR: release files: {error}", file=sys.stderr)
    sys.exit(1)
PY

step "crates.io package: file list and size"
python3 -I <<'PY'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

# Same paths as the test package_contents_are_complete_and_private_free in tests/compatibility.rs.
# Extra path: docs/compatibility.md (include_str! in tests/compatibility.rs).
EXTRA = ("docs/compatibility.md",)
ROOT_FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def error(message):
    print(f"gate: ERROR: crates.io package: {message}", file=sys.stderr)
    sys.exit(1)


try:
    run = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as failure:
    error(f"cargo package --list cannot run: {failure}")
if run.returncode != 0:
    error(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line for line in run.stdout.splitlines() if line]
for path in paths:
    if not (path in ROOT_FILES or path in EXTRA or path.startswith("src/")):
        error(f"path is not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        error(f"required path is not in the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    error(f"archive is {size} bytes, more than {LIMIT} bytes")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "Python lint v1"
PY_FILES=$(find tools tests -name '*.py' 2>/dev/null | sort || true)
ruff check --config tools/lint/ruff-baseline.toml $PY_FILES
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test: default and force-soft-floats, fixtures and exact edge bits"
CHECK=$(mktemp -d "$PWD/target/compatibility.XXXXXX")
NUMCORE_BIT_TABLE="$CHECK/default.bits" cargo test --offline --locked $J --workspace
NUMCORE_BIT_TABLE="$CHECK/soft.bits" cargo test --offline --locked $J --workspace --features libm/force-soft-floats
cmp "$CHECK/default.bits" "$CHECK/soft.bits"

# Cargo reports dependency locations; do not assume a particular artifact layout.
link_paths() {
  python3 -c 'import json, pathlib, sys
for line in sys.stdin:
    item = json.loads(line)
    if item.get("reason") == "compiler-artifact":
        for name in item.get("filenames", []):
            if name.endswith(".rlib"):
                print("-Ldependency=" + str(pathlib.Path(name).parent))'
}
step "README dual_derivative_example doctest"
LINKS=$(cargo build --offline --locked $J --message-format=json | link_paths)
mapfile -t LINK_ARGS <<< "$LINKS"
rustdoc --test --edition=2024 README.md --extern ricemath_core=target/debug/libricemath_core.rlib "${LINK_ARGS[@]}"

step "offline package list and fresh unpacked build (not a crates.io publish check)"
cargo package --list --offline --locked --allow-dirty
cargo package --offline --locked --allow-dirty --no-verify --target-dir "$CHECK/package"
mkdir "$CHECK/unpacked"
tar -xf "$CHECK/package/package/ricemath-core-0.1.3.crate" -C "$CHECK/unpacked"
cargo build --offline --locked $J --manifest-path "$CHECK/unpacked/ricemath-core-0.1.3/Cargo.toml" --target-dir "$CHECK/build"

step "tests of the unpacked package (cargo test --offline, more than 0 tests)"
cargo test --offline --locked $J --manifest-path "$CHECK/unpacked/ricemath-core-0.1.3/Cargo.toml" --target-dir "$CHECK/unpacked-test" 2>&1 | tee "$CHECK/unpacked-test.log"
UNPACKED_TESTS=$(python3 -I -c 'import re, sys
print(sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", open(sys.argv[1]).read(), re.M)))' "$CHECK/unpacked-test.log")
[ "$UNPACKED_TESTS" -gt 0 ] || fail "the unpacked package ran no test"
printf 'unpacked package: %s tests passed\n' "$UNPACKED_TESTS"

step "MSRV 1.85 check and compatibility tests"
resolve_msrv show
cargo +"$MSRV" check --offline --locked $J --workspace --all-targets --target-dir "$CHECK/msrv"
cargo +"$MSRV" test --offline --locked $J --test compatibility --target-dir "$CHECK/msrv"

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
LINKS=$(cargo build --offline --locked $J --target thumbv7em-none-eabihf --message-format=json | link_paths)
mapfile -t LINK_ARGS <<< "$LINKS"
rustc --edition=2024 --crate-type lib --emit=metadata tests/compatibility.rs \
  --target thumbv7em-none-eabihf \
  --extern ricemath_core=target/thumbv7em-none-eabihf/debug/libricemath_core.rlib \
  "${LINK_ARGS[@]}" -o "$CHECK/thumb-examples.rmeta"

step "native offline Blood: contracts, tests and Rust bit replay"
require_tool blood
command -v blood >/dev/null 2>&1 || fail "required tool blood is not installed"
node --test tests/blood_gate.mjs
node --test tools/blood_page.mjs
node --test tools/blood_bench.mjs
python3 -I tools/blood_gate.py
node --test tests/blood_replay.mjs

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "bibliography register and generated files"
python3 -I tools/bibliography.py --check

printf '\nGATE GREEN\n'
