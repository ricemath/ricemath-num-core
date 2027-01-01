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
