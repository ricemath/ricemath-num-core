# Benchmark development

The unpublished `bench` workspace package depends only on `ricemath_core`,
with no capabilities or foreign dependencies. Its 40 public benchmarks use
`mut b: std.perf.Bencher` and return a wrapping checksum of result bits.
The Blood gate compiles this package with `blood check`; it runs no benchmarks
and makes no timing comparisons.

Inputs come from `examples/blood_table.rs`: measured value 1.5 and deviation
0.25 in both precisions; fractions 6/3, 1/2 and 1/3, integer 7, exponent 2,
and exact float 0.5; summary rows and histogram values are fixed in source.
Input or result black boxes keep work observable through the returned checksum.
No reference output or fixture value is copied into benchmarks.

The example and user page give priority to the measured API. The remaining
slots cover fraction arithmetic and conversions, running summaries, limit
construction and histogram queries. The only implemented result function
omitted at the 40-function limit is `Fraction.is_integer`: a simple predicate,
ranked below arithmetic, conversions and the other predicates. The page and
example have no measured usage frequency that distinguishes these remaining
functions; this is a documented tie-break, not a timing claim.

Functions already listed as unavailable on the user page remain unavailable;
this package adds no library implementation. Procedures that return no result
(push, merge, reset and validation) are outside this benchmark inventory.

Run developer commands offline with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`,
`ulimit -v 8388608` and `nice -n 10`. Compile from `blood/bench/` with
`blood check`. Timing runs are a separate developer activity; the gate records
no timing baseline and invokes neither `blood bench` nor `blood profile`.

## Measured implementation changes

The fraction hot path now uses native unsigned division and remainder only when
the entire dividend and divisor fit in one word. The nonzero-divisor assertion
precedes the guard; every other input retains the full restoring division.
No floating operation or overflow mode changes. The native word-arithmetic grid,
multiword boundaries and Rust replay cover both routes. The new bounded-step
wrapper fails on the original helper and passes on the single-word route.

Fraction helpers use `?` to propagate absent checked products and conversions.
This preserves evaluation order and the public `Option` signatures, while
removing nested manual propagation. This is an idiom change, with no separate
speed claim or clarity-related slowdown established above measurement noise.
Existing typed errors already use `fails`; no public signature changes.

Replay case batches transfer their owned elements with `move` instead of cloning
them. Rows retain owned splitting because nested splitting of views is refused.
Field splitting uses views, and case keys borrow the row prefix
rather than cloning fields and joining them. The ASCII tab before the result
marks a UTF-8 boundary; duplicate, missing, reordered and corrupted rows retain
their existing checks. Profiling uses the same freshly generated Rust table.

Raw benchmark and profile artifacts stay in disposable work copies. Timings are
per-iteration ranges across repeated runs when variation exceeds ten percent;
no nanosecond accessor change is claimed as an optimization. The benchmark
comparison checksum limitation is reproduced in
[COMPILER-BUGS.md](COMPILER-BUGS.md#adaptive-benchmark-checksums-reject-unchanged-results).
Line sampling also depends on host perf permissions; a refused sampler provides
no line-level timing evidence. Allocation-site profiling remains usable.

No module was omitted because of the size limit. Measured, bulk and dual library
modules retain their implementations: no measured opportunity justified a speed
change there, and all previously documented unavailable functions stay unchanged.

Line samples were not available on the measurement computers (the kernel
setting `perf_event_paranoid` is 4 and is not changed), so `blood profile
--lines` was not run. The evidence is repeated `blood bench` runs,
`blood profile --alloc` and reading of the code.

## Final comparison

Reproduce from `blood/bench/` on one computer, offline:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
nice -n 10 blood bench --samples 5 --min-ms 20 --save before   # unchanged workload, pre-change core
nice -n 10 blood bench --samples 5 --min-ms 20 --save after    # final head
```

The "before" copy is the final `blood/bench/bench.blood` (same 40-benchmark workload)
built against `blood/core/` from the revision that first added the benchmark package,
before any implementation change. Compiler: `blood 0.0.25 (store vintage #e480e909)`.
Operating system: Ubuntu 26.04.1 LTS. Architecture: x86_64.
Before: 2 runs; after: 3 runs. Values are median ns per iteration; where runs of
the same code differ by more than 10 %, the range of run medians is written
(low-high). `blood bench --compare before` stops with `CHECKSUM_MISMATCH` because
the checksum counts calibrated iterations (see COMPILER-BUGS.md), so ranges were compared by hand.

