# ricemath-core for Blood

Blood itself is pre-alpha, changes often and is not for production use.
This package is tested with Blood 0.0.25 only.

Use this native Blood package for measured values with uncertainty, exact fractions,
and summaries of many rows. The library calls no C or Rust library. It does not
provide the Rust numeric traits or dual numbers. See the omissions below.

## Install

Blood has no package registry. From your application's package folder, add the
Git repository and select its library subfolder. Replace `FULL_COMMIT` with a full
40-hex commit of this repository that contains `blood/core`:

```sh
blood pkg add https://github.com/ricemath/ricemath-num-core.git --rev FULL_COMMIT --path blood/core
```

A Git URL accepts one of `--tag`, `--branch` or `--rev`. A tag must exist and contain
the Blood package; no tag is recommended here. The `--path` option selects the
subfolder. `package.lock` pins contents. These instructions follow
`blood pkg add --help` and `blood guide packages` in Blood 0.0.25.
Install requires access to the Git repository; the checks of this checkout run offline.

## Complete example

The workspace member [example/](example/) contains this complete program.
In an application that depends on the package, put it in `example.blood` and set
`entry: "example.main"` and `caps: [.Stdio]` in your `package.blood`.
From this checkout, run it with the commands below.

```blood
namespace example

pub fn main() needs { std.sys.Stdio } {
    let m = ricemath_core.Measured.new(1.5, 0.25) catch {
        _ => { std.sys.Stdio.eprintln("invalid standard deviation"); return }
    }
    let written = try std.sys.Stdio.write_out("value: ${m.value()}\nstandard deviation: ${m.std_dev()}\n")
    if written is .Err(_) { std.sys.Stdio.eprintln("could not write output") }
}
```

```sh
cd blood
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build example.main -o ../target/blood-user-example
../target/blood-user-example
```

Output:

```output
value: 1.5
standard deviation: 0.25
```

The Blood gate builds and runs this program, compares its source with this page,
and compares its complete standard output, including the last newline.

## Read an error

`Measured.new` fails with `UncertainError.BadStdDev { input: "" }` when the
standard deviation is negative, infinite or NaN. The value itself is not checked.
Use `catch` as in the example, or `try` to inspect `.Ok(value)` and `.Err(error)`.
`BadCorrelation { reason }` reports a bad correlation; `Unavailable { reason }`
explains why an output is missing. `WarningKind.NearLimit` and
`WarningKind.OutsideCalibration` label warnings in an `Uncertain` output.

Fraction operations return `.None` for an unrepresentable result, zero denominator,
or division by zero, and `.Some(value)` on success. This is not an exception.
Bulk operations fail with `LimitMismatch` for different limits, `EdgesMismatch`
for different histogram layouts, `BadHistogram` for invalid edges or no bins,
`GroupOutOfRange { row }` for a bad group or `RowOutOfRange { row }` for a missing row.
See [compiler faults and language limits](COMPILER-BUGS.md) for the documented workarounds and omissions.

## Functions

All public functions live in namespace `ricemath_core`. Call them as `Type.function`
or as methods of their first argument. Default float functions use `f64`;
`Measured_f32` uses explicitly suffixed names. `to_float_f32` and
`from_float_exact_f32` are the `f32` fraction conversions.

Values and standard deviations use the caller's unit. A variance uses its square.
Fractions, probabilities, indices and counts have no physical unit. Row and count
arguments use `u64`; group identifiers use `u32`. Integer words are `(high, low)`
`u64` pairs in two's complement, with the full signed 128-bit range. Fraction
functions use those pairs instead of a built-in `i128`.

The following plain descriptions come from the [shared user page](../docs/pages/functions.md).
Rust-specific calls in these descriptions describe the shared semantics; the function
table below gives the Blood inputs and results. Unsupported calls are listed below.

### Measured

