# Changelog

All notable changes to this crate are recorded here. The format follows Keep a Changelog, and the
crate follows Semantic Versioning.

## Unreleased

- Blood hot paths use exact single-word division, idiomatic checked propagation and replay ownership transfers/views; native step-budget tests and Rust bit replay preserve the public API and numerical results. Changed Blood signatures: none.

- Blood user page with installation, function coverage and a workspace example checked against its documented code and output.

- Native Blood dual module: account for all seven functions in both precisions; Blood 0.0.25 cannot express their const-generic fixed-array type, so each is explicitly unported and unsupported replay rows fail.

- Native Blood bulk port: summaries, limits, histograms and group validation with native tests and Rust bit replay; optional borrowed-output mutation prevents `BulkStatistics::record` in Blood 0.0.25.

- Native Blood fraction port: all 16 public functions of `Fraction` with native tests and bit replay against the Rust table.

- Native Blood measured port: enforce fresh offline tests and bit replay with package restrictions and damaged-table checks in the gate.

- Release check: the script works with the bash 3.2 of macOS (empty argument lists are guarded under `set -u`).
- Release check: every test target outside the package runs from the checkout, with `--no-fail-fast`, and the script fails at the end when any run failed.
- Text files have LF line ends in every checkout (`.gitattributes`).
- NOTICE: the licence of libm (the only dependency) is MIT, as its Cargo.toml says, not MIT OR Apache-2.0. No code change.
- Test fix: the `usize::MAX` expected value is 2^32 - 1 for `f64` and 2^32 for `f32` on 32-bit systems. On riscv64 a NaN is compared as a NaN only. No change to any result.
- Test fix: the layout test takes the alignment of `f64` from the system (4 on 32-bit x86 Linux inside a struct, 8 elsewhere). On riscv64 the NaN conversion test checks only that the result is a NaN. No change to any result.

## 0.1.3 - 2026-12-26

- New type `Fraction`: one exact fraction of two `i128` integers, always reduced, with checked arithmetic, an exact order, `to_float` (one rounding, ties to even) and `from_float_exact`. No operator traits. No change to existing functions or their results.
- New module `measured`: `Measured`, `Uncertain`, `Unavailable`, `Field` and `UncertainError` for numbers with a standard deviation.
- `Measured::from_fraction` makes an input with deviation 0 from a `Fraction`, rounded once to nearest; it returns `None` when the value cannot be a float.
- `WarningKind::OutsideCalibration` (text `outside_calibration: <input>`). `Measured::exact`, `value` and `std_dev` are `const fn`. New sealed trait `measured::MeasuredFloat` (f32, f64), a supertrait of `Float`, bounds `Measured::new`, `exact` and `from_fraction`; its method names start with `measured_`. No change to a float bit.
- New module `bulk` (no allocation): `RunningSummary` (count, failed, mean, variance, smallest and largest with their rows; Welford update, pairwise merge), `LimitCount`, `Histogram` with `quantile_bounds`, `Groups`, `BulkStatistics` and `BulkError`. Rows pushed in order give equal bits for any chunk size; after a `merge` the last bits of the mean and the variance can differ. No change to a float bit.
- Rust: `Measured::<f32>::constant` and `Measured::<f64>::constant` make a measured value in a `const` item. A bad `std_dev` panics (a build error in a `const` item).
- `UncertainError`, `Unavailable` and `BulkError` implement `core::error::Error`, so `?` on `Measured::new` works in a `Box<dyn Error>` function. No change to a function or a result.
- Doc comments of `Dual`, `Fraction` and `Measured` functions get a `# References` part that names the method section. No result changes.
- The GitHub `gate` workflow runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests; task branches are gated on the owner's machines. No code change.

## 0.1.2 - 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 - 2026-12-08

- Package and release fixes. No result bits changed.

## 0.1.0 - 2026-12-07

- Sealed `Scalar`, `BaseFloat`, `Real` and `Float` bounds for f32 and f64.
- Fixed-size dual numbers with arithmetic and elementary functions, checked against independent
  value and derivative fixtures.
- Always `no_std`, no allocation, MSRV 1.85 and only libm with its default features.
- Offline package validation, both libm feature choices and compatibility guidance.
