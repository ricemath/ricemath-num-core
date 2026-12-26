SVERIF definitions of done, written from the inputs only, 2026-12-26, base 8975c982b240d57672d07de564802400b63a427d

## Input limits

- Read: `PLAN.md`, `PROVENANCE.md`, `AGENTS.md`, and the public signatures of `src/*.rs` (a line filter of `pub` items, and the enum variants of the error types). No function body, no test, no oracle script was read.
- `spec/` does not exist on the base. The scope is `PLAN.md` and the docs of the public items. Where a row says "spec", it means the `PLAN.md` text.
- No bindings exist on the base: there is no `capi/`, `go/`, `python/` or wasm folder. The D5 statements check each binding surface that is present when SVERIF-2 runs, and name none that is absent (an absent binding is not a finding).
- Upstream: mpmath (BSD-3-Clause, oracle only, source not read) and `libm` 0.2.16 (called only). A `libm` source copy was not read. SKIPPED: download of upstream sources (offline run). The upstream function lists below are therefore taken from the names in `PLAN.md` and `libm` function names used by the `Scalar` list.
- `PLAN.md` names no error type for the core traits ("No error type"), but `src/measured.rs` has `UncertainError` and `src/bulk.rs` has `BulkError`; both are in `PLAN.md` or its added-in-0.1.3 lines (`BulkError`) or are not named in it (`UncertainError`, `Measured`, `Warning`, `Uncertain`, `Unavailable`, `Field`). That is a doc finding D1.14.
- Fixtures: `tests/fixtures/bulk_summary.tsv`, `fraction_to_float.tsv`, `functions.tsv` (made by `tools/oracle/gen_bulk.py`, `gen_fraction.py`, `gen_functions.py`).
- Check routes: O = fresh oracle point from the crate's oracle at 50 digits; X = upstream `libm` value; R = read of the source or docs; C = a command and its output; P = a property run on a grid.

