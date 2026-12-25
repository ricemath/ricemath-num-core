//! A small model of a library that uses `Measured` with its own private `Float` trait.

use ricemath_core::measured::{Measured, MeasuredFloat, UncertainError, Warning, WarningKind};

trait Float: MeasuredFloat {
    fn sqrt(self) -> Self;
    fn to_f64(self) -> f64;
    fn from_f64(x: f64) -> Self;
}
impl Float for f64 {
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    fn to_f64(self) -> f64 {
        self
    }
    fn from_f64(x: f64) -> Self {
        x
    }
}
impl Float for f32 {
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    fn from_f64(x: f64) -> Self {
        <f32 as ricemath_core::Scalar>::from_f64(x)
    }
}

#[derive(Debug, PartialEq)]
enum LibError {
    Plain,
    Uncertain(UncertainError),
}
impl From<UncertainError> for LibError {
    fn from(e: UncertainError) -> Self {
        Self::Uncertain(e)
    }
}

const ONE: Measured<f64> = Measured::exact(1.0_f64);
const ONE_VALUE: f64 = ONE.value();
const ONE_SD: f64 = ONE.std_dev();

fn root_u<T: Float>(x: Measured<T>) -> Result<Measured<T>, LibError> {
    if x.value().to_f64() < 0.0 {
        return Err(LibError::Plain);
    }
    let r = x.value().sqrt();
    let sd = T::from_f64(x.std_dev().to_f64() / 2.0);
    let _ = Measured::exact(r);
    Ok(Measured::new(r, sd)?)
}

#[test]
fn generic_library_function_builds_and_runs() {
    let r = root_u(Measured::new(4.0_f64, 0.5).unwrap()).unwrap();
    assert_eq!(r.value(), 2.0);
    assert_eq!(r.std_dev(), 0.25);
    let r32 = root_u(Measured::exact(9.0_f32)).unwrap();
    assert_eq!(r32.value(), 3.0);
}

#[test]
fn library_errors_convert_with_from() {
    assert_eq!(root_u(Measured::exact(-1.0_f64)), Err(LibError::Plain));
    assert!(matches!(
        Measured::new(1.0_f64, f64::NAN).map_err(LibError::from),
        Err(LibError::Uncertain(UncertainError::BadStdDev { .. }))
    ));
}

#[test]
fn const_exact_works() {
    assert_eq!(ONE_VALUE.to_bits(), 1.0_f64.to_bits());
    assert_eq!(ONE_SD.to_bits(), 0);
}

#[test]
fn outside_calibration_text() {
    let w = Warning {
        kind: WarningKind::OutsideCalibration,
        input: "x",
    };
    assert_eq!(format!("{w}"), "outside_calibration: x");
    let n = Warning {
        kind: WarningKind::NearLimit,
        input: "x",
    };
    assert_eq!(format!("{n}"), "near_limit: x");
}
