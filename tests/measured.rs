//! Tests of the measured module: names, texts and layout.
use core::mem::{align_of, size_of};
use ricemath_core::measured::*;

use std::string::ToString;

#[test]
fn measured_types_equal_the_list() {
    let m = Measured::new(1.5_f64, 0.25).unwrap();
    assert_eq!((m.value(), m.std_dev()), (1.5, 0.25));
    assert_eq!(Measured::exact(2.0_f32).std_dev(), 0.0);
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Measured::new(1.0, bad),
            Err(UncertainError::BadStdDev { input: "" })
        );
    }
    assert!(Measured::new(f64::NAN, 1.0).is_ok());
    let w = Warning {
        kind: WarningKind::NearLimit,
        input: "t",
    };
    assert_eq!(w.to_string(), "near_limit: t");
    let u = Uncertain {
        value: 1.0,
        std_dev: 0.5,
        warning: None,
    };
    assert_eq!(u.to_string(), "1 +/- 0.5");
    let u = Uncertain {
        warning: Some(w),
        ..u
    };
    assert_eq!(u.to_string(), "1 +/- 0.5 (warning: near_limit: t)");
    let un = Unavailable { reason: "dry" };
    assert_eq!(un.to_string(), "unavailable: dry");
    let f: Field<f64> = Err(un);
    assert!(f.is_err());
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "x" }.to_string(),
        "std_dev of input `x` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation { reason: "is bad" }.to_string(),
        "correlation matrix is bad"
    );
    assert_eq!(
        UncertainError::Unavailable(un).to_string(),
        "unavailable: dry"
    );
}

#[test]
fn measured_layout_is_c_struct() {
    assert_eq!(size_of::<Measured<f64>>(), 16);
    assert_eq!(align_of::<Measured<f64>>(), 8);
    assert_eq!(size_of::<Measured<f32>>(), 8);
    // Offsets: the first field is at 0 and the second at the size of one number.
    let m = Measured::new(1.0_f64, 2.0).unwrap();
    // SAFETY: a repr(C) struct of two equal floats has the layout of [float; 2].
    let raw: [f64; 2] = unsafe { core::mem::transmute(m) };
    assert_eq!(raw, [1.0, 2.0]);
    let m = Measured::new(1.0_f32, 2.0).unwrap();
    // SAFETY: a repr(C) struct of two equal floats has the layout of [float; 2].
    let raw: [f32; 2] = unsafe { core::mem::transmute(m) };
    assert_eq!(raw, [1.0, 2.0]);
}

#[test]
fn from_fraction_one_third_is_one_rounding() {
    use ricemath_core::Fraction;
    let third = Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn from_fraction_range_edges_for_f32() {
    use ricemath_core::Fraction;
    // A Fraction has an i128 numerator, so its magnitude stays below f32::MAX: no fraction is
    // above the largest finite f32. The edges that can fail are underflow and the largest value.
    let big = Fraction::new(i128::MAX, 1).unwrap();
    assert!(Measured::<f32>::from_fraction(big).is_some());
    let tiny = Fraction::new(1, i128::MAX).unwrap();
    assert_eq!(Measured::<f32>::from_fraction(tiny), None);
}
