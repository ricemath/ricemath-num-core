# ricemath-core

This crate gives shared sealed number traits for `f32` and `f64`. It also gives a small `Copy` dual
number. A dual number calculates a value and its exact first derivatives in one pass. Use it when you
write numeric code that must work with plain floats and with derivatives. Each float result has the bits
of a direct `libm` call or a stated expression.

- `no_std`, always.
- No allocation.
- One dependency: `libm`.
- `f32` and `f64`, and the dual number `Dual<T, N>` over them.
- Bit-identical results on every platform with the same `libm` version and feature configuration.
  See the compatibility notes for NaNs.

## Install

```sh
cargo add ricemath-core
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-core = "0.1"
```

## Example

```rust
use ricemath_core::{Dual, Scalar};
fn dual_derivative_example() {
    let x = Dual::new(3.0_f32, [1.0]);
    let square = x * x;
    assert_eq!(square.value(), 9.0);
    assert_eq!(square.parts(), &[6.0]);
}
dual_derivative_example();
```

The seed part `[1.0]` means differentiation with respect to `x`. The result holds the value of
`x * x` and its first derivative.

## What you can calculate

- [Compatibility](docs/compatibility.md): precision, trait bounds, offline package checks and platform
  checks.

## Citations and licence

[PROVENANCE.md](PROVENANCE.md) lists the sources of the code and of the test data.

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT licence ([LICENSE-MIT](LICENSE-MIT))

at your option.
