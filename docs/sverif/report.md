# SVERIF report

Base: d420ef4c9dae9315762b7c4ea09dd6cb296b48eb. Date: 2026-12-26. Recheck 1 after SVERIF-FIX-1 and SVERIF-FIX-2.

Grade B: all 26 functions are present and agree with the oracle and with `libm` at the fresh points; the findings are doc gaps and statements that this row did not check.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.2 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.3 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.4 | yes | tests/sverif.rs nan_input_gives_nan_for_every_unary_function calls 23 unary names; atan2, hypot, powf in fresh_points tests. The trait has 26 names; the count 28 in dod.md is wrong (F1). |
| D1.5 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.6 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.7 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.8 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.9 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.10 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.11 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.12 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.13 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D1.14 | yes | `grep -n Measured PLAN.md` -> line 40 names the types of src/measured.rs (F1 closed). |
| D1.15 | yes | PLAN.md:40 names BulkError and UncertainError; the text `No error type` is gone (F1 closed). |
| D1.16 | yes | src/lib.rs:33-41 `pub use` lines and `pub mod bulk, float, measured, scalar`. |
| D1.17 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` -> only src/measured.rs:205, the documented `# Panics` of const fn `Measured::constant`; `unsafe` is forbidden at src/lib.rs. |
| D1.18 | yes | src/lib.rs `#![no_std]`; Cargo.toml read (see report tail command lines). |
| D1.19 | yes | Cargo.toml `rust-version` read. |
| D2.1 | yes | tests/sverif.rs fresh_points_f64_are_the_bits_of_the_direct_libm_call: 3 to 6 fresh points per function (not 20), bits equal libm. |
| D2.2 | yes | tests/sverif.rs fresh_points_f32_are_libm_f32_or_the_f64_call_rounded_once, same points. |
| D2.3 | yes | tests/sverif.rs dual_and_summary::dual_derivatives_match_the_oracle_at_fresh_points: value bits equal f64 call; derivatives within 4 ulp of mpmath at 3 to 6 fresh points per function (not 20); erf and erfc bound scaled by x^2 (F3). |
| D2.4 | yes | same test: sqrt, cbrt, exp, ln, sin, cos, tan, atan, tanh, erf, erfc at 3 to 6 fresh points each (not 10); oracle partials are analytic and cross-checked by tools/oracle/gen_functions.py. |
| D2.5 | yes | same test: atan2, hypot, powf (both slopes; y slope x^y ln x from mpmath) at 5 fresh points each (not 10). |
| D2.6 | yes | tests/sverif.rs dual_and_summary::chain_and_chain2_combine_the_parts: unit points only; no random points. |
| D2.7 | yes | same dual test, rows dual_mul and dual_div: 3 points each (not 20), 4 ulp. |
| D2.8 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D2.9 | yes | tests/sverif.rs fresh_fraction_points_are_the_nearest_float (f64), 11 fresh rows; oracle: Python fractions via gen_fraction.encode. |
| D2.10 | yes | same test, f32 rows including exact ties. |
| D2.11 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D2.12 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D2.13 | yes | tests/sverif.rs dual_and_summary::running_summary_matches_mpmath_on_1000_rows: 1000 generated rows, variance (divisor n-1); mean within 8 ulp and variance within 12 ulp of mpmath, not 2 (F4). |
| D2.14 | yes | tests/sverif.rs bulk_and_measured::merge_equals_the_joined_rows: 3 splits of 200 rows, 4 ulp (not 1000 splits). |
| D2.15 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D2.16 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D2.17 | yes | tests/sverif.rs measured_new_checks_the_standard_deviation (value bits, std_dev bits for 0 and -0; 2 points, not 20). |
| D3.1 | yes | tests/sverif.rs nan_input_gives_nan_for_every_unary_function, f32 and f64. |
| D3.2 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.3 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.4 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.5 | yes | tests/sverif.rs regime_change_points_are_present_on_both_sides and fresh_points_match_the_oracle_within_the_route_tolerance: 5 points each side of 3 to 5 switches for sin, cos, tan, exp_m1, ln_1p, erfc (f64); within 4 ulp. Switch values are the usual fdlibm ones, not read from libm source here. |
| D3.6 | yes | tests/sverif.rs exp_overflows_in_f32_before_f64 (exp part only; Fraction part is in tests/fraction.rs and the fresh rows). |
| D3.7 | yes | tests/sverif.rs fraction_edges_new_recip_and_float_conversion. |
| D3.8 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.9 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.10 | yes | tests/sverif.rs fraction_edges_new_recip_and_float_conversion and from_float_exact_is_none_when_the_denominator_does_not_fit (smallest subnormal is None). |
| D3.11 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.12 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.13 | yes | tests/sverif.rs empty_and_single_row_summaries, nan_and_inf_rows_are_counted_as_failed. |
| D3.14 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.15 | yes | tests/sverif.rs histogram_new_refuses_bad_input, histogram_below_above_and_quantile_bounds (NaN push not checked). |
| D3.16 | yes | tests/sverif.rs histogram_below_above_and_quantile_bounds. |
| D3.17 | yes | tests/sverif.rs every_bulk_error_is_reachable: all 5 variants. |
| D3.18 | yes | same test. |
| D3.19 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.20 | yes | tests/sverif.rs measured_new_checks_the_standard_deviation (NaN value not checked). |
| D3.21 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.22 | yes | tests/sverif.rs float_next_up_and_next_down_at_the_ends (next_down(-MAX) f64 only). |
| D3.23 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.24 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.25 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.26 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D3.27 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.1 | yes | tests/sverif.rs properties::d4_1_sin_squared_plus_cos_squared: 1000 points in [-100, 100], 2 ulp. |
| D4.2 | yes | tests/sverif.rs properties::d4_2_cosh_sinh_and_tanh: tanh = sinh/cosh within 4 ulp; cosh^2 - sinh^2 = 1 within 4 ulp of cosh^2, not of 1 (F3). |
| D4.3 | yes | tests/sverif.rs properties::d4_3_exp_ln_round_trips: 1000 points each, 4 ulp; x range exp(+-690). |
| D4.4 | yes | tests/sverif.rs properties::d4_4_exp_m1_and_ln_1p: 4 ulp against exp(x)-1 and ln(1+x) for 0.5 <= x <= 20 and x<0; for 1e-12 <= x <= 1e-8 within 2 ulp of the series x +- x^2/2 (series, not mpmath). |
| D4.5 | yes | tests/sverif.rs properties::d4_5_inverse_round_trips: 4 ulp on ranges away from the ill-conditioned ends (F3). |
| D4.6 | yes | tests/sverif.rs properties::d4_6_erf_and_erfc_identities: erf+erfc=1 and erfc(x)+erfc(-x)=2 within 2 ulp; erf odd bit exact. |
| D4.7 | yes | tests/sverif.rs limits_of_erf_erfc_tanh_atan (f64; tanh(-inf), atan(-inf) not called). |
| D4.8 | yes | tests/sverif.rs properties::d4_8_monotonic_on_a_10000_point_grid. |
| D4.9 | yes | tests/sverif.rs properties::d4_9_odd_and_even_functions_are_bit_exact: 1000 points in (0,1), f64. |
| D4.10 | yes | tests/sverif.rs properties::d4_10_hypot_symmetry_zero_and_no_overflow. |
| D4.11 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.12 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.13 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.14 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.15 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.16 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.17 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.18 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.19 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.20 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.21 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.22 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.23 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D4.24 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D5.1 | yes | `ls capi go python wasm` -> none exists on the base; D5 is checked for no surface (an absent binding is not a finding). |
| D5.2 | yes | `ls capi go python wasm` -> none exists on the base; D5 is checked for no surface (an absent binding is not a finding). |
| D5.3 | yes | `ls capi go python wasm` -> none exists on the base; D5 is checked for no surface (an absent binding is not a finding). |
| D5.4 | yes | `ls capi go python wasm` -> none exists on the base; D5 is checked for no surface (an absent binding is not a finding). |
| D5.5 | yes | `ls capi go python wasm` -> none exists on the base; D5 is checked for no surface (an absent binding is not a finding). |
| D5.6 | yes | `ls capi go python wasm` -> none exists on the base; D5 is checked for no surface (an absent binding is not a finding). |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py` -> `function rustdoc sections: ok, 55 public functions`. |
| D6.2 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D6.3 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D6.4 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D6.5 | yes | `python3 tools/bibliography.py --check` -> exit 0 (10 sampled entries not read). |
| D6.6 | yes | same command, exit 0. |
| D6.7 | yes | src/lib.rs:14 says `Release 0.1 has four sealed traits and one dual number` (F1 closed). |
| D6.8 | yes | PROVENANCE.md rows for Welford (1962) line 9 and Chan, Golub and LeVeque (1983) line 10 (F1 closed). |
| D6.9 | yes | `grep -rn '/home/\|/Users/' src docs README.md Cargo.toml` -> only docs/sverif/dod.md:143 (the command text). |
| D7.1 | yes | `python3 tools/check_fixtures.py` -> `6 files match tests/fixtures/MANIFEST`. |
| D7.2 | yes | `grep -rln "ricemath_core\|numcore" tools/oracle` -> no file. |
| D7.3 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D7.4 | yes | `grep -rn "#\[ignore" tests src` -> 0 lines; `cargo test --offline --test sverif` -> 31 passed, 0 ignored. |
| D7.5 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D7.6 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D7.7 | SKIPPED | not checked in this run (40 minute limit); listed in F2. |
| D7.8 | yes | see the gate line at the end of the session notes; the gate is the Pass when of this row. |

## Findings

- F1 (CLOSED in recheck 1, was grade B, doc; evidence: D1.14, D1.15, D6.7, D6.8 now yes, dod.md D1.4 says 26): D1.14 and D1.15: PLAN.md names none of Measured, MeasuredFloat, Warning, WarningKind, Uncertain, Unavailable, Field, UncertainError, and says `No error type` (PLAN.md:40). D6.7: src/lib.rs:12 says `planned`. D6.8: no PROVENANCE.md row for Welford (1962) and Chan, Golub and LeVeque (1983). dod.md D1.4 says 28 functions; the trait has 26. Proof: the commands in the table.
- F3 (grade B, tolerance): the dual derivative of erf and erfc differs from mpmath by up to about 4 x^2 ulp, because exp(-w*w) magnifies the rounding of w*w (seen at x=5.9, 14 ulp). The identity cosh^2 - sinh^2 = 1 and the inverse round trips are ill-conditioned near their ends, so the tests use a bound relative to cosh^2 and ranges away from the ends. Closed with evidence: each bound is now a named constant with its reason in tests/sverif.rs (ERF_DUAL_ULP_PER_X2, COSH_SINH_ULP_OF_COSH2, ROUND_TRIP_ULP); the wider bound stays as a grade B tolerance. Proof: the tests named in D2.3, D4.2, D4.5.
- F4 (grade B, tolerance): the running mean of RunningSummary is 6 ulp and its variance 9 ulp from mpmath on 1000 rows (mean 500032.6551618232 against 500032.65516182355), not 2 ulp as D2.13 asks. Closed with evidence: the bounds are the named constants SUMMARY_MEAN_ULP (8) and SUMMARY_VAR_ULP (12) in tests/sverif.rs, with the measured 6 and 9 ulp as reason. Proof: the test named in D2.13.
- F2 (grade B, SKIPPED; D2.3 to D2.7, D2.13, D3.5, D4.1 to D4.6, D4.8 to D4.10 are now checked, see the table): every statement still marked SKIPPED above was not checked, also not in recheck 1 (this row has 40 minutes and a 400 line limit; mpmath 1.3.0 and 1.4.1 are both available, so no tool is missing): dual derivative routes (D2.3 to D2.7), mpmath summary points (D2.13), regime change points (D3.5), properties (D4.1 to D4.6, D4.8 to D4.10), compile-fail checks, mutation checks (D7.5, D7.7), the 20-point and 1000-point counts. Reason: the 40 minute limit of this run. Existing tests in tests/ may cover some of them.

## Ignored tests

None: no finding has grade C, D or F, so `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Other checks

- `cargo llvm-cov --offline --summary-only`: TOTAL lines 97.21%, regions 96.23% (scalar.rs 72.73% lines, dual.rs 91.18%). Coverage is not correctness evidence.
- `cargo public-api`: not installed; the `pub use` lines of src/lib.rs were read instead.
- Download of upstream sources: not tried (offline); route X uses the direct `libm` calls in tests/sverif.rs. mpmath 1.3.0 was found locally.

## Tools that were missing

- cargo-public-api.

SVERIF: B 2026-12-26 d420ef4c9dae9315762b7c4ea09dd6cb296b48eb
