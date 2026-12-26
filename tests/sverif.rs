//! SVERIF-2 checks: fresh oracle points, upstream (`libm`) bits, edges and properties.
//!
//! The points come from `tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py` (mpmath at 50 digits). No reference value is typed here.

use ricemath_core::{Float, Fraction, Scalar};

/// Allowed distance from the oracle for `f64`, in ulp. `libm` states errors below 4 ulp for
/// these functions away from their poles.
const F64_ULP: u64 = 4;
/// Allowed distance from the oracle for `f32`, in ulp of `f32`.
const F32_ULP: u64 = 4;
/// Near a pole of `tan` the input rounding dominates; the oracle uses the rounded input, so the
/// plain bound still holds.
const TSV: &str = include_str!("sverif/generated/fresh_points.tsv");

fn ordered64(x: f64) -> i64 {
    let b = x.to_bits() as i64;
    if b < 0 { i64::MIN - b } else { b }
}

fn ordered32(x: f32) -> i64 {
    let b = i64::from(x.to_bits() as i32);
    if b < 0 { i64::from(i32::MIN) - b } else { b }
}

fn ulp64(a: f64, b: f64) -> u64 {
    ordered64(a).abs_diff(ordered64(b))
}

fn ulp32(a: f32, b: f32) -> u64 {
    ordered32(a).abs_diff(ordered32(b))
}

macro_rules! unary {
    ($t:ty, $name:expr, $x:expr) => {{
        let x: $t = $x;
        match $name {
            "abs" => Scalar::abs(x),
            "sqrt" => Scalar::sqrt(x),
            "cbrt" => Scalar::cbrt(x),
            "exp" => Scalar::exp(x),
            "exp_m1" => Scalar::exp_m1(x),
            "ln" => Scalar::ln(x),
            "ln_1p" => Scalar::ln_1p(x),
            "log2" => Scalar::log2(x),
            "log10" => Scalar::log10(x),
            "sin" => Scalar::sin(x),
            "cos" => Scalar::cos(x),
            "tan" => Scalar::tan(x),
            "asin" => Scalar::asin(x),
            "acos" => Scalar::acos(x),
            "atan" => Scalar::atan(x),
            "sinh" => Scalar::sinh(x),
            "cosh" => Scalar::cosh(x),
            "tanh" => Scalar::tanh(x),
            "asinh" => Scalar::asinh(x),
            "acosh" => Scalar::acosh(x),
            "atanh" => Scalar::atanh(x),
            "erf" => Scalar::erf(x),
            "erfc" => Scalar::erfc(x),
            other => panic!("unknown unary {other}"),
        }
    }};
}

fn crate64(name: &str, x: f64, y: Option<f64>) -> f64 {
    match (name, y) {
        ("atan2", Some(y)) => Scalar::atan2(x, y),
        ("hypot", Some(y)) => Scalar::hypot(x, y),
        ("powf", Some(y)) => Scalar::powf(x, y),
        _ => unary!(f64, name, x),
    }
}

fn crate32(name: &str, x: f32, y: Option<f32>) -> f32 {
    match (name, y) {
        ("atan2", Some(y)) => Scalar::atan2(x, y),
        ("hypot", Some(y)) => Scalar::hypot(x, y),
        ("powf", Some(y)) => Scalar::powf(x, y),
        _ => unary!(f32, name, x),
    }
}

/// The direct `libm` call (route X) for `f64`.
fn libm64(name: &str, x: f64, y: Option<f64>) -> f64 {
    match (name, y) {
        ("atan2", Some(y)) => libm::atan2(x, y),
        ("hypot", Some(y)) => libm::hypot(x, y),
        ("powf", Some(y)) => libm::pow(x, y),
        ("abs", _) => libm::fabs(x),
        ("sqrt", _) => libm::sqrt(x),
        ("cbrt", _) => libm::cbrt(x),
        ("exp", _) => libm::exp(x),
        ("exp_m1", _) => libm::expm1(x),
        ("ln", _) => libm::log(x),
        ("ln_1p", _) => libm::log1p(x),
        ("log2", _) => libm::log2(x),
        ("log10", _) => libm::log10(x),
        ("sin", _) => libm::sin(x),
        ("cos", _) => libm::cos(x),
        ("tan", _) => libm::tan(x),
        ("asin", _) => libm::asin(x),
        ("acos", _) => libm::acos(x),
        ("atan", _) => libm::atan(x),
        ("sinh", _) => libm::sinh(x),
        ("cosh", _) => libm::cosh(x),
        ("tanh", _) => libm::tanh(x),
        ("asinh", _) => libm::asinh(x),
        ("acosh", _) => libm::acosh(x),
        ("atanh", _) => libm::atanh(x),
        ("erf", _) => libm::erf(x),
        ("erfc", _) => libm::erfc(x),
        _ => panic!("unknown function {name}"),
    }
}

