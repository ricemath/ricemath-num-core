# Compiler faults and language limits

This file records compiler faults found by this port for Blood developers.
It also records language limits that prevent an interface from being ported faithfully.

Section parts: Reproducer, package.blood, Commands, Compiler, Platform, Expected,
Actual, Workaround, Notes (including attempted sizes).
No compiler correctness fault has been established; the refusals below describe language limits.
The failing sources below are documentation only and are not workspace members.

## Common reproduction environment

Compiler: `blood 0.0.25 (store vintage #e480e909)`.
Platform: Ubuntu 26.04.1 LTS (Resolute Raccoon), x86_64.
These values apply to each section below. Version command:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version)
```

For each reproduction, use a fresh `target/blood/work` containing only the shown
`package.blood` and `limit.blood`, without a workspace or compiler stores.
Set `XDG_CACHE_HOME` to an absolute writable directory under `target/blood/cache`
before the commands to avoid environment-dependent cache permission notices.
No external package, linkage or download is involved. All diagnostics are reproduced below.

## Fraction conversion requires an unsupported integer width

Reproducer (`limit.blood`):

```blood
namespace limit
pub fn fraction(n: i128) -> i128 { n }
```

package.blood:

```blood
Package { name: "limit", caps: [] }
```

Commands:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
```

Compiler and Platform: as in the common environment above.
Expected: the Rust `Fraction` interface can represent its full signed 128-bit numerator
and denominator. Blood's documented integer range ends at 64 bits, so rejection is expected.
Actual (exit 1):

```text
[load] rejected unbound_name: i128 (limit.blood) at limit.blood:2:20
 --> limit.blood:2:20
  |
2 | pub fn fraction(n: i128) -> i128 { n }
```

Workaround: omit `Measured.from_fraction` and `Measured_f32.from_fraction_f32`.
Do not narrow the input to i64, or convert numerator and denominator separately to floats.
Both would change the Rust interface or its one-rounding result.
Notes: attempted sizes: i128 in this two-line program; the language guide lists i8 through i64.
An enhancement would be native i128, or a separate exact multiword Fraction port with full
rounding and range tests. That port belongs to a later task, not a private helper here.
The Rust one-third and i128 range-edge tests are therefore not claimed as native coverage.

## Rust type aliases are not Blood refinement types

Reproducer (`limit.blood`):

```blood
namespace limit
pub type Field = Result<f64, u8>
```

package.blood:

```blood
Package { name: "limit", caps: [] }
```

Commands:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
```

Compiler and Platform: as in the common environment above.
Expected: a transparent alias for the result type, with no additional constructor or validation.
Actual (exit 1):

```text
[load] rejected unsupported_type: `type Field` needs a rule after `where`; to wrap a T with no rule, write `struct Field { raw: T }` (limit.blood) at limit.blood:2:1
 --> limit.blood:2:1
  |
2 | pub type Field = Result<f64, u8>
```

Workaround: omit the `Field` and `Field_f32` aliases. Callers may spell
`Result<Uncertain, Unavailable>` and `Result<Uncertain_f32, Unavailable>` explicitly.
Notes: attempted sizes: a two-line alias with primitive type arguments, then the actual
Uncertain/Unavailable arguments; both are rejected. A `where true` refinement or a wrapper
would create a new type and would not preserve the alias. Transparent aliases would help.

## The Rust const-function declaration is unavailable

Reproducer (`limit.blood`):

```blood
namespace limit
pub const fn constant(value: f64) -> f64 { value }
```

package.blood:

```blood
Package { name: "limit", caps: [] }
```

Commands:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
```

Compiler and Platform: as in the common environment above.
Expected: a function that can initialize a constant, as the Rust constructor does.
Actual (exit 1):

```text
[load] rejected syntax_error: `fn` is a keyword; use `r#fn` to name it (limit.blood) at limit.blood:2:11
 --> limit.blood:2:11
  |
