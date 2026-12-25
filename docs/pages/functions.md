
# ricemath-core

## In plain words

This crate gives the ricemath crates shared number traits for `f32` and `f64`. It also gives a [dual number](https://en.wikipedia.org/wiki/Dual_number), which works out a value and its exact slopes (first [derivatives](https://en.wikipedia.org/wiki/Derivative)) in one pass.

**What you can do with it:**

- Write one function that works for plain `f32`, plain `f64` and dual numbers: bound it with [`Scalar`](#scalar) or [`Real`](#real).
- Get the exact slope of a formula without a finite-difference step: seed a variable with [`Dual::variable`](#dualvariable), run the formula, read the slopes with [`Dual::parts`](#dualparts).
- Get the slopes for many inputs at once: a [`Dual<f64, 2>`](#dual) holds two slopes, one for each input.
- Add a function that this crate does not have: give its value and derivative to [`Dual::chain`](#dualchain), or to [`Dual::chain2`](#dualchain2) for two numbers.
- Round, compare and test plain floats in generic code: use [`BaseFloat`](#basefloat).
- Look at the bits of a float, or step to the next float: use [`Float`](#float).

**Who uses it:**

- Engineers who fit a model to data: the optimizer needs the slope of the error, and a dual number gives it with no hand-made formula.
- Scientists who write a simulation: they need the sensitivity of a result to each input.
- Library authors who write numeric code once and want it to work for `f32`, `f64` and slopes.
- Users of other ricemath crates, which use this crate inside.

**Main topics:**

- [Dual numbers](https://en.wikipedia.org/wiki/Dual_number): a value and its slopes travel together through each operation.
- [Automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation): the method that gives exact slopes by program, not by formula or by small steps.
- [Chain rule](https://en.wikipedia.org/wiki/Chain_rule): the rule that combines the slope of a function with the slope of its input.
- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic): the computer numbers `f32` and `f64`, with their rounding.
- [Traits in Rust](https://en.wikipedia.org/wiki/Trait_(computer_programming)): named sets of abilities that let one function accept many number types.
- [C mathematical functions](https://en.wikipedia.org/wiki/C_mathematical_functions): the crate calls the `libm` library for `sin`, `exp` and the others, so the bits are the same on every platform.

**Example.** A function that works for a plain `f64` and for a dual number (from the crate README):

```rust
use ricemath_core::{Dual, Scalar};

fn double_sin<T: Scalar>(x: T) -> T {
    x.sin() * T::TWO
}

let plain = double_sin(0.0_f64);
assert_eq!(plain, 0.0);

let x = Dual::new(0.0_f64, [1.0]);
let y = double_sin(x);
assert_eq!(y.value(), 0.0);
assert_eq!(y.parts(), &[2.0]); // 2 * cos(0) = 2
```

The slope of `2 * sin(x)` at `x = 0` is `2 * cos(0) = 2`. The dual number gives that 2 with no extra code.

![A curve y = x * x with a tangent line at x = 3. The point has value 9 and slope 6.](../images/dual-slope.svg)

The picture shows what the "slope" part of a dual number means: it is the slope of the tangent line at the point.

## Words to know

- **<abbr title="A rule for how fast a result changes when its input changes.">derivative</abbr>** or slope: see [derivative](https://en.wikipedia.org/wiki/Derivative). A dual number holds the first derivatives, one for each variable.
- **[Dual number](https://en.wikipedia.org/wiki/Dual_number)**: `Dual<T, N>`, a value with `N` slopes.
- **[Partial derivative](https://en.wikipedia.org/wiki/Partial_derivative)**: the slope with respect to one input while the others stay fixed. Each slope in a dual number is one of these.
- **<abbr title="The input that you seed with slope one, so that the result slopes are slopes with respect to it.">seed</abbr>**: the start slope of a variable. `Dual::variable` gives its own slope the value one and the other slopes zero.
- **[Chain rule](https://en.wikipedia.org/wiki/Chain_rule)**: the slope of a function of a function is a product of slopes.
- **[Trait](https://en.wikipedia.org/wiki/Trait_(computer_programming))**: a named set of abilities of a type.
- **<abbr title="A trait that only this crate can give to a type. Your own types cannot join it.">sealed</abbr>**: all four traits of this crate are sealed. The set of types is fixed by this crate.
- **[Generic programming](https://en.wikipedia.org/wiki/Generic_programming)**: one function body that works for many types, such as `fn f<T: Scalar>(x: T) -> T`.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic)**: a computer number with a limited number of digits. `f32` is the [single-precision format](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and `f64` is the [double-precision format](https://en.wikipedia.org/wiki/Double-precision_floating-point_format).
- **[NaN](https://en.wikipedia.org/wiki/NaN)**: "not a number". It is the result of a function outside its domain, such as `sqrt(-1)`.
- **[Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon)**: the gap between 1 and the next float above 1. The constant is `EPSILON`.
- **[Rounding](https://en.wikipedia.org/wiki/Rounding)**: choosing a nearby number that fits. The crate rounds ties to even where it rounds by code, as in `from_usize`.
- **[Significand](https://en.wikipedia.org/wiki/Significand)**: the digit part of a float. `frexp` splits a float into a significand and a power of two.
- **[Fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation#Fused_multiply%E2%80%93add)**: `a * b + c` with one rounding. The method is `mul_add`.
- **[Gamma function](https://en.wikipedia.org/wiki/Gamma_function)**: a smooth extension of the factorial. `ln_gamma` gives the natural logarithm of its absolute value.
- **[Error function](https://en.wikipedia.org/wiki/Error_function)**: the function `erf`, used for the normal distribution. `erfc` is the complementary error function, one minus `erf`.
- **[Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions)** and **[inverse hyperbolic functions](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions)**: `sinh`, `cosh`, `tanh` and `asinh`, `acosh`, `atanh`.
- **[atan2](https://en.wikipedia.org/wiki/Atan2)**: the angle of a point `(x, y)`, with the correct quadrant.
- **[Pythagorean addition](https://en.wikipedia.org/wiki/Hypot)**: `hypot(x, y)` is the square root of `x * x + y * y`, the length of the vector.
- **<abbr title="The crate uses only the core part of the Rust library, so it needs no operating system.">no_std</abbr>** and **<abbr title="The crate never asks for heap memory.">no allocation</abbr>**: the crate runs in small and embedded programs.
- **<abbr title="Work type: the number type used for inner work, f64 for f32, f64 and Dual of them.">Work</abbr>**: the type `Scalar::Work`. It is the type for inner work. `to_work` and `from_work` convert to and from it.

## How the parts fit together

![Four trait boxes: Scalar at the top, BaseFloat and Real under it, Float under both. Each box lists the types that have the trait.](../images/trait-map.svg)

- **Traits** (what a type can do):
  - [`Scalar`](#scalar): the base. Arithmetic, constants and all the maths functions. `f32`, `f64` and `Dual` have it.
  - [`BaseFloat`](#basefloat): adds order, rounding and tests. Only `f32` and `f64` have it.
  - [`Real`](#real): a bound with no methods. `f32`, `f64` and `Dual` have it.
  - [`Float`](#float): `BaseFloat` and `Real` together, plus bit and exponent tools. Only `f32` and `f64`.
- **The dual number** ([`Dual`](#dual)) is built in three steps:
  1. Make the inputs: [`Dual::variable`](#dualvariable) for a variable, [`Dual::constant`](#dualconstant) for a fixed number, or [`Dual::new`](#dualnew) when you know the slopes.
  2. Run your formula with `+ - * /`, negation and the `Scalar` functions. The slopes follow the value.
  3. Read the answer with [`Dual::value`](#dualvalue) and [`Dual::parts`](#dualparts).
- **Your own function** with a known derivative: use [`Dual::chain`](#dualchain) for one input and [`Dual::chain2`](#dualchain2) for two.
- **Which bound to choose:** use `Real` if the function must accept dual numbers. Use `Float` if it must read bits or exponents, which dual numbers cannot give.

![A dual number with value 3 and slope 1 goes through x * x and comes out with value 9 and slope 6.](../images/dual-product-rule.svg)

## Traits

### `Scalar`

**In plain words:** the set of abilities of every number type of this crate. It gives arithmetic (`+ - * /` and negation), constants and the maths functions.

**Inputs:**

- Constants: `ZERO`, `ONE`, `TWO`, `HALF`, `PI`.
- Functions of one number: `abs`, `sqrt`, `cbrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `log2`, `log10`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `erf`, `erfc`.
- Functions of two numbers: `atan2` (`self` is the ordinate), `hypot`, `powf`.
- Conversions: `from_f64`, `from_base`, `value`, `to_work`, `from_work`.
- Chain rules: `chain` and `chain2` (see [`Dual::chain`](#dualchain) below).
- Types: `Base` is the plain float inside. `Work` is the type for inner work.

**Result:** a value of the same type. A function outside its domain gives NaN, as `libm` does. For a dual number, an undefined slope is NaN, and an inactive slope stays zero.

**It fails when:** never. There are no errors and no panics.

**Method:** each function of `f32` and `f64` is one direct `libm` call. A dual number uses the same call for its value and a derivative formula for its slopes.

**More detail:** `Scalar` is the trait you write generic code against. For `f32` and `f64`, each function is the matching `libm` function, so the result bits are the same on every platform with the same `libm` version. For a [`Dual`](#dual) the value has the same bits as the plain float. Each slope follows the [chain rule](https://en.wikipedia.org/wiki/Chain_rule): the derivative of the function times the old slope. The derivative is worked out in `f64` and rounded once to the target type. For example, the slope of `sin` uses `cos`, the slope of `ln` uses `1 / x`, and the slope of `erf` uses `2 / sqrt(pi) * exp(-x * x)`. At a point where the derivative does not exist, such as `sqrt` at 0, the slope is NaN.

**How it fits:** every other trait builds on `Scalar`: see [`BaseFloat`](#basefloat), [`Real`](#real) and [`Float`](#float). The [`Dual`](#dual) type implements it, and [`Dual::chain`](#dualchain) is the tool behind its derivative rules.

```rust
use ricemath_core::Scalar;

fn hypotenuse<T: Scalar>(a: T, b: T) -> T {
    a.hypot(b)
}
assert_eq!(hypotenuse(3.0_f64, 4.0), 5.0);
assert_eq!(hypotenuse(6.0_f32, 8.0), 10.0);
```

### `BaseFloat`

**In plain words:** the extra abilities of a plain float: order, constants, rounding and tests. A dual number does not have it.

**Inputs:**

- Constants: `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`, `NAN`, `INFINITY`, `NEG_INFINITY`, `TAU`, `FRAC_PI_2`, `LN_10`.
- Tests: `is_nan`, `is_finite`, `is_sign_negative`.
- Rounding: `floor`, `ceil`, `round`.
- Other: `from_u32`, `copysign`, `min`, `max`.
- `min(a, b)` gives `a` if `a < b`, and `b` in all other cases, also for NaN. `max` is the same with `>`.

**Result:** a value of the same type, or a `bool` for the tests.

**It fails when:** never. There are no errors and no panics.

**Method:** for `f32` and `f64`, the rounding functions and `copysign` are direct `libm` calls. The constants are the constants of Rust's own float types.

**More detail:** a dual number has no order, because a value with slopes cannot be put in a line. So the order tools live here, on plain floats only. `EPSILON` is the [machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon). `MANTISSA_DIGITS` tells how many binary digits of the [significand](https://en.wikipedia.org/wiki/Significand) the type holds. The `is_sign_negative` test reads the sign bit, so it is also true for negative zero and for a NaN with a sign. `min` and `max` do not skip a NaN: when the comparison is false, they give the second input.

**How it fits:** it builds on [`Scalar`](#scalar). Together with [`Real`](#real) it makes [`Float`](#float). Use `BaseFloat` in generic code that must compare numbers, such as a clamp.

```rust
use ricemath_core::BaseFloat;

fn clamp01<T: BaseFloat>(x: T) -> T {
    x.max(T::ZERO).min(T::ONE)
}
assert_eq!(clamp01(1.5_f64), 1.0);
assert_eq!(clamp01(-2.0_f32), 0.0);
assert!(f64::NAN.is_nan());
```

### `Real`

**In plain words:** a marker for number types that are never more precise than `f64`. Write a function with this bound when it must accept `f32`, `f64` and dual numbers.

**Inputs:** `f32`, `f64`, `Dual<f32, N>` and `Dual<f64, N>` have it. A `BaseFloat` alone does not promise it.

**Result:** no value. It is a bound only.

**It fails when:** never. There are no errors and no panics.

**Method:** the trait has no methods. It is a promise about the type.

**More detail:** the promise is that the base type of the number is never more precise than [`f64`](https://en.wikipedia.org/wiki/Double-precision_floating-point_format). So a function can do its inner work in `f64` and round once at the end. A future type with more digits can join `Scalar` and `BaseFloat`, but never `Real`. This keeps each function written against `Real` the same for good.

**How it fits:** it builds on [`Scalar`](#scalar). [`Float`](#float) adds it to [`BaseFloat`](#basefloat). Choose `Real` when a [`Dual`](#dual) must be allowed, and `Float` when it must not.

```rust
use ricemath_core::{Dual, Real};

fn square<T: Real>(x: T) -> T {
    x * x
}
assert_eq!(square(3.0_f64), 9.0);
assert_eq!(square(Dual::new(3.0_f64, [1.0])).parts(), &[6.0]);
```

### `Float`

**In plain words:** a marker for `f32` and `f64` only. This set never grows. Use it when a function cannot work with dual numbers.

**Inputs:**

- It adds `to_f64`, `from_usize`, `mul_add`, `ln_gamma`, `frexp`, `ldexp`, `next_up`, `next_down`, `to_bits_u64` and `from_bits_u64`.
- `from_usize` rounds to the precision of the target type.
- A `Dual` is never a `Float`. The compiler rejects it.

**Result:** a value of the same type, or the type named by the method.

**It fails when:** never. There are no errors and no panics.

**Method:** `mul_add`, `ln_gamma`, `frexp`, `ldexp`, `next_up` and `next_down` call `libm`. `from_usize` rounds by code, ties to even.

**More detail:** these are the tools for the inside of a float. `mul_add` is a [fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation#Fused_multiply%E2%80%93add) with one rounding. `ln_gamma` is the natural logarithm of the absolute value of the [gamma function](https://en.wikipedia.org/wiki/Gamma_function). `frexp` splits a value into a significand and a power of two, and `ldexp` multiplies by a power of two. `next_up` and `next_down` step to the next representable float. `to_bits_u64` gives the raw bits, zero-extended for `f32`, and `from_bits_u64` reverses it; `f32` uses the low 32 bits. `to_f64` is exact.

**How it fits:** it is [`BaseFloat`](#basefloat) plus [`Real`](#real), so it also has everything in [`Scalar`](#scalar). A [`Dual`](#dual) has no bits and no exponent of its own, which is why it is not a `Float`.

```rust
use ricemath_core::Float;

fn bits<T: Float>(x: T) -> u64 {
    x.to_bits_u64()
}
assert_eq!(bits(1.0_f64), 1.0_f64.to_bits());
assert_eq!(<f32 as Float>::from_usize(3), 3.0);
assert_eq!(2.0_f32.to_f64(), 2.0_f64);
```

## Dual numbers

### `Dual`

**In plain words:** the type `Dual<T, N>`: a value and `N` first derivatives (slopes) in one `Copy` type. `T` is `f32` or `f64`. `N` is the number of independent variables.

**Inputs:** it has `+ - * /` and negation, and all `Scalar` functions. It has no order. It does not allocate.

**Result:** each operation gives a new `Dual` with the value and the slopes of the answer.

**It fails when:** never. There are no errors and no panics.

**Method:** forward-mode [automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) with [dual numbers](https://en.wikipedia.org/wiki/Dual_number).

**More detail:** think of a dual number as a pair: the value of a quantity and how fast it changes with each of `N` inputs. Every operation updates both parts by the [chain rule](https://en.wikipedia.org/wiki/Chain_rule). For a product, the new slope is `a.slope * b.value + b.slope * a.value`. The result is exact in the sense of the formulas, with no step size and no [finite-difference](https://en.wikipedia.org/wiki/Finite_difference) error. The cost grows with `N`, because each slope is one more number to update. A slope that is zero stays zero without a multiplication, so a constant stays a constant. The type is `Copy`, lives on the stack, and the crate never allocates.

**How it fits:** build a dual with [`Dual::variable`](#dualvariable), [`Dual::constant`](#dualconstant) or [`Dual::new`](#dualnew). Read it with [`Dual::value`](#dualvalue) and [`Dual::parts`](#dualparts). It has [`Scalar`](#scalar) and [`Real`](#real), and does not have [`BaseFloat`](#basefloat) or [`Float`](#float).

```rust
use ricemath_core::{Dual, Scalar};

// f(x, y) = x * y, at x = 2 and y = 5.
let x = Dual::<f64, 2>::variable(2.0, 0).unwrap();
let y = Dual::<f64, 2>::variable(5.0, 1).unwrap();
let f = x * y;
assert_eq!(f.value(), 10.0);
assert_eq!(f.parts(), &[5.0, 2.0]); // df/dx = y, df/dy = x
```

### `Dual::new`

**In plain words:** build a dual number from a value and its slopes.

**Inputs:** give one part for each variable.

**Result:** the dual number.

**It fails when:** never. There are no errors and no panics.

**Method:** it stores the value and the array of slopes as they are.

**More detail:** use `new` when you already know the slopes, for example when a previous step gave them. The slopes are the [partial derivatives](https://en.wikipedia.org/wiki/Partial_derivative) with respect to your `N` inputs, in the order you pass them. Passing `[1.0]` for a single input means "differentiate with respect to this number". The function is `const`.

**How it fits:** for a clean start, [`Dual::variable`](#dualvariable) and [`Dual::constant`](#dualconstant) are easier. Read the parts back with [`Dual::value`](#dualvalue) and [`Dual::parts`](#dualparts).

```rust
use ricemath_core::Dual;
let d = Dual::new(2.0_f64, [3.0]);
assert_eq!(d.value(), 2.0);
assert_eq!(d.parts(), &[3.0]);
```

**Sources:** Method: docs/methods/dual.md#constructors. This repository defines it; no outside source is used.

### `Dual::constant`

**In plain words:** lift a plain number into a dual calculation. All slopes are zero.

**Inputs:** any value of `T`.

**Result:** a dual number with zero slopes.

**It fails when:** never. There are no errors and no panics.

**Method:** it calls `new` with an array of zeros.

**More detail:** a number that does not change with any input has slope zero for every input. Mix it with variables in a formula, as in `x * Dual::constant(3.0)`. The slopes of the result stay right. The zero slopes are also "inactive" slopes: the crate does not multiply them, so they stay exactly zero.

**How it fits:** it is the partner of [`Dual::variable`](#dualvariable), which gives one slope the value one. [`Dual::new`](#dualnew) sets all slopes by hand.

```rust
use ricemath_core::Dual;
assert_eq!(Dual::<f32, 2>::constant(2.0).parts(), &[0.0, 0.0]);
```

**Sources:** Method: docs/methods/dual.md#constructors. This repository defines it; no outside source is used.

### `Dual::variable`

**In plain words:** make a variable. One slope is one, and the other slopes are zero.

**Inputs:** `index` must be in `0..N`. When `N` is zero, no index is valid.

**Result:** `Some(dual)`, or `None` for a bad index.

**It fails when:** `index` is not less than `N`. It returns `None`. It never panics.

**Method:** it makes a constant and sets slope number `index` to one.

**More detail:** the slope of a variable with respect to itself is one, and with respect to every other input it is zero. This is the "seed" of [automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). If you make `x` with index 0 and `y` with index 1, the first slope of the final result is its partial derivative with respect to `x`, and the second is the one with respect to `y`. Use a different index for each input.

**How it fits:** use one `variable` for each input and [`Dual::constant`](#dualconstant) for fixed numbers. After the formula, read the answers with [`Dual::parts`](#dualparts).

```rust
use ricemath_core::Dual;
assert_eq!(Dual::<f64, 1>::variable(2.0, 0), Some(Dual::new(2.0, [1.0])));
assert_eq!(Dual::<f64, 1>::variable(2.0, 1), None);
```

**Sources:** Method: docs/methods/dual.md#constructors. This repository defines it; no outside source is used.

### `Dual::parts`

**In plain words:** read the slopes.

**Inputs:** none. The order is the order of the seeds.

**Result:** a borrowed array of `N` slopes.

**It fails when:** never. There are no errors and no panics.

**Method:** it returns a reference to the stored array.

**More detail:** the array holds one [partial derivative](https://en.wikipedia.org/wiki/Partial_derivative) for each input. Entry `i` is the slope with respect to the variable that you made with index `i`. A NaN entry means the derivative is not defined at this point. A zero entry can mean that the result does not depend on that input.

**How it fits:** the plain value is in [`Dual::value`](#dualvalue). The inputs come from [`Dual::variable`](#dualvariable).

```rust
use ricemath_core::Dual;
assert_eq!(Dual::new(1.0_f64, [2.0]).parts(), &[2.0]);
```

**Sources:** Method: docs/methods/dual.md#accessors. This repository defines it; no outside source is used.

### `Dual::value`

**In plain words:** read the plain value, without the slopes.

**Inputs:** none.

**Result:** the value.

**It fails when:** never. There are no errors and no panics.

**Method:** it returns the stored value.

**More detail:** the value of a dual calculation has the same bits as the same calculation on plain floats. The slopes never change it. So you can switch a function from `f64` to `Dual<f64, N>` and the value stays the same.

**How it fits:** it pairs with [`Dual::parts`](#dualparts). The same name is also a method of [`Scalar`](#scalar), where it gives the plain float inside any number type.

```rust
use ricemath_core::Dual;
assert_eq!(Dual::<f64, 0>::constant(2.0).value(), 2.0);
```

**Sources:** Method: docs/methods/dual.md#accessors. This repository defines it; no outside source is used.

### `Dual::chain`

**In plain words:** apply the chain rule for a function of one number. You give the value of the function and its derivative. Use it to add a function that this crate does not have.

**Inputs:** `derivative` is the derivative of the function at the old value. Each slope is multiplied by it. Inactive slopes stay zero.

**Result:** a dual number with the new value.

**It fails when:** never. There are no errors and no panics.

**Method:** each slope is multiplied by the derivative, and the value is replaced.

**More detail:** let `g` be a function of a dual number `x`. The [chain rule](https://en.wikipedia.org/wiki/Chain_rule) says that the new slope is `g'(x)` times the old slope. You supply `g(x)` as `value` and `g'(x)` as `derivative`. The crate does the multiplication for each of the `N` slopes. A slope that is exactly zero stays zero, even if `derivative` is NaN or infinite.

**How it fits:** [`Dual::chain2`](#dualchain2) does the same for two inputs. The functions of [`Scalar`](#scalar) on a [`Dual`](#dual) are built on this rule.

```rust
use ricemath_core::Dual;
// f(x) = x * x at x = 2: value 4, derivative 4.
let d = Dual::new(2.0_f64, [1.0]).chain(4.0, 4.0);
assert_eq!(d.value(), 4.0);
assert_eq!(d.parts(), &[4.0]);
```

**Sources:** Method: docs/methods/dual.md#chain-rule-for-one-input. This repository derives it; no outside source is used.

### `Dual::chain2`

**In plain words:** the same for a function of two numbers.

**Inputs:** `left` and `right` are the partial derivatives for `self` and `other`. Both numbers must have the same `N`.

**Result:** a dual number with the new value.

**It fails when:** never. There are no errors and no panics.

**Method:** each new slope is `left` times the slope of `self` plus `right` times the slope of `other`.

**More detail:** for a function `h(a, b)`, the new slope with respect to an input is `∂h/∂a` times the slope of `a`, plus `∂h/∂b` times the slope of `b`. This is the [chain rule](https://en.wikipedia.org/wiki/Chain_rule) for two arguments. You supply the value of `h` and both [partial derivatives](https://en.wikipedia.org/wiki/Partial_derivative). The operators `+ - * /` of `Dual` use this function. For a product, `left` is the value of `b` and `right` is the value of `a`. When one of the two slopes is zero, its term is skipped.

**How it fits:** it is the two-input form of [`Dual::chain`](#dualchain). The functions `atan2`, `hypot` and `powf` of [`Scalar`](#scalar) use it on a [`Dual`](#dual).

```rust
use ricemath_core::Dual;
// f(a, b) = a + b, with a = b = 2 and both seeded.
let a = Dual::new(2.0_f64, [1.0]);
let d = a.chain2(a, 4.0, 1.0, 1.0);
assert_eq!(d.value(), 4.0);
assert_eq!(d.parts(), &[2.0]);
```

<!-- user-page -->

**Sources:** Method: docs/methods/dual.md#chain-rule-for-two-inputs. This repository derives it; no outside source is used.

### `Measured`

A number with its standard deviation (the size of its uncertainty). Use `Measured::new(value, std_dev)` for `f32` or `f64`. It returns an error when `std_dev` is negative, infinite or NaN. The value is not checked here: the function that receives it checks the range. `Measured::exact(value)` sets the deviation to 0. Read the parts with `value()` and `std_dev()`. `Measured::from_fraction(f)` takes an exact `Fraction` and returns `None` when `to_float` gives `None`; its deviation is 0. A deviation of 0 means "no measurement uncertainty", not an exact match: the value can differ from the fraction by one rounding, for example 1/3.

The module `ricemath_core::measured` also holds `Uncertain` (an output with a deviation and an optional warning), `Unavailable` (why an output is missing), `Field` (one output of a function with more outputs) and `UncertainError`. There is no plain-error variant: a library keeps its own plain error type. A library may re-export these types later in place of its local type. `Measured` has the C layout of `rm_measured`: value first, then deviation. `WarningKind` has `NearLimit` (text `near_limit: <input>`) and `OutsideCalibration` (an input is outside the range of the data behind a formula; text `outside_calibration: <input>`). `Measured::exact`, `value` and `std_dev` are `const fn`. `Measured::new`, `exact` and `from_fraction` are bounded by the sealed trait `measured::MeasuredFloat` (f32 and f64; method names start with `measured_`), which `Float` has as a supertrait, so a library trait can add it as a supertrait with no ambiguous name. The error is `UncertainError`; a library makes its own error from it with `From` (see the rustdoc of `UncertainError`).

```rust
use ricemath_core::measured::Measured;
let m = Measured::new(1.5_f64, 0.25).unwrap();
assert_eq!(m.value(), 1.5);
assert_eq!(m.std_dev(), 0.25);
assert!(Measured::new(1.0_f64, -1.0).is_err());
```

<!-- user-page -->

### `Fraction`

An exact fraction of two integers, for example `3/2`. It is always reduced (`6/-4` is stored as `-3/2`), the denominator is above 0 and zero is `0/1`. Use `Fraction::new(num, den)`; read the parts with `numer()` and `denom()`. The numerator and the denominator are `i128` values, so a library can hand a fraction to another library without a copy of the type.

There are no `+` and `*` operators, because an overflow must stay visible. `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_neg`, `recip` and `checked_powi` give an exact result, or `None`. `None` means that the reduced result does not fit in the integers, or that you divide by 0 (`new` also gives `None` for a denominator of 0). It never means a rounded or a wrapped value. Common factors are cancelled first, so a product such as `(MAX/3) * (3/MAX)` works. The order of two fractions is always correct.

`to_float::<f32>()` and `to_float::<f64>()` round one time, to the nearest float, and give `None` below the smallest normal number or above the largest finite number. `from_float_exact(x)` gives the exact value of a finite float when it fits, else `None`. A function such as `sqrt` or `ln` has no exact fraction result in general, so it has no function for `Fraction`: convert with `to_float`, call the function, and keep the float.

```rust
use ricemath_core::Fraction;
let x = Fraction::new(6, -4).unwrap();
assert_eq!((x.numer(), x.denom()), (-3, 2));
let y = x.checked_mul(Fraction::new(2, 3).unwrap()).unwrap();
assert_eq!(y, Fraction::from_int(-1));
assert!(Fraction::new(1, 0).is_none());
assert_eq!(x.to_float::<f64>(), Some(-1.5));
```

<!-- user-page -->

### `RunningSummary`

The summary of a bulk call, in module `ricemath_core::bulk`. `push(row, value)` adds one value; `push_f32(row, value)` widens an `f32` first (exact); `push_failed()` counts a row with no value. A value that is not finite counts as failed and changes nothing else. Read `count()`, `failed()`, `mean()`, `variance()` (sample variance, divisor `n - 1`), `std_dev()`, `min()` and `max()`. `min()` and `max()` give `(row, value)`; the first row wins a tie. `merge(&other)` joins two parts and `reset()` empties the summary. The mean and the variance are `None` when there is no value, and the variance is `None` for one value.

Rows pushed in order give the same bits whatever the size of the chunks. After a `merge` the count, the failed count, the smallest and the largest value are equal to one pass, but the last bits of the mean and the variance can differ.

Sources: Welford (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (update of one value); Chan, Golub and LeVeque (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115 (merge of two parts). Locator: missing; read: none. The formulas are derived in the source comment of `RunningSummary`.

```rust
use ricemath_core::bulk::RunningSummary;
let mut s = RunningSummary::new();
s.push(0, 1.0);
s.push(1, 2.0);
s.push_failed();
s.push(2, 3.0);
assert_eq!((s.count(), s.failed()), (3, 1));
assert_eq!(s.mean(), Some(2.0));
assert_eq!(s.std_dev(), Some(1.0));
assert_eq!(s.max(), Some((2, 3.0)));
```

<!-- user-page -->

### `LimitCount`

The rows on each side of a limit: `below` (value below the limit) and `at_or_above`. `LimitCount::new(limit)`, `push(value)` and `merge(&other)`. A value that is not finite is not counted. `merge` returns `LimitMismatch` when the limits are different.

Sources: plain counting; no cited method.

```rust
use ricemath_core::bulk::LimitCount;
let mut c = LimitCount::new(1.0);
c.push(0.5);
c.push(1.0);
assert_eq!((c.below, c.at_or_above), (1, 1));
```

<!-- user-page -->

### `Histogram`

Equal bins from `low` (included) to `high` (excluded), with the counts in a slice of the caller, plus `below()` and `above()`. `Histogram::new(low, high, &mut counts)`, `push(value)`, `merge(&other)` (it refuses other edges or another bin count), `counts()` and `bins()`. `quantile_bounds(q)` gives the two edges of the bin that holds the quantile (the value of rank `max(1, ceil(q * total))`), not one number that looks exact. It gives `None` when `q` is outside 0 to 1, when there is no row, or when the quantile is below or above the bins.

Sources: plain counting; no cited method.

```rust
use ricemath_core::bulk::Histogram;
let mut bins = [0_u64; 4];
let mut h = Histogram::new(0.0, 4.0, &mut bins).unwrap();
for x in [0.5, 1.5, 2.5] {
    h.push(x);
}
assert_eq!(h.quantile_bounds(0.5), Some((1.0, 2.0)));
```

<!-- user-page -->

### `BulkStatistics`

The options of one bulk call. Every part is optional and `BulkStatistics::default()` has none: `summary` (one `RunningSummary`), `limits` (a slice of `LimitCount`), `histogram` and `groups` (`Groups`: a group number for each row, and one `RunningSummary` for each group). `check()` finds a group number outside the slice before the calculation starts. `record(row, Option<f64>)` fills every part that is present; `None` and a value that is not finite are failed rows. With no part, `record` stores nothing and never fails. It returns `RowOutOfRange` or `GroupOutOfRange` for a bad group lookup, and then records nothing. `BulkError` is the error type of this module.

Sources: no cited method; the parts are described above.

```rust
use ricemath_core::bulk::{BulkStatistics, RunningSummary};
let mut s = RunningSummary::new();
let mut stats = BulkStatistics { summary: Some(&mut s), ..Default::default() };
stats.record(0, Some(2.0)).unwrap();
stats.record(1, None).unwrap();
assert_eq!((s.count(), s.failed()), (1, 1));
```
