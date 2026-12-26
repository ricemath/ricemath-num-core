# Methods of the measured number (src/measured.rs)

A `Measured<T>` holds a `value` and a standard deviation `std_dev`, both of the float type `T` (`f32` or
`f64`). No outside source is used; the rules are definitions of this crate.

## Constructors

`Measured::new(value, std_dev)` stores both numbers when `std_dev` is finite and `std_dev >= 0.0`
(zero is allowed; `-0.0` compares equal to zero and is allowed). Otherwise it returns
`UncertainError::BadStdDev`. The value is not checked: it may be any float. No rounding is done.
`Measured::exact(value)` stores `value` with the standard deviation `0.0`. It cannot fail.
`Measured::from_fraction(f)` converts the fraction with `Fraction::to_float` (see
`docs/methods/fraction.md#conversion-to-a-float`) and gives standard deviation `0.0`; it returns `None`
when the fraction is outside the normal range of `T`.

`Measured::constant(value, std_dev)` is the same as `new` for `f32` and `f64`, and it can be
called in a `const` item. A bad `std_dev` panics. In a `const` item this panic is a build error (Rust only).
Use `new` for numbers that come at run time.

## Accessors

`Measured::value` and `Measured::std_dev` return the stored numbers unchanged. They compute nothing.
