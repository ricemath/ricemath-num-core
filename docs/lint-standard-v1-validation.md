# Lint standard v1 validation

Task: NUMCORE-LINT-STANDARD-V1, work packet revision 1. Verified on 2026-12-05.
Base revision: `979107c0773d5571958f41b3dc11fec9fbb5ccec`.
The reviewed tree adds this report and the required worker notes only; numerical source,
fixtures, generators, lockfile, lint tables, baselines and gate wiring are unchanged.

## Inherited wiring

`cargo metadata --offline --locked --no-deps --format-version 1` identifies one workspace
member, `ricemath-core` 0.1.0. Its `[lints]` table contains only `workspace = true`.
The workspace Rust and Clippy tables match the v1 texts checked by
`tools/lint/check_lints.py`. `.cargo/config.toml` selects `tools/lint` for Clippy configuration.
`src/lib.rs` forbids unsafe code. No missing wiring was found.

The declared gate, `nice -n 10 tools/gate.sh`, runs formatting, workspace Clippy over all
targets with `-D warnings`, the v1 checker and its mutation self-test, public function
documentation checks, Python lint and shell syntax checks. Cargo build and test steps use
`--offline --locked` and two jobs. Its prerequisite checks require the tools, MSRV toolchain
and microcontroller target; there is no mandatory-check skip path.

## Measured baseline

| Measure | Base | Reviewed tree |
|---|---:|---:|
| Rust lint exceptions, total | 1 | 1 |
| `src/float.rs`, `clippy::cast_possible_truncation` | 1 | 1 |
| Python per-file ignored rule pairs | 1 | 1 |

The Rust exception is on `round_to_f32`, with reason: "f64 to f32 rounds to nearest once;
that is the stated rule". Its native `x as f32` expression is preserved. The Python pair is
`tools/lint/check_lints.py` / `S603`. Neither baseline grows.

## Validation commands and results

- `nice -n 10 python3 -I tools/lint/check_lints.py`: passed, 1 baseline exception.
- `nice -n 10 python3 -I tools/lint/check_lints.py --self-test`: passed, all 3 mutations rejected.
- `nice -n 10 tools/gate.sh`: passed with exit status 0 and final line `GATE GREEN`.

The full run passed all 28 gate prerequisite regression tests, workflow pin and release
metadata checks, both fixture/generator manifest entries, documentation sections for seven
public functions, formatting, workspace Clippy with warnings denied, lint checker and its
three mutation checks, Ruff and shell syntax checks. Each libm configuration passed 21 Rust
unit/integration tests and 11 rustdoc tests; the emitted bit tables compared equal. The README
doctest, offline package creation and fresh unpacked build, MSRV workspace check and four
compatibility tests, warnings-denied documentation build, microcontroller no_std build and
compilation of its compatibility examples all passed. No mandatory step was skipped.

Cargo reported one nonfatal last-use cache database-lock warning during MSRV validation;
the affected commands completed successfully. Package creation reported the expected warnings
that integration tests are excluded from the package; both configurations had already run them.

Tool versions: rustc and cargo 1.100.1, Clippy 0.1.100, rustfmt 1.11.0-stable,
Python 3.14.4, Ruff 0.17.3 and Node v22.22.1. The gate resolved its installed
MSRV toolchain to rustc 1.85.1.

## Acceptance evidence

- Given the current workspace, when the declared gate checks inherited v1 settings,
  formatting and workspace Clippy, then all must pass. Evidence: the v1 checker,
  its existing mutation self-test, and the gate's formatting and Clippy commands.
- Given the reviewed tree, when the complete declared gate runs, then fixture integrity,
  fixture replay, compatibility and every other mandatory step must pass with `GATE GREEN`.
  Evidence: existing Rust tests in `tests/function_fixtures.rs`, `tests/float_bits.rs`,
  `tests/dual_arithmetic.rs`, `tests/dual_functions.rs` and `tests/compatibility.rs`,
  exercised by the gate under default and force-soft-floats configurations.
- Given the documented native rounding rule, when lint exceptions are counted and Rust
  bit tests run, then the baseline remains one Rust exception and rounding remains unchanged.
  Evidence: the v1 checker, `tests/float_bits.rs::work_conversion_is_exact_and_rounds_once`,
  `tests/float_bits.rs::float_methods_have_the_exact_reference_bits` and
  `tests/compatibility.rs::same_bits_with_both_libm_feature_sets`.

No new tests are needed for this documentation-only verification. Existing checks exercise
all requested behavior, including rejected lint regressions. No task plan or Petri net changes.
