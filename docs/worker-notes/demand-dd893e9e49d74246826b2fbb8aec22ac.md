# demand-dd893e9e: NUMCORE-REFACTORY-2-CHECK-LINTS

Plan: clear ruff S603 in tools/lint/check_lints.py (subprocess.run of ruff), drop its pair from
tools/lint/ruff-baseline.toml, keep behaviour and gate green. No Rust change, baseline.txt untouched
(no Rust site listed).
- fixed S603 via literal argv (/usr/bin/env ruff ... tools tests), S607 avoided; lint checks pass; running gate next
- tools/gate.sh: GATE GREEN. Done. Rust files, baseline.txt, fixtures and public API untouched.