2 | pub const fn constant(value: f64) -> f64 { value }
```

Workaround: ordinary Blood functions can initialize constants. This succeeding program
was checked; const-function syntax alone does not require an omission:

```blood
namespace limit
pub fn identity(value: f64) -> f64 { value }
pub const SAMPLE: f64 = identity(6.91)
```

The same package.blood and command print `ok: check` (exit 0).
Notes: attempted sizes: a one-argument identity, then the two-argument constructor.
The remaining blocker for `constant` is its message-bearing panic below.

## A message-bearing panic has no matching native operation

Reproducer (`limit.blood`):

```blood
namespace limit
pub fn constant(value: f64, std_dev: f64) -> f64 {
    if !(std_dev.is_finite() && std_dev >= 0.0) {
        panic("Measured::constant: std_dev must be finite and not negative")
    }
    value
}
```

package.blood:

```blood
Package { name: "limit", caps: [] }
```

Commands:

```sh
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood map --sig '*panic*')
```

Compiler and Platform: as in the common environment above.
Expected: invalid standard deviations stop with the exact Rust panic text shown above,
including in constant initialization; valid calls preserve both fields.
Actual (`blood check`, exit 1):

```text
[load] rejected unbound_name: panic (limit.blood) at limit.blood:4:9
 --> limit.blood:4:9
  |
