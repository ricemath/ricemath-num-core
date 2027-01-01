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