/// The direct `libm` single-precision call (route X) for `f32`.
fn libm32(name: &str, x: f32, y: Option<f32>) -> f32 {
    match (name, y) {
        ("atan2", Some(y)) => libm::atan2f(x, y),
        ("hypot", Some(y)) => libm::hypotf(x, y),
        ("powf", Some(y)) => libm::powf(x, y),
        ("abs", _) => libm::fabsf(x),
        ("sqrt", _) => libm::sqrtf(x),
        ("cbrt", _) => libm::cbrtf(x),
        ("exp", _) => libm::expf(x),
        ("exp_m1", _) => libm::expm1f(x),
        ("ln", _) => libm::logf(x),
        ("ln_1p", _) => libm::log1pf(x),
        ("log2", _) => libm::log2f(x),
        ("log10", _) => libm::log10f(x),
        ("sin", _) => libm::sinf(x),
        ("cos", _) => libm::cosf(x),
        ("tan", _) => libm::tanf(x),
        ("asin", _) => libm::asinf(x),
        ("acos", _) => libm::acosf(x),
        ("atan", _) => libm::atanf(x),
        ("sinh", _) => libm::sinhf(x),
        ("cosh", _) => libm::coshf(x),
        ("tanh", _) => libm::tanhf(x),
        ("asinh", _) => libm::asinhf(x),
        ("acosh", _) => libm::acoshf(x),
        ("atanh", _) => libm::atanhf(x),
        ("erf", _) => libm::erff(x),
        ("erfc", _) => libm::erfcf(x),
        _ => panic!("unknown function {name}"),
    }
}

fn rows() -> impl Iterator<Item = Vec<&'static str>> {
    TSV.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| l.split('\t').collect())
}

#[test]
fn header_names_generator_date_and_mpmath() {
    let first = TSV.lines().next().expect("first line");
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py 20"), "{first}");
    assert!(first.contains(" mpmath "), "{first}");
}

#[test]
fn fresh_points_match_the_oracle_within_the_route_tolerance() {
    let mut count = 0;
    for r in rows().filter(|r| r[0] != "fraction_to_float") {
        let y = (r[3] != "-").then(|| r[3]);
        if r[1] == "f64" {
            let (x, v): (f64, f64) = (r[2].parse().unwrap(), r[4].parse().unwrap());
            let got = crate64(r[0], x, y.map(|s| s.parse().unwrap()));
            assert!(ulp64(got, v) <= F64_ULP, "{r:?}: got {got:e}");
        } else {
            let (x, v): (f32, f32) = (r[2].parse().unwrap(), r[4].parse().unwrap());
            let got = crate32(r[0], x, y.map(|s| s.parse().unwrap()));
            assert!(ulp32(got, v) <= F32_ULP, "{r:?}: got {got:e}");
        }
        count += 1;
    }
    assert!(count >= 200, "{count}");
}

#[test]
fn fresh_points_f64_are_the_bits_of_the_direct_libm_call() {
    for r in rows().filter(|r| r[0] != "fraction_to_float" && r[1] == "f64") {
        let x: f64 = r[2].parse().unwrap();
        let y = (r[3] != "-").then(|| r[3].parse::<f64>().unwrap());
        assert_eq!(crate64(r[0], x, y).to_bits(), libm64(r[0], x, y).to_bits(), "{r:?}");
    }
}