## D1 Scope complete

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D1.1 | `Scalar` is a sealed trait with `type Base: BaseFloat` and `type Work: Scalar<Base = f64, Work = Self::Work>`. | PLAN.md "API of 0.1" | R: `src/scalar.rs` trait head; C: a downstream test crate cannot implement it (compile fail). |
| D1.2 | `Scalar` has the constants ZERO, ONE, TWO, HALF, PI. | PLAN.md "API of 0.1" | R and C: `<f32 as Scalar>::PI`, `<f64 as Scalar>::HALF` compile. |
| D1.3 | `Scalar` has `from_f64`, `from_base`, `value`, `to_work`, `from_work`, `chain`, `chain2`. | PLAN.md "API of 0.1" | R: list of trait items; C: one call each for f32, f64, `Dual<f64,1>`. |
| D1.4 | `Scalar` has these 26 functions: abs sqrt cbrt exp exp_m1 ln ln_1p log2 log10 sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh hypot powf erf erfc. | PLAN.md "API of 0.1" | R: trait items equal the list; C: call each for f32, f64 and Dual over both. |
| D1.5 | `BaseFloat: Scalar<Base = Self>` is sealed and has EPSILON, MAX, MIN_POSITIVE, MANTISSA_DIGITS, NAN, INFINITY, NEG_INFINITY, TAU, FRAC_PI_2, LN_10 and `from_u32`, `is_nan`, `is_finite`, `is_sign_negative`, `copysign`, `floor`, `ceil`, `round`, `min`, `max`. | PLAN.md "API of 0.1" | R and C: each item used for f32 and f64. |
| D1.6 | `Real: Scalar` is sealed and empty, and is implemented for f32, f64, `Dual<f32,N>` and `Dual<f64,N>` and for no other type. | PLAN.md "API of 0.1" | R: impl list; C: compile-fail for `Real` on a user type. |
| D1.7 | `Float: BaseFloat + Real` is sealed, for f32 and f64 only, and has `to_f64`, `from_usize`, `mul_add`, `ln_gamma`, `frexp`, `ldexp`, `next_up`, `next_down`, `to_bits_u64`, `from_bits_u64`. | PLAN.md "API of 0.1" | R: trait items; C: call each for f32 and f64. |
| D1.8 | `Dual<T, const N: usize>` is `Copy`, has private fields, and has `new`, `constant`, `variable(value, index) -> Option<Self>`, `parts`, and `value`. | PLAN.md "API of 0.1" | R: `pub` items and field privacy; C: struct literal outside the crate fails. |
| D1.9 | `Dual` has `+ - * /` and unary `-`, and `chain` and `chain2` as inherent methods. | PLAN.md "API of 0.1" (arithmetic, chain rules) | R and C: one call each. |
| D1.10 | `Fraction` is `Copy`, a reduced `i128/i128`, with `new`, `from_int`, `numer`, `denom`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_neg`, `recip`, `checked_powi`, `to_float`, `from_float_exact`, and exact `Ord`. It is not a `Scalar`. | PLAN.md "Fraction" | R: `pub` items; C: `Fraction` is not `Scalar` (compile fail). |
| D1.11 | `bulk` has `RunningSummary`, `LimitCount`, `Histogram` with `quantile_bounds`, `Groups`, `BulkStatistics` and `BulkError`. | PLAN.md "bulk" | R: `pub` items of `src/bulk.rs`. |
| D1.12 | `RunningSummary` has `new`, `push`, `push_f32`, `push_failed`, `merge`, `reset`, `count`, `failed`, `mean`, `variance`, `std_dev`, `min`, `max`. | PLAN.md "bulk" (Welford, pairwise merge) | R and C: each called once. |
| D1.13 | `PLAN.md` upstream list: every `libm` function used by a `Scalar` function is in scope. The `libm` functions with no `Scalar` name (for example `fmod`, `trunc`, `rint`, `sincos`, `j0`, `y0`, `tgamma`, `expm1` aliases) must be in neither the scope nor "Later (not in 0.1)". SVERIF-2 lists them as findings: `PLAN.md` "Later" names only second derivatives, complex numbers, matrices, units, f128 and outside number types. | PLAN.md "Later (not in 0.1)"; libm names not read from source | R: list of `libm` public functions against `Scalar`, `BaseFloat`, `Float`. |
| D1.14 | Each public type of `src/measured.rs` (`Measured`, `MeasuredFloat`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable`, `Field`, `UncertainError`) is named in `PLAN.md`. Today none of them is. This is a doc finding unless `PLAN.md` is updated. | PLAN.md "API of 0.1" (no mention) | R: grep of `PLAN.md` for each name. |
| D1.15 | `PLAN.md` says "No error type", but `BulkError` and `UncertainError` exist. A reader can tell which statement holds. | PLAN.md "API of 0.1" | R. |
| D1.16 | `lib.rs` re-exports `Dual`, `Fraction`, `Float`, `BaseFloat`, `Real`, `Scalar`, and has `pub mod bulk`, `float`, `measured`, `scalar`. | src/lib.rs `pub use` lines | C: `cargo doc` item list. |
| D1.17 | No `todo!`, `unimplemented!`, `unsafe` or stub error remains in `src/`. | AGENTS.md section 4 | C: `grep -rn 'todo!\|unimplemented!\|unsafe' src/` -> only the `forbid(unsafe_code)` line. |
| D1.18 | The crate is `no_std`, has no features, and its only dependency is `libm` with requirement "0.2.16". | PLAN.md; AGENTS.md section 1 | C: `cargo tree` and `Cargo.toml` read; `cargo build --no-default-features`. |
| D1.19 | MSRV is 1.85. | PLAN.md "API of 0.1" | R: `rust-version` in `Cargo.toml`. |