4 |         panic("Measured::constant: std_dev must be finite and not negative")
```

For the symbol query, first replace `limit.blood` with just `namespace limit`
so the intentionally unbound call does not prevent name lookup.
Actual (`blood map`, exit 1):

```text
error: no match for '*panic*'
```

Workaround: omit `constant` and `constant_f32`; callers use the fallible `new` constructors
or `exact` for zero deviation. Do not change panic into a fallible return, a service
requirement, or an assertion with a different reason text.
Notes: attempted sizes: the seven-line constructor above and a direct assertion with
an attached message. The latter is rejected at the comma (`expected a newline or ';'`).
Blood's ordinary assertion has a generic trap; `std.test.fail_msg` requires the
`std.test.Asserts` service. Neither preserves the public constructor contract.
A native message-bearing panic usable during constant evaluation would remove this blocker.
The omitted constructors' panic and const-item tests are not claimed as native coverage.

## Port boundary

`rules.rs` contains private derivative helpers unused by the measured functions;
`scalar.rs` and `float.rs` provide generic trait machinery. None needs a Blood file
for this task. Only `measured.blood` is needed by the ported public functions.
`MeasuredFloat` is replaced by the two concrete precision-specific implementations.
The Rust fields have no default; Blood construction supplies every field explicitly.
No Display formatting methods are added: the six public constructor/accessor functions
and their required data types are this task's port boundary. Error payload strings
are preserved, including the empty input name from `new`.
The check program is a compilable entry point; table replay is the following task.

## Mutable vector slice loses write permission through a failing constructor

Reproducer (`probe.blood`):

```blood
namespace probe
pub enum Error { Empty }
struct Holder { values: [u64] }
fn make(mut values: [u64]) -> Holder fails { Error } { Holder { values } }
fn Holder.write(mut h: Holder) { h.values[0] = 1u64 }
pub fn run() {
    let values: Vec<u64> = Vec.new()
    values.push(0u64)
    let h = make(mut values.view_of_mut()) catch { Error.Empty => return }
    h.write()
}
```

package.blood:

```blood
Package { name: "probe", caps: [] }
```

Commands: create an isolated folder containing only the two files above, then run
from that folder. Use a writable absolute cache directory to suppress unrelated
cache permission notices.

```sh
export XDG_CACHE_HOME="$PWD/cache"
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check
```

Compiler: `blood 0.0.25 (store vintage #e480e909)`.
Platform: Ubuntu 24.04.5 LTS (Noble Numbat), x86_64.
Expected: acceptance. The vector is local, the constructor receives an exclusive
slice, and the returned holder is the only active holder when it writes.
Actual (exit 1), full compiler output:

```text
[access] rejected cannot_mutate_immutable_borrow: this writes through a read borrow: mark the parameter `mut` (`fn f(mut x: T)`), pass `mut x` at the call, or write a local copy (probe:probe.run) at probe.blood:10:5 (expr 14)
  --> probe.blood:10:5
   |
10 |     h.write()
error: 1 definition(s) refused
```

Workaround: the replay uses a fixed local array and passes `mut counts[0..n]`
to `Histogram.new`. It observes the caller's bins after the histogram's final use.
The numeric functions and replay comparisons are unchanged.
Notes: attempted sizes: one-element vector in this reduced program; vectors of
0, 1, 2, 4 and 10 bins in replay. A constructor without `fails` accepts the vector
case. Matching the result and cloning its holder did not restore write permission.
Fixed local arrays work, including empty and sliced arrays. This is a suspected
compiler ownership-analysis fault, not a request to add allocation to the library.

## Bulk optional mutable output references

This is a language limitation, not an established compiler correctness fault.
Rust `Option<&mut RunningSummary>` requires a mutable borrowed object. Blood's
`view T` is read-only. Storing an owned value instead copies the caller's summary;
copying back into the option still does not update the caller's original object.

Reproducer (`limit.blood`):

```blood
namespace optional
pub struct Output { pub count: u64 = 0 }
pub struct Options { pub summary: Option<view Output> = .None }
pub fn Options.record(mut options: Options) {
    if options.summary is .Some(summary) { summary.count = 1u64 }
}
test "optional caller output" {
    let output = Output {}
    let options = Options { summary: .Some(output) }
    options.record()
    assert output.count == 1u64
}
```

package.blood:

```blood
Package { name: "optional", caps: [] }
```

Commands (from an isolated directory containing only these two sources):

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test
```

Compiler: `blood 0.0.25 (store vintage #e480e909)`.
Platform: Ubuntu 24.04.5 LTS, x86_64.
Use a writable `XDG_CACHE_HOME` to avoid unrelated cache-directory notices.

Expected: a mutable borrowed-output representation updates the caller's count to 1.
Actual (exit 2, complete compiler messages):

```text
query-v2 test scope=workspace
optional.optional caller output (depth 0, Direct) unprepared
refused optional.optional caller output: [check] rejected cannot_mutate_immutable_borrow: cannot mutate local `summary` through an immutable borrow — bind a mutable owner or `.clone()` it (optional.Options.record) at limit.blood:5:44 (expr 6)
 --> limit.blood:5:44
  |
5 |     if options.summary is .Some(summary) { summary.count = 1u64 }
  hint: mutate a writable copy if cloneable (`let owned = summary.clone()`, or `.to_vec()` for a slice); to write a `for` loop element in place, iterate `for summary in mut xs`
listed=0 picked=1 executed=0 passed=0 failed=0 skipped=0 refused=1
```

Workaround: none preserving the Rust optional-reference interface. Leave
`BulkStatistics.record` unported. `BulkStatistics.check` only reads groups and
is ported. Explicit one-element slices and owned/cloned option payloads were
also tried; the former were refused as immutable borrowed mutation and the
latter would change caller-update semantics. No replacement with those semantics
is shipped. The reproducer uses one optional object and one integer field.

## Dual requires a const-generic fixed array

This is a language limitation, not an established compiler correctness fault.
It blocks all seven public declarations in `src/dual.rs`: `new`, `constant`,
`variable`, `parts`, `value`, `chain` and `chain2`, for both f64 and f32.

Reproducer (`probe.blood`, complete):

```blood
namespace dual_probe
pub struct Dual<N> { parts: [f64; N] }
```

package.blood (complete):

```blood
Package { name: "dual_probe", version: "0.1.0", caps: [] }
```

Commands: place only the two files above in `target/dual-probe`, then run from
that directory. The cache must be outside that directory.

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 XDG_CACHE_HOME=/tmp/numcore-dual-cache nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 XDG_CACHE_HOME=/tmp/numcore-dual-cache nice -n 10 blood check
```

Compiler: `blood 0.0.25 (store vintage #e480e909)`.
Platform: Ubuntu 26.04.1 LTS (Resolute Raccoon), x86_64.

Expected: a way to express a Copy dual value with exactly N derivatives, with N
part of its type. Rust accepts all N, including zero. The type parameter in the
small program above tests whether a symbolic array length is accepted; it is
not proposed as valid Rust const-generic syntax in Blood.

Actual (exit 1, full diagnostic):

```text
[load] rejected syntax_error: expected a written-out number as the array's length, as in `[u8; 4]` or `[0; 4]`; for any other length, use a `Vec` (`Vec.filled(n, x)`, where `n` is a `u64`) or take a slice (`[u8]`) (probe.blood) at probe.blood:2:35
 --> probe.blood:2:35
  |
2 | pub struct Dual<N> { parts: [f64; N] }
```

Workaround: none that preserves this task's API. Omit `new`, `constant`,
`variable`, `parts`, `value`, `chain`, `chain2` and their f32 twins, with individual
`Not ported` lines at the module head. Keep their replay rows absent: unknown
functions and existing false-table failures remain enforced. No native dual
unit tests or numeric replay coverage are claimed.

The remaining four methods have the same type blocker, not a numeric defect:
`parts` must borrow exactly `[T; N]`; `value` receives the whole Copy dual even
though it returns a scalar; `chain` receives and returns that dual; `chain2`
receives two duals with the same N and returns another. Returning a slice,
passing a plain scalar to `value`, or using runtime derivative counts would
change those signatures. The f32 twins have the same obstruction. No private
`scale` or `combine` helper is needed without a callable chain method.
The `.atan2()`, `.hypot()` and `.powf()` rounding exception does not apply:
none of these seven public methods invokes them and no numeric port is claimed.

Notes: attempted sizes: a struct and constructor using `<const N: u64>` with
`[f64; N]`, then the struct alone with `<N: u64>`, then the two-line reproducer
above with `<N>`. The first rejects the `const` keyword; both alternatives
reject N as an array length. A literal `[f64; 2]` works (checked with the test
below). A fixed size would exclude other Rust N values. A slice borrows storage
and changes value/Copy semantics; a Vec allocates and loses the compile-time
length. Neither is a faithful replacement. A storage-type generic alone cannot
construct `[0; N]` for `constant` or express its required array element type.
Native const-generic array lengths would remove this blocker.

Positive control (`probe.blood`, complete, same package and commands):

```blood
namespace dual_probe
@derive(Copy)
pub struct Dual { value: f64, parts: [f64; 2] }
test "literal fixed array is supported" {
    let a = Dual { value: 2.0, parts: [1.0, 0.0] }
    let b = a
    assert a.parts[0] == b.parts[0]
    assert b.value == 2.0
}
```

After `blood check`, use the same environment and limits with `blood test`.
Expected and actual: the single test passes. The failing program is only in this
record; no failing Blood source is added to the workspace.

## Adaptive benchmark checksums reject unchanged results

Reproducer (`bench.blood`):

```blood
namespace repro
pub fn bench_count(mut b: std.perf.Bencher) -> u64 {
    let acc = 0u64
    while b.step() { acc = acc.wrapping_add(1u64.black_box()) }
    acc
}
```

package.blood:

```blood
Package { name: "repro", caps: [] }
```

Commands, from a fresh `target/blood-bench-checksum-repro` with these two files:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 BLOOD_JOBS=2
export XDG_CACHE_HOME="$PWD/../blood-tool-cache"
nice -n 10 blood --version
nice -n 10 blood bench --samples 3 --min-ms 1 --save before
nice -n 10 blood bench --samples 3 --min-ms 20 --compare before
```

Compiler: `blood 0.0.25 (store vintage #e480e909)` (`blood --version`).
Platform: Ubuntu 26.04.1 LTS, Linux, x86_64.
Expected: unchanged per-iteration results remain comparable when calibration changes
iteration counts. The checksum counts iterations, so its total legitimately changes.
Actual, complete command messages:

```text
$ blood bench --samples 3 --min-ms 1 --save before
exit 0
name               median ns/iter  p95 ns/iter  peak RSS
--------------------------------------------------------
repro.bench_count            6.26         6.95   2.1 MiB
bench: 1 benchmark (-O3)
saved baseline: .blood/bench/before.jsonl

$ blood bench --samples 3 --min-ms 20 --compare before
exit 1
name               median ns/iter  p95 ns/iter  peak RSS
--------------------------------------------------------
repro.bench_count            3.13         3.16   2.1 MiB
bench: 1 benchmark (-O3)
CHECKSUM_MISMATCH repro.bench_count baseline expected=521557 got=33379669
```

Workaround: preserve the benchmark source and inputs; save repeated runs separately
and compare per-iteration timing ranges. Use the independent Rust table replay for
result correctness. Do not replace or suppress checksums to force a passing comparison.
The required `blood bench --compare before` was attempted on the full workspace and
also reported checksum mismatches after the fraction speed improvement.
Notes: suspected benchmark-tool comparison limitation, not a numerical compiler fault.
Attempted sizes: the original 40 benchmarks, then this one six-line function with one
wrapping increment. The smaller reproduction changes only calibration duration,
with identical source, input and per-iteration result; no external dependency.

## Nested split views are refused without an escaping result

Reproducer (`view.blood`):

```blood
namespace repro
pub fn count(table: str) -> u64 {
    let rows = std.text.split_views(table, "\n")
    let row = rows[0u64]
    let fields = std.text.split_views(row, "\t")
    fields.len()
}
```

package.blood:

```blood
Package { name: "repro", caps: [] }
```

Commands, from a fresh `target/blood-nested-view-repro` with these two files:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 BLOOD_JOBS=2
export XDG_CACHE_HOME="$PWD/../blood-tool-cache"
nice -n 10 blood --version
nice -n 10 blood check
```

Compiler: `blood 0.0.25 (store vintage #e480e909)` (`blood --version`).
Platform: Ubuntu 26.04.1 LTS, Linux, x86_64.
Expected: for a nonempty table, both split results are consumed before the borrowed
parameter ends; only the integer field count leaves the function.
Actual (exit 1), full messages:

```text
[access] rejected view_escapes: borrowed view (borrowed at expr 1) (repro:repro.count) at view.blood:5:18 (expr 9)
 --> view.blood:5:18
  |
5 |     let fields = std.text.split_views(row, "\t")
 at view.blood:3:16 (expr 1): `row` borrows `table` here
 --> view.blood:3:16
  |
3 |     let rows = std.text.split_views(table, "\n")
  hint: `row` holds a view of `table` past its lender: return `-> view T from { table }` to hand it back, write `.clone()` where the view is kept, take `move` if the caller can give it up, or declare `from {}` on the service or trait op when its result owns what it returns
error: 1 definition(s) refused
```

Workaround: replace only the outer call with `std.text.split(table, "\n")`.
The rows then own their strings, while fields and key prefixes borrow each row.
The same `blood check` command then exits 0 with `ok: check`.
Notes: suspected conservative view-origin checking, not a numerical compiler fault.
Attempted sizes: the complete replay comparator, then this seven-line library
function. An explicit `let row: view str = rows[0u64]` gives the same refusal at
line 5 with the same full messages above; owned outer splitting passes.
The rejected candidate is not retained as an executable workspace source.
