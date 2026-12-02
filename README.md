# ricemath-core (working name)

Shared sealed number traits for `f32` and `f64`, and a small `Copy` dual number for exact first
derivatives. `no_std`, no allocation, one dependency (`libm`), bit-identical results on every platform
with the same `libm` version and feature configuration. See the compatibility notes for NaNs.

**Status: 0.1.0, not published.** Using crates import an approved copy through the factory.

## A dual derivative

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

The seed part `[1.0]` means differentiation with respect to `x`. The result holds both
`x * x` and its first derivative. See [compatibility](docs/compatibility.md) for precision,
trait bounds, offline package checks and platform checks.

## Licence

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT licence ([LICENSE-MIT](LICENSE-MIT))

at your option.