## D2 Formula correct

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D2.1 | For each of the 28 `Scalar` functions of f64, the result at 20 new points not in `tests/fixtures/functions.tsv` is the bits of the direct `libm` call. | AGENTS.md section 2.3 (bit rule) | X: compare with `libm` at the points. |
| D2.2 | For each f32 function, the result is the bits of the direct `libm` f32 call, or the f64 call rounded once where the docs say so. | AGENTS.md 2.3; docs of each function | X and R. |
| D2.3 | For each `Scalar` function of `Dual<f64,N>`, the value part equals the f64 function value, and each derivative part agrees with the mpmath derivative at 50 digits within 4 ulp at 20 new points. A route that checks a derivative uses no dual number. | AGENTS.md section 3.1 | O: fresh `mpmath.diff` points. |
| D2.4 | Derivative rules: d sqrt = 1/(2 sqrt x); d cbrt = 1/(3 cbrt(x)^2); d exp = exp; d ln = 1/x; d sin = cos; d cos = -sin; d tan = 1 + tan^2; d atan = 1/(1+x^2); d tanh = 1 - tanh^2; d erf = 2/sqrt(pi) exp(-x^2); d erfc = -d erf. | Standard calculus (PROVENANCE.md) | O at 10 points each. |
| D2.5 | `atan2(y, x)` has derivatives x/(x^2+y^2) in y and -y/(x^2+y^2) in x; `hypot` has x/h and y/h; `powf(x, y)` has y x^(y-1) in x and x^y ln x in y. | Standard calculus | O at 10 points each. |
| D2.6 | `chain(value, derivative)` returns each part as `derivative * part`; `chain2` returns `left * a + right * b` for each part. | PLAN.md (chain, chain2) | C: unit points; P: random points against the formula. |
| D2.7 | Dual product rule: `(a*b)' = a' b + a b'`; quotient rule: `(a/b)' = (a' b - a b') / b^2`. | Standard calculus | O at 20 points. |
| D2.8 | Class-one functions (`erf`, `erfc`, `ln_gamma`) for f32 are the direct `libm` f32 call (`erff`, `erfcf`, `lgammaf`); they do not round an f64 result (bit rule; they may differ by 1 ulp from it). | lib docs; D45 in the task | R: docs of each function; X: f32 result equals the direct `libm` f32 call. |
| D2.9 | `Fraction::to_float::<f64>` is the nearest double to n/d, ties to even, at 50 new points. | PLAN.md "Fraction"; `to_float` docs | O: mpmath `mpf(n)/mpf(d)` rounded to 53 bits. |
| D2.10 | `Fraction::to_float::<f32>` is the nearest single to n/d, ties to even, with no double rounding, at 50 new points including exact ties. | same | O at 24 bits. |
| D2.11 | `Fraction::from_float_exact(x).to_float() == x` for every finite float. | same | P: 10000 random bit patterns each for f32, f64. |
| D2.12 | `Fraction` add, sub, mul, div agree with Python `fractions.Fraction` at 100 new points, or return `None` on i128 overflow. | PLAN.md "Fraction" | O: Python `fractions` as the route. |
| D2.13 | `RunningSummary` mean and variance agree with mpmath at 50 digits within 2 ulp of f64 for 1000 new rows; variance is the sample variance with divisor n-1 (or the docs say another). | PLAN.md "Welford 1962" | O on a fresh data set. |
| D2.14 | `merge` of two summaries equals one summary of the joined rows within 4 ulp (Chan, Golub and LeVeque 1983). | PLAN.md "bulk" | P: 1000 random splits. |
| D2.15 | `Histogram::quantile_bounds(q)` returns the edges of the bins that hold the q-quantile of the pushed values, checked against a sorted copy. | PLAN.md "bulk" | P: 1000 random sets. |
| D2.16 | `LimitCount` counts values on each side of its limit; a value equal to the limit goes where the docs say. | `LimitCount` docs | R and C. |
| D2.17 | `Measured::new(value, std_dev)` stores the pair it is given, and `value()` and `std_dev()` return it unchanged. | `Measured` docs | C: 20 points, bits compared. |