A number with its standard deviation (the size of its uncertainty). Use `Measured::new(value, std_dev)` for `f32` or `f64`. It returns an error when `std_dev` is negative, infinite or NaN. The value is not checked here: the function that receives it checks the range. `Measured::exact(value)` sets the deviation to 0. Read the parts with `value()` and `std_dev()`. `Measured::from_fraction(f)` takes an exact `Fraction` and returns `None` when `to_float` gives `None`; its deviation is 0. A deviation of 0 means "no measurement uncertainty", not an exact match: the value can differ from the fraction by one rounding, for example 1/3.

The module `ricemath_core::measured` also holds `Uncertain` (an output with a deviation and an optional warning), `Unavailable` (why an output is missing), `Field` (one output of a function with more outputs) and `UncertainError`. There is no plain-error variant: a library keeps its own plain error type. A library may re-export these types later in place of its local type. `Measured` has the C layout of `rm_measured`: value first, then deviation. `WarningKind` has `NearLimit` (text `near_limit: <input>`) and `OutsideCalibration` (an input is outside the range of the data behind a formula; text `outside_calibration: <input>`). `Measured::exact`, `value` and `std_dev` are `const fn`. `Measured::new`, `exact` and `from_fraction` are bounded by the sealed trait `measured::MeasuredFloat` (f32 and f64; method names start with `measured_`), which `Float` has as a supertrait, so a library trait can add it as a supertrait with no ambiguous name. The error is `UncertainError`; a library makes its own error from it with `From` (see the rustdoc of `UncertainError`).

### Fraction

An exact fraction of two integers, for example `3/2`. It is always reduced (`6/-4` is stored as `-3/2`), the denominator is above 0 and zero is `0/1`. Use `Fraction::new(num, den)`; read the parts with `numer()` and `denom()`. The numerator and the denominator are `i128` values, so a library can hand a fraction to another library without a copy of the type.

There are no `+` and `*` operators, because an overflow must stay visible. `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_neg`, `recip` and `checked_powi` give an exact result, or `None`. `None` means that the reduced result does not fit in the integers, or that you divide by 0 (`new` also gives `None` for a denominator of 0). It never means a rounded or a wrapped value. Common factors are cancelled first, so a product such as `(MAX/3) * (3/MAX)` works. The order of two fractions is always correct.

`to_float::<f32>()` and `to_float::<f64>()` round one time, to the nearest float, and give `None` below the smallest normal number or above the largest finite number. `from_float_exact(x)` gives the exact value of a finite float when it fits, else `None`. A function such as `sqrt` or `ln` has no exact fraction result in general, so it has no function for `Fraction`: convert with `to_float`, call the function, and keep the float.

### RunningSummary

The summary of a bulk call, in module `ricemath_core::bulk`. `push(row, value)` adds one value; `push_f32(row, value)` widens an `f32` first (exact); `push_failed()` counts a row with no value. A value that is not finite counts as failed and changes nothing else. Read `count()`, `failed()`, `mean()`, `variance()` (sample variance, divisor `n - 1`), `std_dev()`, `min()` and `max()`. `min()` and `max()` give `(row, value)`; the first row wins a tie. `merge(&other)` joins two parts and `reset()` empties the summary. The mean and the variance are `None` when there is no value, and the variance is `None` for one value.

Rows pushed in order give the same bits whatever the size of the chunks. After a `merge` the count, the failed count, the smallest and the largest value are equal to one pass, but the last bits of the mean and the variance can differ.

### LimitCount

The rows on each side of a limit: `below` (value below the limit) and `at_or_above`. `LimitCount::new(limit)`, `push(value)` and `merge(&other)`. A value that is not finite is not counted. `merge` returns `LimitMismatch` when the limits are different.

### Histogram

Equal bins from `low` (included) to `high` (excluded), with the counts in a slice of the caller, plus `below()` and `above()`. `Histogram::new(low, high, &mut counts)`, `push(value)`, `merge(&other)` (it refuses other edges or another bin count), `counts()` and `bins()`. `quantile_bounds(q)` gives the two edges of the bin that holds the quantile (the value of rank `max(1, ceil(q * total))`), not one number that looks exact. It gives `None` when `q` is outside 0 to 1, when there is no row, or when the quantile is below or above the bins.

