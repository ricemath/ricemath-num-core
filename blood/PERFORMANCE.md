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