## D3 Edges

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D3.1 | Each `Scalar` function of f32 and f64 returns NaN for a NaN input (except `powf(x, 0)` and `hypot(inf, NaN)`, which follow `libm`). | `libm` rules | C: 28 functions x 2 types. |
| D3.2 | For input 0, -0, subnormal, `MIN_POSITIVE`, `MAX`, +inf and -inf, each function returns the bits of the direct `libm` call. | AGENTS.md 2.3 | X: 28 functions x 8 inputs x 2 types. |
| D3.3 | Domain limits: `sqrt(-1)`, `ln(-1)`, `ln(0)`, `asin(2)`, `acos(2)`, `acosh(0.5)`, `atanh(1)`, `atanh(2)` return NaN or inf as `libm` does. | libm | C. |
| D3.4 | Each range_note end of a function doc (the stated valid range) is tested at its two ends and one step outside. | docs of each function | R and C. |
| D3.5 | Regime changes of `libm` (small-argument branch of `sin`, `cos`, `tan`, `exp_m1`, `ln_1p`; large-argument branch of `erfc`) agree with mpmath at 5 points on each side of the switch. | libm; standard | O. |
| D3.6 | f32 overflow: `exp(89.0f32)` is inf while `exp(89.0f64)` is finite; `Fraction::to_float::<f32>` of a value above f32::MAX returns the value the docs state (None or inf), and below the smallest subnormal returns the docs value. | `to_float` docs | C: 20 points. |
| D3.7 | `Fraction::new(n, 0)` is `None`; `Fraction::new(i128::MIN, -1)` is `None` or a documented value; `Fraction::new(0, -5)` is zero with denominator 1. | `new` docs | C. |
| D3.8 | `Fraction::recip` of zero is `None`; `checked_powi(0, 0)` and `checked_powi(0, -1)` follow the docs; `checked_powi(x, i32::MIN)` does not panic. | docs | C. |
| D3.9 | `Fraction` operations at the i128 limits return `None` and never panic or wrap, for add, sub, mul, div, neg, recip and powi. | "checked" in names | P: 10000 random pairs near `i128::MAX` in a debug build. |
| D3.10 | `Fraction::from_float_exact` of NaN, +inf and -inf is `None`; of -0 is zero; of the smallest f64 subnormal is `None` or exact as the docs state. | docs | C. |
| D3.11 | `Dual::variable(v, index)` is `None` when `index >= N`; `Dual::<_, 0>` works for `constant`. | `variable` docs | C. |
| D3.12 | Undefined derivatives are NaN and a zero part stays zero: `sqrt` at 0 gives a NaN derivative; `abs` at 0 gives the documented derivative; a dual with a zero part times inf keeps the documented result. | PLAN.md "Dual" | C. |
| D3.13 | `RunningSummary` with no row: `mean`, `variance`, `std_dev`, `min`, `max` are `None`; with one row, `variance` is `None`; NaN and inf rows are handled as the docs state (counted as failed, or kept). | docs | C. |
| D3.14 | `RunningSummary::count` and `failed` do not overflow at `u64::MAX` without a documented rule (saturate or wrap). | docs | C. |
| D3.15 | `Histogram::new` returns `BadHistogram` for NaN or inf edges, `low >= high`, and an empty counts slice; a value below `low` goes to `below`, a value at or above `high` goes to `above` as the docs state; NaN goes where the docs state. | docs | C. |
| D3.16 | `Histogram::quantile_bounds` returns `None` for q < 0, q > 1, NaN q, and an empty histogram. | docs | C. |
| D3.17 | Each `BulkError` variant (`LimitMismatch`, `EdgesMismatch`, `BadHistogram`, `GroupOutOfRange`, `RowOutOfRange`, and any other in the enum) is reachable from a public call. | `src/bulk.rs` enum | C: one call each, listed in the report. |
| D3.18 | `BulkStatistics::check` returns `GroupOutOfRange` for a group number at or above the number of summaries; `record` returns `RowOutOfRange` for a row with no group number. | docs | C. |
| D3.19 | Each `UncertainError` variant (`BadStdDev`, `BadCorrelation`, `Unavailable`) is reachable from a public call, or the docs say which is for the using crates only. | `src/measured.rs` enum | C; else a finding. |
| D3.20 | `Measured::new` returns `BadStdDev` for a negative, infinite or NaN `std_dev`, and accepts -0 and 0; a NaN `value` is accepted or refused as the docs state. | `UncertainError` docs | C. |
| D3.21 | `Measured::from_fraction` is `None` when the float conversion is not exact enough, as the docs state. | docs | C. |
| D3.22 | `Float::next_up(MAX)` is inf; `next_down(-MAX)` is -inf; `next_up(NaN)` is NaN; `next_up(-0)` is the smallest positive subnormal. | `libm` | C: f32 and f64. |
| D3.23 | `Float::frexp` and `ldexp` round trip: `ldexp(m, e) == x` for every finite x, including subnormals; `frexp` of 0, inf and NaN follow `libm`. | libm | P: 10000 patterns. |
| D3.24 | `Float::from_usize` is exact up to 2^24 for f32 and 2^53 for f64, and rounds to nearest above, with no panic at `usize::MAX`. | docs | C. |
| D3.25 | `BaseFloat::min` and `max` with one NaN input return the non-NaN input or NaN as the docs state; `min(-0, 0)` follows the docs. | docs | C. |
| D3.26 | `BaseFloat::round` rounds half away from zero; `copysign` keeps the sign of a NaN second argument as `libm` does. | libm | C. |
| D3.27 | `from_bits_u64(to_bits_u64(x))` returns the same bits for f32 and f64 including NaN payloads; for f32, bits above 32 are zero. | docs | P. |

