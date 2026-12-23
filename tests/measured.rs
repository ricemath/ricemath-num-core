use core::mem::{align_of, offset_of, size_of};
use ricemath_core::measured::*;

// Display needs an allocator-free sink; tests use std.
extern crate std;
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
    let w = Warning { kind: WarningKind::NearLimit, input: "t" };
    assert_eq!(w.to_string(), "near_limit: t");
    let u = Uncertain { value: 1.0, std_dev: 0.5, warning: None };
    assert_eq!(u.to_string(), "1 +/- 0.5");
    let u = Uncertain { warning: Some(w), ..u };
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
    assert_eq!(UncertainError::Unavailable(un).to_string(), "unavailable: dry");
}

#[test]
fn measured_layout_is_c_struct() {
    assert_eq!(size_of::<Measured<f64>>(), 16);
    assert_eq!(offset_of!(Measured<f64>, value), 0);
    assert_eq!(offset_of!(Measured<f64>, std_dev), 8);
    assert_eq!(size_of::<Measured<f32>>(), 8);
    assert_eq!(offset_of!(Measured<f32>, std_dev), 4);
    assert_eq!(align_of::<Measured<f64>>(), 8);
}
