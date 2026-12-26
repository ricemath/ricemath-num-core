# PLAN.md: the shared number traits (working name `ricemath-core`)

Source of this plan: ricemath plan file 36 ("The shared number type: design, trial and rollout", D44),
with the owner's answers of 2026-12-02. This file is the part a row needs.

## Why

The ricemath crates each have their own sealed `Float` trait. One shared set of traits lets them take
one dual number type, so a user can get exact first derivatives (and, through `uncertain`, correlated
uncertainty) from the direct formulas of many crates, in one build. Owner answers 2026-12-02: the limited
goal is accepted (exact derivatives for direct formulas; numerical derivatives in `uncertain` for other
smooth functions; nothing for integer and exact math), and the crate may be a second dependency beside
`libm` in every ricemath crate.

## Names

- Package `ricemath-core`, library `ricemath_core`: placeholders until the name decision (D34).
- Using crates write the alias `num_core` and keep the copy in `vendor/generated/num-core/`, so a
  rename changes only manifests, lock, snapshot and docs.

## API of 0.1 (sketch; the rows give the exact text)

- `Scalar` (sealed): arithmetic bounds, `type Base: BaseFloat`, `type Work: Scalar<Base = f64, Work =
  Self::Work>`, constants ZERO ONE TWO HALF PI, `from_f64`, `from_base`, `value`, `to_work`, `from_work`,
  `chain`, `chain2`, and abs sqrt cbrt exp exp_m1 ln ln_1p log2 log10 sin cos tan asin acos atan atan2
  sinh cosh tanh asinh acosh atanh hypot powf erf erfc.
- `BaseFloat: Scalar<Base = Self>` (sealed): ordering and float facts (EPSILON, MAX, MIN_POSITIVE,
  MANTISSA_DIGITS, NAN, INFINITY, NEG_INFINITY, TAU, FRAC_PI_2, LN_10, from_u32, is_nan, is_finite,
  is_sign_negative, copysign, floor, ceil, round, min, max).
- `Real: Scalar` (sealed, empty): f32, f64, `Dual<f32, N>`, `Dual<f64, N>`. Never a type more precise
  than f64.
- `Float: BaseFloat + Real` (sealed): f32 and f64 only, forever (to_f64, from_usize, mul_add, ln_gamma,
  frexp, ldexp, next_up, next_down, to_bits_u64, from_bits_u64).
- `Dual<T, const N: usize>`: Copy, private fields, `new`, `constant`, `variable(value, index) ->
  Option<Self>`, `parts`. Undefined derivatives are NaN; a zero part stays zero.
- `Fraction` (added in 0.1.3): Copy, reduced `i128/i128`, `new`, `from_int`, `numer`, `denom`, checked
  arithmetic, `recip`, `checked_powi`, exact `Ord`, `to_float`, `from_float_exact`. Not a `Scalar`.
- `bulk` (added in 0.1.3, no allocation): `RunningSummary` (Welford, pairwise merge), `LimitCount`, `Histogram`
  (`quantile_bounds`), `Groups`, `BulkStatistics`, `BulkError`. Sources: Welford 1962, Chan, Golub and LeVeque 1983.
- Types of `src/measured.rs`: `MeasuredFloat`, `Measured`, `WarningKind`, `Warning`, `Uncertain`, `Unavailable`, `Field`, `UncertainError`. Error types: `BulkError` (bulk) and `UncertainError` (measured).
- No other error type, no features, no allocation, always `no_std`, MSRV 1.85.
- f128 is not in 0.1. The split into `Scalar`/`BaseFloat` and `Real`/`Float` keeps it possible later
  without a breaking change (plan file 36, section 2.6).

## Rows (the trial; filed in this project, a chain)

| Row | Content |
|---|---|
| NUMCORE-1-DERIVATIVE-ORACLE | mpmath test data for values and derivatives of every function |
| NUMCORE-2-TRAITS-FOR-F32-AND-F64 | the four sealed traits for f32 and f64 |
| NUMCORE-3-DUAL-ARITHMETIC | the dual number, arithmetic, chain rules, work type |
| NUMCORE-4-DUAL-FUNCTIONS | all Scalar functions for dual numbers |
| NUMCORE-5-PACKAGE-AND-COMPATIBILITY | package contents, both libm feature sets, no_std, f128 rules |

After NUMCORE-5 merges, the factory import step copies one approved commit of this repository into
the three trial crates (fluidtwophase, roots, uncertain). The trial report goes to the owner before any
rollout row is filed.

## Later (not in 0.1)

Second derivatives, complex numbers, matrices, units, f128, outside number types.

The `libm` functions `fmod`, `trunc`, `sincos` and `tgamma` have no `Scalar` name in 0.1. They are Later: no trait method wraps them. `Float` does use `fma`, `lgamma`, `frexp`, `ldexp` and `nextafter`, as `mul_add`, `ln_gamma`, `frexp`, `ldexp`, `next_up` and `next_down`.