## D4 Properties

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D4.1 | `sin`, `cos`: `sin^2 + cos^2 = 1` within 2 ulp on 1000 points in [-100, 100]. | Identity | P. |
| D4.2 | `cosh^2 - sinh^2 = 1` within 4 ulp on [-10, 10]; `tanh = sinh / cosh` within 4 ulp. | Identity | P. |
| D4.3 | `exp(ln x) = x` within 4 ulp for x in [1e-300, 1e300]; `ln(exp x) = x` within 4 ulp on [-700, 700]. | Round trip | P. |
| D4.4 | `exp_m1(x)` and `ln_1p(x)` agree with `exp(x) - 1` and `ln(1 + x)` to 4 ulp for |x| > 0.5, and are better for |x| < 1e-8 (relative error below 2 ulp against mpmath). | Field | O. |
| D4.5 | `asin(sin x) = x` on [-pi/2, pi/2]; `acos(cos x) = x` on [0, pi]; `atan(tan x) = x` on (-pi/2, pi/2); `asinh(sinh x) = x`; `acosh(cosh x) = x` for x >= 0; `atanh(tanh x) = x` within 4 ulp. | Round trip | P. |
| D4.6 | `erf + erfc = 1` within 2 ulp on [-5, 5]; `erf` is odd; `erfc(x) + erfc(-x) = 2`. | Identity | P. |
| D4.7 | Limits: `erf(inf) = 1`, `erf(-inf) = -1`, `erfc(inf) = 0`, `erfc(-inf) = 2`, `tanh(+-inf) = +-1`, `atan(+-inf) = +-pi/2`. | Field | C. |
| D4.8 | Monotonic: `exp`, `ln`, `sqrt`, `cbrt`, `atan`, `tanh`, `erf`, `sinh`, `asinh` do not decrease on a grid of 10000 increasing points; `erfc` does not increase. | Field | P. |
| D4.9 | Symmetry: `sin`, `tan`, `asin`, `atan`, `sinh`, `tanh`, `asinh`, `atanh`, `erf`, `cbrt` are odd (bit exact); `cos`, `cosh`, `abs` are even. | Field | P: bit compare on 1000 points. |
| D4.10 | `hypot(x, y)` is symmetric, `hypot(x, 0) = abs(x)`, and does not overflow at `hypot(MAX/2, MAX/2)`. | libm | P and C. |
| D4.11 | `atan2(y, x)` is in [-pi, pi], `atan2(0, -1) = pi`, `atan2(-0, -1) = -pi`, and `atan2(y, x)` has the quadrant signs. | libm | C and P. |
| D4.12 | `powf(x, 1) = x`, `powf(x, 0) = 1`, `powf(x, 2)` within 1 ulp of `x * x`, `powf(x, 0.5)` within 1 ulp of `sqrt(x)`. | libm | P. |
| D4.13 | `log2(2^k) = k` and `log10(10^k) = k` exactly for the k that are exact; `log10 = ln / LN_10` within 2 ulp. | Identity | P. |
| D4.14 | Dual consistency: for each function f of one variable, the derivative part of `f(Dual::variable(x, 0))` agrees with a central difference of the f64 values with step 1e-5 x to 1e-6 relative error on 20 smooth points. | Field | P. |
| D4.15 | Dual with N = 3: the three derivative parts of a function of three variables agree with three separate runs with N = 1. | Dual rules | P. |
| D4.16 | Dual identities: `(x * x)' = 2 x`; `(x / x)' = 0` within 2 ulp; `(exp(ln x))' = 1`; `sin^2 + cos^2` has derivative 0 within 4 ulp. | Calculus | P. |
| D4.17 | `Fraction` field laws: `a + b = b + a`, `(a + b) - b = a`, `a * recip(a) = 1` for `a != 0`, `a * (b + c) = a * b + a * c`, all exact when no overflow. | Field laws | P: 10000 triples. |
| D4.18 | `Fraction` `Ord` is total and agrees with the sign of `a - b` on 10000 pairs, including pairs whose cross product overflows i128. | `Ord` docs | P. |
| D4.19 | `Fraction` is always reduced with positive denominator: `gcd(numer, denom) = 1` after every operation. | PLAN.md "reduced" | P. |
| D4.20 | Conservation: `RunningSummary` mean is within the min and max; variance is not negative; `count + failed` equals the number of calls of `push` and `push_failed`. | Welford | P. |
| D4.21 | Closure of counts: for a `Histogram`, `below + above + sum(counts)` equals the number of pushed values that are not NaN; a `LimitCount` has `below + above (+ equal) = pushed`. | bulk docs | P. |
| D4.22 | Merge laws: `merge` is commutative and associative in count, min, max (exact) and in mean and variance (4 ulp); merging an empty summary changes nothing. | Chan et al. 1983 | P. |
| D4.23 | `quantile_bounds(q)` is monotonic: for q1 < q2 both bounds do not decrease; the bounds hold the value from sorted data. | bulk docs | P. |
| D4.24 | Welford stability: for 1e6 rows near 1e9 with variance 1, the variance is within 1e-6 relative (a naive sum of squares fails). | Welford 1962 | O: a fresh mpmath result. |