#[test]
fn fresh_points_f32_are_libm_f32_or_the_f64_call_rounded_once() {
    for r in rows().filter(|r| r[0] != "fraction_to_float" && r[1] == "f32") {
        let x: f32 = r[2].parse().unwrap();
        let y = (r[3] != "-").then(|| r[3].parse::<f32>().unwrap());
        let got = crate32(r[0], x, y).to_bits();
        let direct = libm32(r[0], x, y).to_bits();
        let wide = libm64(r[0], f64::from(x), y.map(f64::from)) as f32;
        assert!(got == direct || got == wide.to_bits(), "{r:?}");
    }
}

#[test]
fn fresh_fraction_points_are_the_nearest_float() {
    let mut count = 0;
    for r in rows().filter(|r| r[0] == "fraction_to_float") {
        let f = Fraction::new(r[2].parse().unwrap(), r[3].parse().unwrap()).unwrap();
        if r[1] == "f64" {
            let got = f.to_float::<f64>().map(f64::to_bits);
            let want = u64::from_str_radix(r[4], 16).ok();
            assert_eq!(got, want, "{r:?}");
        } else {
            let got = f.to_float::<f32>().map(f32::to_bits);
            let want = u32::from_str_radix(r[4], 16).ok();
            assert_eq!(got, want, "{r:?}");
        }
        count += 1;
    }
    assert!(count >= 10);
}

#[test]
fn fraction_edges_new_recip_and_float_conversion() {
    assert!(Fraction::new(1, 0).is_none());
    assert!(Fraction::new(i128::MIN, -1).is_none());
    let z = Fraction::new(0, -5).unwrap();
    assert_eq!((z.numer(), z.denom()), (0, 1));
    assert!(Fraction::ZERO.recip().is_none());
    assert!(Fraction::from_float_exact(f64::NAN).is_none());
    assert!(Fraction::from_float_exact(f64::INFINITY).is_none());
    assert!(Fraction::from_float_exact(f64::NEG_INFINITY).is_none());
    assert_eq!(Fraction::from_float_exact(-0.0_f64), Some(Fraction::ZERO));
    for x in [0.1_f64, -3.75, 1e-10, 123456.789, 2.0_f64.powi(-60)] {
        let f = Fraction::from_float_exact(x).unwrap();
        assert_eq!(f.to_float::<f64>().map(f64::to_bits), Some(x.to_bits()));
    }
}

#[test]
fn float_next_up_and_next_down_at_the_ends() {
    assert_eq!(Float::next_up(f64::MAX), f64::INFINITY);
    assert_eq!(Float::next_down(-f64::MAX), f64::NEG_INFINITY);
    assert!(Float::next_up(f64::NAN).is_nan());
    assert_eq!(Float::next_up(-0.0_f64).to_bits(), 1);
    assert_eq!(Float::next_up(f32::MAX), f32::INFINITY);
    assert_eq!(Float::next_up(-0.0_f32).to_bits(), 1);
}

#[test]
fn nan_input_gives_nan_for_every_unary_function() {
    for name in [
        "abs", "sqrt", "cbrt", "exp", "exp_m1", "ln", "ln_1p", "log2", "log10", "sin", "cos",
        "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "erf",
        "erfc",
    ] {
        assert!(crate64(name, f64::NAN, None).is_nan(), "{name} f64");
        assert!(crate32(name, f32::NAN, None).is_nan(), "{name} f32");
    }
}

#[test]
fn limits_of_erf_erfc_tanh_atan() {
    assert_eq!(crate64("erf", f64::INFINITY, None), 1.0);
    assert_eq!(crate64("erf", f64::NEG_INFINITY, None), -1.0);
    assert_eq!(crate64("erfc", f64::INFINITY, None), 0.0);
    assert_eq!(crate64("erfc", f64::NEG_INFINITY, None), 2.0);
    assert_eq!(crate64("tanh", f64::INFINITY, None), 1.0);
    assert_eq!(crate64("atan", f64::INFINITY, None), core::f64::consts::FRAC_PI_2);
}

#[test]
fn exp_overflows_in_f32_before_f64() {
    assert!(crate32("exp", 89.0, None).is_infinite());
    assert!(crate64("exp", 89.0, None).is_finite());
}

#[test]
fn from_float_exact_is_none_when_the_denominator_does_not_fit() {
    assert!(Fraction::from_float_exact(f64::MIN_POSITIVE).is_none());
    assert!(Fraction::from_float_exact(5e-324_f64).is_none());
}
