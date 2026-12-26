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
    let b = i64::from_ne_bytes(x.to_bits().to_ne_bytes());
    if b < 0 { i64::MIN - b } else { b }
}

fn ordered32(x: f32) -> i64 {
    let b = i64::from(i32::from_ne_bytes(x.to_bits().to_ne_bytes()));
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
    assert!(
        first.starts_with("# generator: tools/sverif/fresh_points.py 20"),
        "{first}"
    );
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
        assert_eq!(
            crate64(r[0], x, y).to_bits(),
            libm64(r[0], x, y).to_bits(),
            "{r:?}"
        );
    }
}

#[test]
fn fresh_points_f32_are_libm_f32_or_the_f64_call_rounded_once() {
    for r in rows().filter(|r| r[0] != "fraction_to_float" && r[1] == "f32") {
        let x: f32 = r[2].parse().unwrap();
        let y = (r[3] != "-").then(|| r[3].parse::<f32>().unwrap());
        let got = crate32(r[0], x, y).to_bits();
        let direct = libm32(r[0], x, y).to_bits();
        let wide = <f32 as Scalar>::from_f64(libm64(r[0], f64::from(x), y.map(f64::from)));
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
    for x in [0.1_f64, -3.75, 1e-10, 123_456.789, 2.0_f64.powi(-60)] {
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
    assert_eq!(
        crate64("atan", f64::INFINITY, None),
        core::f64::consts::FRAC_PI_2
    );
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

mod bulk_and_measured {
    use ricemath_core::bulk::{
        BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
    };
    use ricemath_core::measured::{Measured, UncertainError};

    #[test]
    fn empty_and_single_row_summaries() {
        let mut s = RunningSummary::new();
        assert!(s.mean().is_none() && s.variance().is_none() && s.std_dev().is_none());
        assert!(s.min().is_none() && s.max().is_none());
        s.push(0, 2.5);
        assert_eq!(s.mean(), Some(2.5));
        assert!(s.variance().is_none());
    }

    #[test]
    fn nan_and_inf_rows_are_counted_as_failed() {
        let mut s = RunningSummary::new();
        s.push(0, f64::NAN);
        s.push(1, f64::INFINITY);
        s.push(2, 1.0);
        assert_eq!((s.count(), s.failed()), (1, 2));
    }

    #[test]
    fn merge_equals_the_joined_rows() {
        let data: Vec<f64> = (0..200).map(|i| f64::from(i).sin() + 100.0).collect();
        let mut whole = RunningSummary::new();
        for (i, v) in data.iter().enumerate() {
            whole.push(i as u64, *v);
        }
        for cut in [1, 50, 199] {
            let (mut a, mut b) = (RunningSummary::new(), RunningSummary::new());
            for (i, v) in data.iter().enumerate() {
                if i < cut {
                    a.push(i as u64, *v);
                } else {
                    b.push(i as u64, *v);
                }
            }
            a.merge(&b);
            assert_eq!(a.count(), whole.count());
            let (m, w) = (a.mean().unwrap(), whole.mean().unwrap());
            assert!(super::ulp64(m, w) <= 4, "{m} {w}");
            let (m, w) = (a.variance().unwrap(), whole.variance().unwrap());
            assert!(super::ulp64(m, w) <= 4, "{m} {w}");
        }
    }

    #[test]
    fn histogram_new_refuses_bad_input() {
        let mut none: [u64; 0] = [];
        assert_eq!(
            Histogram::new(0.0, 1.0, &mut none).err(),
            Some(BulkError::BadHistogram)
        );
        let mut c = [0_u64; 4];
        for (lo, hi) in [
            (f64::NAN, 1.0),
            (0.0, f64::INFINITY),
            (1.0, 1.0),
            (2.0, 1.0),
        ] {
            assert_eq!(
                Histogram::new(lo, hi, &mut c).err(),
                Some(BulkError::BadHistogram)
            );
        }
    }

    #[test]
    fn histogram_below_above_and_quantile_bounds() {
        let mut c = [0_u64; 4];
        let mut h = Histogram::new(0.0, 4.0, &mut c).unwrap();
        for q in [0.0, 0.5, 1.0, -0.1, 1.1, f64::NAN] {
            assert!(h.quantile_bounds(q).is_none(), "empty {q}");
        }
        h.push(-1.0);
        h.push(4.0);
        h.push(0.5);
        h.push(2.5);
        assert_eq!((h.below(), h.above()), (1, 1));
        assert_eq!(h.counts(), &[1, 0, 1, 0]);
        for q in [-0.1, 1.1, f64::NAN] {
            assert!(h.quantile_bounds(q).is_none(), "{q}");
        }
    }

    #[test]
    fn every_bulk_error_is_reachable() {
        assert_eq!(
            LimitCount::new(1.0).merge(&LimitCount::new(2.0)),
            Err(BulkError::LimitMismatch)
        );
        let (mut a, mut b) = ([0_u64; 4], [0_u64; 3]);
        let mut ha = Histogram::new(0.0, 1.0, &mut a).unwrap();
        let hb = Histogram::new(0.0, 1.0, &mut b).unwrap();
        assert_eq!(ha.merge(&hb), Err(BulkError::EdgesMismatch));
        let ids = [0_u32, 3];
        let mut sums = [RunningSummary::new(), RunningSummary::new()];
        let mut stats = BulkStatistics {
            groups: Some(Groups {
                ids: &ids,
                summaries: &mut sums,
            }),
            ..BulkStatistics::default()
        };
        assert_eq!(stats.check(), Err(BulkError::GroupOutOfRange { row: 1 }));
        assert_eq!(
            stats.record(5, Some(1.0)),
            Err(BulkError::RowOutOfRange { row: 5 })
        );
        assert_eq!(
            stats.record(1, Some(1.0)),
            Err(BulkError::GroupOutOfRange { row: 1 })
        );
    }

    #[test]
    fn measured_new_checks_the_standard_deviation() {
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            assert!(matches!(
                Measured::new(1.0, bad),
                Err(UncertainError::BadStdDev { .. })
            ));
        }
        for ok in [0.0_f64, -0.0] {
            let m = Measured::new(3.5, ok).unwrap();
            assert_eq!(m.value().to_bits(), 3.5_f64.to_bits());
            assert_eq!(m.std_dev().to_bits(), ok.to_bits());
        }
    }
}