## D5 Bindings agree

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D5.1 | On the base there is no C library, wasm, Go, Python ctypes or pyo3 surface; SVERIF-2 lists with `ls` each of `capi/`, `go/`, `python/`, and a wasm crate, and checks D5.2 to D5.6 only for those that exist. | task text (owner plans 13 and 41) | C: `ls`. |
| D5.2 | Each present binding exposes every public function that the Rust crate has (and which the binding row names), or the gap is a finding. | Rust `pub` list | R: name list per binding against D1. |
| D5.3 | Each present binding maps each `BulkError` variant and each `UncertainError` variant to a distinct code or exception. | D3.17, D3.19 | C: one call per variant per binding. |
| D5.4 | Each present binding replays `tests/fixtures/functions.tsv`, `fraction_to_float.tsv` and `bulk_summary.tsv` within the route tolerance that the Rust test uses. | Fixtures | C: binding test output. |
| D5.5 | For 20 new points, each present binding gives the same bits as the Rust crate (f64) for the 28 functions. | AGENTS.md 2.3 | P. |
| D5.6 | A binding keeps NaN, inf, -0 and subnormals through its calls unchanged. | D3 | C. |

## D6 Docs

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D6.1 | Each public function has the rustdoc sections Usage, Examples and See also, and Errors for a `Result`. | AGENTS.md 6.4 | C: `python3 tools/lint/check_fn_docs.py`. |
| D6.2 | Each public function and type states its units (or "unitless"), valid range, citation and the f32 rule. | task D6 | R: sample of all items, count of items without each. |
| D6.3 | Each public function has one example that compiles and passes. | task D6 | C: `cargo test --doc` output. |
| D6.4 | The docs of each function say whether it computes in f64 and rounds once, or uses the caller's number type (owner decision D45). | task D6 | R. |
| D6.5 | Each citation has a source, a locator and a `read` value of `direct`, `via` or `none`, and no locator is invented. | AGENTS.md section 5 | C: `python3 tools/bibliography.py --check`; R: 10 sampled entries. |
| D6.6 | Each public function has an entry in `docs/bibliography/functions.toml` and a method section in `docs/methods/`, or a line in `docs/missing-citations.txt`. | AGENTS.md section 5 | C. |
| D6.7 | `PLAN.md` and the lib docs agree: the lib docs say "planned" for the four traits and "Dual arithmetic ... are available". SVERIF-2 reports a stale sentence as a doc finding. | `src/lib.rs` head; PLAN.md | R. |
| D6.8 | `PROVENANCE.md` lists every source that the oracle and docs use; the Welford (1962) and Chan, Golub and LeVeque (1983) sources named in `PLAN.md` have a row there or in the bibliography with a `read` value. | PROVENANCE.md; PLAN.md "bulk" | R. |
| D6.9 | No file under `src/` or `docs/` names a build machine, a development branch or an absolute path. | AGENTS.md 1.5, 2.1 | C: `grep -rn '/home/\|/Users/' src docs README.md Cargo.toml`. |