### BulkStatistics

The options of one bulk call. Every part is optional and `BulkStatistics::default()` has none: `summary` (one `RunningSummary`), `limits` (a slice of `LimitCount`), `histogram` and `groups` (`Groups`: a group number for each row, and one `RunningSummary` for each group). `check()` finds a group number outside the slice before the calculation starts. `record(row, Option<f64>)` fills every part that is present; `None` and a value that is not finite are failed rows. With no part, `record` stores nothing and never fails. It returns `RowOutOfRange` or `GroupOutOfRange` for a bad group lookup, and then records nothing. `BulkError` is the error type of this module.

### Blood function inputs and results

The shared descriptions above state the mathematical meaning. Blood spelling and
failure forms differ: Rust `::` becomes `.`, `Result` becomes `fails`, and integer
arguments use the word pairs described above. `BulkStatistics {}` constructs empty
options; its `record` function is unavailable. Blood has no `Fraction` ordering
operator here; the predicates below are the available tests.

| Function | Inputs | Result and units |
|---|---|---|
| `BulkStatistics.check` | statistics | no result; validates optional group identifiers or fails with GroupOutOfRange |
| `Fraction.checked_add` | Fraction, other Fraction | Option of exact sum; None for overflow |
| `Fraction.checked_div` | Fraction, other Fraction | Option of exact quotient; None for overflow or division by zero |
| `Fraction.checked_mul` | Fraction, other Fraction | Option of exact product; None for overflow |
| `Fraction.checked_neg` | Fraction | Option of exact negative |
| `Fraction.checked_powi` | Fraction, exponent: i32 | Option of exact integer power; None for overflow or zero to a negative power |
| `Fraction.checked_sub` | Fraction, other Fraction | Option of exact difference; None for overflow |
| `Fraction.denom` | Fraction | positive denominator word pair |
| `Fraction.from_float_exact` | value: f64 | Option of exact Fraction, None if nonfinite or outside integer range |
| `Fraction.from_float_exact_f32` | value: f32 | Option of exact Fraction, same rules as from_float_exact |
| `Fraction.from_int` | integer: word pair | Fraction with denominator one |
| `Fraction.is_integer` | Fraction | bool: denominator is one |
| `Fraction.is_positive` | Fraction | bool: numerator is positive |
| `Fraction.is_zero` | Fraction | bool: numerator is zero |
| `Fraction.new` | numerator, denominator: word pairs | Option of reduced Fraction; None for zero denominator or overflow |
| `Fraction.numer` | Fraction | signed numerator word pair |
| `Fraction.recip` | Fraction | Option of reciprocal; None for zero or overflow |
| `Fraction.to_float` | Fraction | Option of f64, rounded once, ties to even; normal finite range or zero |
| `Fraction.to_float_f32` | Fraction | Option of f32, same rules as to_float |
| `Histogram.above` | histogram | u64 count at or above high |
| `Histogram.below` | histogram | u64 count below low |
| `Histogram.bins` | histogram | u64 number of bins |
| `Histogram.counts` | histogram | borrowed [u64] bin counts |
| `Histogram.merge` | mutable histogram, other histogram | no result; combines counts or fails with EdgesMismatch |
| `Histogram.new` | low, high: f64; mutable counts: [u64] | Histogram borrowing zeroed counts; finite ordered edges in input unit; fails with BadHistogram |
| `Histogram.push` | mutable histogram, value: f64 | no result; counts finite values in bins, below or above |
| `Histogram.quantile_bounds` | histogram, q: f64 in [0, 1] | Option of (low, high) bounds in input unit; None if empty or invalid q |
| `LimitCount.merge` | mutable counter, other counter | no result; combines counts or fails with LimitMismatch |
| `LimitCount.new` | limit: f64 | empty LimitCount; limit has input unit |
| `LimitCount.push` | mutable counter, value: f64 | no result; counts below or at/above limit; ignores nonfinite values |
| `Measured.exact` | value: f64 | Measured with deviation zero, input unit |
| `Measured.new` | value, std_dev: f64 | Measured; both fields retain the input unit; fails for a bad deviation |
| `Measured.std_dev` | Measured | f64 deviation, input unit |
| `Measured.value` | Measured | f64 value, input unit |
| `Measured_f32.exact_f32` | value: f32 | Measured_f32 with deviation zero, input unit |
| `Measured_f32.new_f32` | value, std_dev: f32 | Measured_f32; same rules as new |
| `Measured_f32.std_dev_f32` | Measured_f32 | f32 deviation, input unit |
| `Measured_f32.value_f32` | Measured_f32 | f32 value, input unit |
| `RunningSummary.count` | summary | u64 successful count |
| `RunningSummary.failed` | summary | u64 failed count |
| `RunningSummary.max` | summary | Option of (row, value), input unit; first row wins ties |
| `RunningSummary.mean` | summary | Option of f64 mean, input unit; None when empty |
| `RunningSummary.merge` | mutable summary, other summary | no result; combines counts and statistics |
| `RunningSummary.min` | summary | Option of (row, value), input unit; first row wins ties |
| `RunningSummary.new` | none | empty RunningSummary |
| `RunningSummary.push` | mutable summary, row: u64, value: f64 | no result; updates summary in input units; nonfinite value counts as failed |
| `RunningSummary.push_f32` | mutable summary, row: u64, value: f32 | no result; widens exactly then updates as push |
| `RunningSummary.push_failed` | mutable summary | no result; increments failed count |
| `RunningSummary.reset` | mutable summary | no result; clears all counts and statistics |
| `RunningSummary.std_dev` | summary | Option of f64 sample deviation, input unit; None below two values |
| `RunningSummary.variance` | summary | Option of f64 sample variance, squared input unit; None below two values |