| Benchmark | Before ns/iter | After ns/iter |
|---|---|---|
| Fraction_checked_add | 16139-24634 | 265.2-357.9 |
| Fraction_checked_div | 7984-14862 | 106.8-417.6 |
| Fraction_checked_mul | 25978-36103 | 116.1-335.6 |
| Fraction_checked_neg | 2.57-5.27 | 2.55-3.51 |
| Fraction_checked_powi | 71.9-175.7 | 51.5-195.1 |
| Fraction_checked_sub | 9736.8-17763 | 180-337.7 |
| Fraction_denom | 2.44 | 2.41-3.31 |
| Fraction_from_float_exact | 57.99-83.35 | 65.52-94.97 |
| Fraction_from_float_exact_f32 | 29.3-38.98 | 29.24-56.32 |
| Fraction_from_int | 2.42-3.97 | 2.4-3.12 |
| Fraction_is_positive | 2.47 | 2.98-3.51 |
| Fraction_is_zero | 4.07-5.22 | 2.4-3.22 |
| Fraction_new | 3499.9-7724.4 | 45.31-78.4 |
| Fraction_numer | 2.43-3.7 | 2.5-5.14 |
| Fraction_recip | 3.15-3.54 | 2.4-21.89 |
| Fraction_to_float | 1315.2-2537.1 | 102.4-210.3 |
| Fraction_to_float_f32 | 2454.6-2829.9 | 141.1-216.6 |
| Histogram_above | 2.46-3.93 | 2.35-5.83 |
| Histogram_below | 2.5-3.21 | 2.82-4.02 |
| Histogram_bins | 2.4-5.74 | 3.29-4.92 |
| Histogram_counts | 2.32-2.93 | 2.94-3.99 |
| Histogram_new | 3.78-6.77 | 2.89-4.67 |
| Histogram_quantile_bounds | 16.85-32.48 | 25.02-30.82 |
| LimitCount_new | 3.14-4.06 | 2.37-5.72 |
| Measured_exact | 2.5-3.31 | 2.39-4.07 |
| Measured_f32_exact_f32 | 2.74-3.06 | 2.41-4.6 |
| Measured_f32_new_f32 | 3.1-3.84 | 2.75-4.24 |
| Measured_f32_std_dev_f32 | 3.17-5.66 | 3.15 |
| Measured_f32_value_f32 | 3.25 | 2.5-3.15 |
| Measured_new | 2.7-4.82 | 2.58-5.32 |
| Measured_std_dev | 3.48-5.27 | 2.94-3.59 |
| Measured_value | 3.76-5.55 | 2.79-4.58 |
| RunningSummary_count | 3.26 | 3.22-4.7 |
| RunningSummary_failed | 3.43 | 2.54-3.64 |
| RunningSummary_max | 3.14 | 2.17-5.6 |
| RunningSummary_mean | 3.05-4.23 | 2.76-3.75 |
| RunningSummary_min | 3.1-3.77 | 2.48-3.19 |
| RunningSummary_new | 3.2-3.88 | 2.65-4.06 |
| RunningSummary_std_dev | 3.24 | 2.52-5.66 |
| RunningSummary_variance | 2.48-3.48 | 2.41-5.81 |

### Changes with gain

- Single-word native division in the fraction path: `Fraction_new` about 3500-7700 to
  45-78, `checked_add` 16000-25000 to 265-358, `checked_sub` 9700-18000 to 180-338,
  `checked_mul` 26000-36000 to 116-336, `checked_div` 8000-15000 to 107-418,
  `to_float` 1300-2500 to 102-210 and `to_float_f32` 2450-2830 to 141-217.
  These ranges do not overlap (checked_div after-range is wide but below before).

### Changes with no measured gain

- `?` propagation in fraction helpers: no function is faster beyond noise.
- Owned-element transfer and borrowed views in replay: replay is not a benchmark; no timing claim.
- Accessors, `Measured`, `RunningSummary`, `Histogram`, `LimitCount`, `from_int`,
  `from_float_exact`, `checked_neg`, `checked_powi`, `recip`: runs differ by noise
  (about 2-6 ns, near the tool's resolution); no change was made for them.

### Slower after a change for clearer code

None established: no function is slower beyond run-to-run range.
Functions omitted from the benchmark list at the 40-function limit: `Fraction.is_integer`
(see above). Modules left unchanged at the size limit: none.