## D7 Tests mean what they say

| Id | Statement | Input | How SVERIF-2 checks it |
|---|---|---|---|
| D7.1 | Each fixture row comes from a generator in `tools/oracle/` (mpmath at 50 digits), and `tests/fixtures/MANIFEST` matches the files. | AGENTS.md section 3 | C: `python3 tools/check_fixtures.py`. |
| D7.2 | No fixture value comes from a call of the crate. | AGENTS.md 3.1 | R: grep the generators for `ricemath_core`, `libm` use. |
| D7.3 | No test tolerance is wider than the tolerance that the docs or the row state; each tolerance is a named constant with a reason. | task D7 | R: list of tolerances in `tests/`. |
| D7.4 | No test has `#[ignore]` without a reason string. | task D7 | C: `grep -rn '#\[ignore' tests src`. |
| D7.5 | Each test has an assertion that fails if the code returns a constant (mutation check by hand on 5 sampled functions). | task D7 | R and a hand change in a scratch copy. |
| D7.6 | The fixture grid for each function includes at least one point on each side of each branch switch in D3.5. | task D7 | R: fixture ranges per function. |
| D7.7 | The mutation records in `docs/mutants/` list no missed mutant without a reason. | docs/mutants | R. |
| D7.8 | `tools/gate.sh` ends with `GATE GREEN` and exits 0 on the base. | task text | C. |