## Unsupported interfaces

Every explicit module omission and every Rust public function without a Blood
twin is named below. Names include their type to distinguish, for example,
`Dual.value` from `Measured.value`. The gate checks this inventory against source.

Not in this language: `BaseFloat.ceil`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.copysign`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.floor`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.from_u32`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.is_finite`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.is_nan`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.is_sign_negative`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.max`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.min`: The Rust numeric trait interface is not provided by this Blood package.; `BaseFloat.round`: The Rust numeric trait interface is not provided by this Blood package.; `BulkStatistics.record`: Blood 0.0.25 refuses mutation through optional borrowed outputs; copying would lose caller updates.; `Dual.chain`: its receiver and result Dual<T, N> require the unsupported const-generic fixed array.; `Dual.chain2`: both receivers and the result require the same unsupported const-generic fixed array N.; `Dual.chain2_f32`: the same two-input and result type limitation applies to f32.; `Dual.chain_f32`: the same receiver and result type limitation applies to f32.; `Dual.constant`: the result type and zero-filled array require the unsupported const parameter N.; `Dual.constant_f32`: the same fixed-array type limitation applies to f32.; `Dual.new`: Blood 0.0.25 cannot express the const-generic fixed array in Dual<T, N>; see COMPILER-BUGS.md, "Dual requires a const-generic fixed array".; `Dual.new_f32`: the same fixed-array type limitation applies to f32.; `Dual.parts`: the borrowed return type &[T; N] requires the unsupported const-generic fixed array.; `Dual.parts_f32`: the same borrowed fixed-array type limitation applies to f32.; `Dual.value`: its receiver Dual<T, N> requires the unsupported const-generic fixed array, even though the result is scalar.; `Dual.value_f32`: the same receiver type limitation applies to f32.; `Dual.variable`: the result type requires N, including N = 0 and arbitrary valid or invalid indices.; `Dual.variable_f32`: the same fixed-array type limitation applies to f32.; `Float.frexp`: The Rust numeric trait interface is not provided by this Blood package.; `Float.from_bits_u64`: The Rust numeric trait interface is not provided by this Blood package.; `Float.from_usize`: The Rust numeric trait interface is not provided by this Blood package.; `Float.ldexp`: The Rust numeric trait interface is not provided by this Blood package.; `Float.ln_gamma`: The Rust numeric trait interface is not provided by this Blood package.; `Float.mul_add`: The Rust numeric trait interface is not provided by this Blood package.; `Float.next_down`: The Rust numeric trait interface is not provided by this Blood package.; `Float.next_up`: The Rust numeric trait interface is not provided by this Blood package.; `Float.to_bits_u64`: The Rust numeric trait interface is not provided by this Blood package.; `Float.to_f64`: The Rust numeric trait interface is not provided by this Blood package.; `Measured.Field`: Blood type declarations are refinements, not Rust aliases.; `Measured.Field_f32`: Blood type declarations are refinements, not Rust aliases.; `Measured.constant`: no message-bearing panic preserving the Rust contract; see COMPILER-BUGS.md.; `Measured.constant_f32`: no message-bearing panic preserving the Rust contract; see COMPILER-BUGS.md.; `Measured.from_fraction`: Fraction uses i128, which Blood 0.0.25 does not support.; `Measured.from_fraction_f32`: Fraction uses i128, which Blood 0.0.25 does not support.; `MeasuredFloat.measured_from_fraction`: The Rust numeric trait interface is not provided by this Blood package.; `MeasuredFloat.measured_std_dev_is_valid`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.abs`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.acos`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.acosh`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.asin`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.asinh`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.atan`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.atan2`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.atanh`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.cbrt`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.chain`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.chain2`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.cos`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.cosh`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.erf`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.erfc`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.exp`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.exp_m1`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.from_base`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.from_f64`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.from_work`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.hypot`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.ln`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.ln_1p`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.log10`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.log2`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.powf`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.sin`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.sinh`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.sqrt`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.tan`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.tanh`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.to_work`: The Rust numeric trait interface is not provided by this Blood package.; `Scalar.value`: The Rust numeric trait interface is not provided by this Blood package.; `above`: The Rust numeric trait interface is not provided by this Blood package.; `below`: The Rust numeric trait interface is not provided by this Blood package.; `bins`: The Rust numeric trait interface is not provided by this Blood package.; `chain`: The Rust numeric trait interface is not provided by this Blood package.; `chain2`: The Rust numeric trait interface is not provided by this Blood package.; `constant`: The Rust numeric trait interface is not provided by this Blood package.; `counts`: The Rust numeric trait interface is not provided by this Blood package.; `exact`: The Rust numeric trait interface is not provided by this Blood package.; `from_fraction`: The Rust numeric trait interface is not provided by this Blood package.; `merge`: The Rust numeric trait interface is not provided by this Blood package.; `new`: The Rust numeric trait interface is not provided by this Blood package.; `parts`: The Rust numeric trait interface is not provided by this Blood package.; `push`: The Rust numeric trait interface is not provided by this Blood package.; `quantile_bounds`: The Rust numeric trait interface is not provided by this Blood package.; `std_dev`: The Rust numeric trait interface is not provided by this Blood package.; `value`: The Rust numeric trait interface is not provided by this Blood package.; `variable`: The Rust numeric trait interface is not provided by this Blood package.


## Release notes

- 0.1.3: native measured values, fractions and bulk summaries; tested with Blood
  0.0.25 only. The user example is checked against this page in the Blood gate.
- Dual numbers, Rust numeric traits, measured constants and measured fraction
  construction, field aliases and bulk record remain unavailable as listed above.
- Fraction integers use word pairs; no built-in i128 or ordering operator is exposed.

Source: [core/](core/). See the repository [change log](../CHANGELOG.md).
