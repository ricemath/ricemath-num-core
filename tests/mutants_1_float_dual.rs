//! Tests that kill the mutants the other tests missed in src/float.rs and src/dual.rs.
//! Expected values are exact powers of two plus small integers, so each one is exact.
use ricemath_core::{Dual, Float, Scalar};

fn two_pow_f32(e: i32) -> f32 {
    2.0_f32.powi(e)
}
fn two_pow_f64(e: i32) -> f64 {
    2.0_f64.powi(e)
}
fn bits32(n: u64, expected: f32) {
    let x = usize::try_from(n).expect("index fits in usize");
    assert_eq!(
        <f32 as Float>::from_usize(x).to_bits(),
        expected.to_bits(),
        "f32::from_usize({n})"
    );
}
fn bits64(n: u64, expected: f64) {
    let x = usize::try_from(n).expect("index fits in usize");
    assert_eq!(
        <f64 as Float>::from_usize(x).to_bits(),
        expected.to_bits(),
        "f64::from_usize({n})"
    );
}

#[test]
fn from_usize_f32_tie_with_even_significand_stays() {
    // 2^24 + 1: one bit dropped, tail equals half, significand even: round down.
    bits32((1 << 24) + 1, two_pow_f32(24));
}
#[test]
fn from_usize_f32_tie_with_odd_significand_rounds_up() {
    // 2^24 + 3: tail equals half, significand odd: round up to 2^24 + 4.
    bits32((1 << 24) + 3, two_pow_f32(24) + 4.0);
}
#[test]
fn from_usize_f32_exact_values_with_dropped_zero_bits_stay() {
    // 2^24 and 2^25: the dropped bits are zero, so the value is exact.
    bits32(1 << 24, two_pow_f32(24));
    bits32(1 << 25, two_pow_f32(25));
}
#[test]
fn from_usize_f32_tail_below_half_rounds_down() {
    // Two bits dropped, half is 2. Tail 1 with even and with odd significand: round down.
    bits32((1 << 25) + 1, two_pow_f32(25));
    bits32((1 << 25) + 5, two_pow_f32(25) + 4.0);
}
#[test]
fn from_usize_f32_tail_above_and_at_half_with_two_dropped_bits() {
    // Tail 3 above half 2: round up. Tail 2 at half, even significand: round down.
    bits32((1 << 25) + 3, two_pow_f32(25) + 4.0);
    bits32((1 << 25) + 2, two_pow_f32(25));
    // Tail 2 at half, odd significand: round up.
    bits32((1 << 25) + 6, two_pow_f32(25) + 8.0);
}
#[test]
fn from_usize_f64_rounds_to_nearest_even() {
    bits64((1 << 53) + 1, two_pow_f64(53));
    bits64((1 << 53) + 3, two_pow_f64(53) + 4.0);
    bits64(1 << 54, two_pow_f64(54));
    bits64((1 << 54) + 1, two_pow_f64(54));
    bits64((1 << 54) + 5, two_pow_f64(54) + 4.0);
    bits64((1 << 54) + 2, two_pow_f64(54));
    bits64((1 << 54) + 6, two_pow_f64(54) + 8.0);
}
#[test]
fn from_usize_small_values_are_exact() {
    bits32(0, 0.0);
    bits32(255, 255.0);
    bits32(256, 256.0);
    bits64(65_537, 65_537.0);
}

#[test]
fn scalar_value_returns_the_value_of_the_dual() {
    let d = Dual::<f64, 1>::new(3.0, [5.0]);
    assert_eq!(Scalar::value(d).to_bits(), 3.0_f64.to_bits());
    let e = Dual::<f32, 2>::new(-1.5, [0.0, 2.0]);
    assert_eq!(Scalar::value(e).to_bits(), (-1.5_f32).to_bits());
}

#[test]
fn powf_exponent_derivative_at_zero_base_is_nan() {
    // d/dy 0^y = 0^y * ln 0 is not defined at a zero base, for each exponent.
    for y in [-1.0, 0.0, 2.0] {
        let x = Dual::<f64, 1>::constant(0.0);
        let y = Dual::<f64, 1>::variable(y, 0).expect("index 0 is valid");
        let r = x.powf(y);
        assert!(
            r.parts()[0].is_nan(),
            "d/dy 0^{} = {}",
            y.value(),
            r.parts()[0]
        );
    }
}
#[test]
fn powf_exponent_derivative_at_positive_base_is_finite() {
    // d/dy 1^y = 1^y * ln 1 = 0.
    let x = Dual::<f64, 1>::constant(1.0);
    let y = Dual::<f64, 1>::variable(2.0, 0).expect("index 0 is valid");
    assert_eq!(x.powf(y).parts()[0].to_bits(), 0.0_f64.to_bits());
}
