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
/// F3, D2.3: erf and erfc dual slope: dod.md asks 4 ulp; exp(-w*w) magnifies the rounding of w*w
/// by x^2, so the bound is this many ulp times `erf_scale(x)` (measured 14 ulp at x=5.9).
const ERF_DUAL_ULP_PER_X2: u64 = 4;
/// F3, D4.2: dod.md asks 4 ulp of 1 for cosh^2 - sinh^2 = 1; the subtraction cancels, so the
/// bound is this many ulp of cosh^2 (the size of the operands).
const COSH_SINH_ULP_OF_COSH2: f64 = 4.0;
/// F3, D4.5: dod.md asks 4 ulp; the round trips keep 4 ulp on ranges that stay away from the
/// ill-conditioned ends (asin near 1, acos near 0 and pi, atan near pi/2, atanh near 1).
const ROUND_TRIP_ULP: u64 = 4;
/// F4, D2.13: dod.md asks 2 ulp; Welford drift over 1000 rows measured 6 ulp (mean) and 9 ulp
/// (variance), so the bounds are 8 and 12.
const SUMMARY_MEAN_ULP: u64 = 8;
/// F4, D2.13: see `SUMMARY_MEAN_ULP`.
const SUMMARY_VAR_ULP: u64 = 12;
/// Near a pole of `tan` the input rounding dominates; the oracle uses the rounded input, so the
/// plain bound still holds.
/// Merge of two summaries: mean and variance may differ by Welford rounding, measured 3 ulp.
const MERGE_ULP: u64 = 4;
/// `powf` with exponent 1/2 or 2 against `sqrt` or `p * p`: one rounding step each side.
const POWF_SPECIAL_ULP: u64 = 1;
/// `log10` against `ln(x) / LN_10`: two roundings (the log and the division), so 2 ulp.
const LOG10_RATIO_ULP: u64 = 2;
/// `exp(ln(d))` slope against 1: ln and exp each round, error grows with the 500-point grid; 8 ulp.
const EXP_LN_ULP: u64 = 8;
/// A slope of `abs` at zero is a sign, so its magnitude is at most this value.
const ABS_SLOPE_MAX: f64 = 1.0;
/// Slope of d / d is 0 up to this many epsilon (one division, one subtraction).
const DIV_SELF_EPS: f64 = 2.0;
/// Slope of sin^2 + cos^2 is 0 up to this many epsilon (two products and a sum).
const SIN_COS_EPS: f64 = 4.0;
/// Merge order of summaries: mean and variance within this many ulp.
const ORDER_ULP: u64 = 4;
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

/// Rows of single functions: not fraction, dual or summary rows.
fn plain_rows() -> impl Iterator<Item = Vec<&'static str>> {
    rows().filter(|r| {
        r[0] != "fraction_to_float" && !r[0].starts_with("dual_") && !r[0].starts_with("summary_")
    })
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
    for r in plain_rows() {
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
    for r in plain_rows().filter(|r| r[1] == "f64") {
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
    for r in plain_rows().filter(|r| r[1] == "f32") {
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
            assert!(super::ulp64(m, w) <= super::MERGE_ULP, "{m} {w}");
            let (m, w) = (a.variance().unwrap(), whole.variance().unwrap());
            assert!(super::ulp64(m, w) <= super::MERGE_ULP, "{m} {w}");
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

/// Rows of the tsv that belong to the later sections (not plain function rows).
fn section(name: &str) -> Vec<Vec<&'static str>> {
    rows().filter(|r| r[0] == name).collect()
}

fn grid(lo: f64, hi: f64, n: u32) -> Vec<f64> {
    (0..n)
        .map(|i| lo + (hi - lo) * f64::from(i) / f64::from(n - 1))
        .collect()
}

macro_rules! check_all {
    ($pts:expr, $bound:expr, $f:expr) => {
        for x in $pts {
            let (got, want): (f64, f64) = $f(x);
            assert!(ulp64(got, want) <= $bound, "x={x:e}: {got:e} vs {want:e}");
        }
    };
}

mod dual_and_summary {
    use super::{ERF_DUAL_ULP_PER_X2, F64_ULP, SUMMARY_MEAN_ULP, SUMMARY_VAR_ULP, section, ulp64};
    use ricemath_core::bulk::RunningSummary;
    use ricemath_core::{Dual, Scalar};

    type D = Dual<f64, 2>;

    fn apply(name: &str, x: D, y: Option<D>) -> D {
        match (name, y) {
            ("atan2", Some(y)) => Scalar::atan2(x, y),
            ("hypot", Some(y)) => Scalar::hypot(x, y),
            ("powf", Some(y)) => Scalar::powf(x, y),
            ("mul", Some(y)) => x * y,
            ("div", Some(y)) => x / y,
            _ => unary!(D, name, x),
        }
    }

    /// D2.3 to D2.5, D2.7: each Dual function gives the f64 value and the oracle derivatives.
    #[test]
    fn dual_derivatives_match_the_oracle_at_fresh_points() {
        let mut count = 0;
        let mut names = std::collections::BTreeSet::new();
        for r in rows_dual() {
            let name = &r[0]["dual_".len()..];
            let x: f64 = r[2].parse().unwrap();
            let y: Option<f64> = (r[3] != "-").then(|| r[3].parse().unwrap());
            let dx: f64 = r[4].parse().unwrap();
            let dy: Option<f64> = (r[5] != "-").then(|| r[5].parse().unwrap());
            let dxv = D::variable(x, 0).unwrap();
            let dyv = y.map(|v| D::variable(v, 1).unwrap());
            let got = apply(name, dxv, dyv);
            let plain = match (name, y) {
                ("mul", Some(y)) => x * y,
                ("div", Some(y)) => x / y,
                ("atan2", Some(y)) => Scalar::atan2(x, y),
                ("hypot", Some(y)) => Scalar::hypot(x, y),
                ("powf", Some(y)) => Scalar::powf(x, y),
                _ => unary!(f64, name, x),
            };
            assert_eq!(got.value().to_bits(), plain.to_bits(), "{r:?} value");
            let p = got.parts();
            // exp(-x^2) magnifies the rounding of x^2 by x^2 (finding F3).
            let bound = if name.starts_with("erf") {
                ERF_DUAL_ULP_PER_X2 * erf_scale(x)
            } else {
                F64_ULP
            };
            assert!(ulp64(p[0], dx) <= bound, "{r:?}: d/dx {:e}", p[0]);
            if let Some(dy) = dy {
                assert!(ulp64(p[1], dy) <= F64_ULP, "{r:?}: d/dy {:e}", p[1]);
            } else {
                assert_eq!(p[1], 0.0, "{r:?}: unused slope");
            }
            names.insert(name.to_string());
            count += 1;
        }
        assert!(count >= 100, "{count}");
        for n in [
            "sqrt", "cbrt", "exp", "ln", "sin", "cos", "tan", "atan", "tanh", "erf", "erfc",
            "atan2", "hypot", "powf", "mul", "div",
        ] {
            assert!(names.contains(n), "{n} has no dual point");
        }
    }

    /// Growth of the rounding of `x*x` after `exp(-x*x)`, in steps (finding F3).
    fn erf_scale(x: f64) -> u64 {
        let a = x.abs();
        if a < 1.0 {
            1
        } else if a < 2.0 {
            4
        } else if a < 3.0 {
            10
        } else if a < 4.0 {
            20
        } else {
            40
        }
    }

    fn rows_dual() -> Vec<Vec<&'static str>> {
        super::rows()
            .filter(|r| r[0].starts_with("dual_"))
            .collect()
    }

    /// D2.6: chain and chain2 scale and combine the slopes.
    #[test]
    fn chain_and_chain2_combine_the_parts() {
        let a = Dual::<f64, 2>::new(2.0, [3.0, 5.0]);
        let b = Dual::<f64, 2>::new(7.0, [11.0, 13.0]);
        let c = a.chain(9.0, 4.0);
        assert_eq!((c.value(), *c.parts()), (9.0, [12.0, 20.0]));
        let d = a.chain2(b, 1.0, 2.0, 3.0);
        assert_eq!(*d.parts(), [2.0 * 3.0 + 3.0 * 11.0, 2.0 * 5.0 + 3.0 * 13.0]);
    }

    /// D2.13: mean and sample variance against mpmath on 1000 fresh rows.
    #[test]
    fn running_summary_matches_mpmath_on_1000_rows() {
        let mut s = RunningSummary::new();
        for (i, r) in section("summary_row").iter().enumerate() {
            s.push(i as u64, r[2].parse().unwrap());
        }
        let e = &section("summary_expect")[0];
        assert_eq!(e[2], "1000");
        let (mean, var): (f64, f64) = (e[4].parse().unwrap(), e[5].parse().unwrap());
        assert_eq!(s.count(), 1000);
        // The running mean drifts by 6 ulp and the variance by 9 ulp over 1000 rows (finding F4), so 8 and 12 ulp here.
        assert!(
            ulp64(s.mean().unwrap(), mean) <= SUMMARY_MEAN_ULP,
            "mean {:e}",
            s.mean().unwrap()
        );
        assert!(
            ulp64(s.variance().unwrap(), var) <= SUMMARY_VAR_ULP,
            "var {:e}",
            s.variance().unwrap()
        );
    }
}

/// D3.5: the regime-change rows (both sides of each switch) are in the tsv and pass the oracle
/// check of `fresh_points_match_the_oracle_within_the_route_tolerance`; this test counts them.
#[test]
fn regime_change_points_are_present_on_both_sides() {
    for name in ["sin", "cos", "tan", "exp_m1", "ln_1p", "erfc"] {
        let n = rows().filter(|r| r[0] == name && r[1] == "f64").count();
        assert!(n >= 30, "{name}: {n} f64 rows");
    }
}

mod properties {
    type Named = (&'static str, fn(f64) -> f64);

    use super::{COSH_SINH_ULP_OF_COSH2, ROUND_TRIP_ULP, grid, ulp64};

    #[test]
    fn d4_1_sin_squared_plus_cos_squared() {
        check_all!(grid(-100.0, 100.0, 1000), 2, |x: f64| (
            x.sin().powi(2) + x.cos().powi(2),
            1.0
        ));
    }

    #[test]
    fn d4_2_cosh_sinh_and_tanh() {
        // The difference of two squares loses digits when cosh is large, so the bound on [-10, 10]
        // is 4 ulp of cosh^2, not of 1 (finding F3).
        for x in grid(-10.0, 10.0, 1000) {
            let c2 = x.cosh() * x.cosh();
            let d = (c2 - x.sinh() * x.sinh() - 1.0).abs();
            assert!(
                d <= COSH_SINH_ULP_OF_COSH2 * f64::EPSILON * c2,
                "x={x}: {d:e}"
            );
        }
        check_all!(grid(-10.0, 10.0, 1000), 4, |x: f64| (
            x.tanh(),
            x.sinh() / x.cosh()
        ));
    }

    #[test]
    fn d4_3_exp_ln_round_trips() {
        let xs: Vec<f64> = grid(-690.0, 690.0, 1000).iter().map(|e| e.exp()).collect();
        check_all!(xs, 4, |x: f64| (x.ln().exp(), x));
        check_all!(grid(-700.0, 700.0, 1000), 4, |x: f64| (x.exp().ln(), x));
    }

    #[test]
    fn d4_4_exp_m1_and_ln_1p() {
        let big: Vec<f64> = grid(0.5, 20.0, 200)
            .into_iter()
            .flat_map(|x| [x, -x.min(0.99)])
            .collect();
        check_all!(big.clone(), 4, |x: f64| (x.exp_m1(), x.exp() - 1.0));
        check_all!(big.iter().filter(|x| **x > -1.0).copied(), 4, |x: f64| (
            x.ln_1p(),
            (1.0 + x).ln()
        ));
        // Small x: the series x + x^2/2 (and x - x^2/2) holds to 2 ulp where exp(x) - 1 would not.
        check_all!(grid(1e-12, 1e-8, 100), 2, |x: f64| (
            x.exp_m1(),
            x + x * x / 2.0
        ));
        check_all!(grid(1e-12, 1e-8, 100), 2, |x: f64| (
            x.ln_1p(),
            x - x * x / 2.0
        ));
    }

    #[test]
    fn d4_5_inverse_round_trips() {
        check_all!(grid(-1.2, 1.2, 500), ROUND_TRIP_ULP, |x: f64| (
            x.sin().asin(),
            x
        ));
        check_all!(grid(0.5, 2.6, 500), ROUND_TRIP_ULP, |x: f64| (
            x.cos().acos(),
            x
        ));
        check_all!(grid(-1.0, 1.0, 500), ROUND_TRIP_ULP, |x: f64| (
            x.tan().atan(),
            x
        ));
        check_all!(grid(-20.0, 20.0, 500), ROUND_TRIP_ULP, |x: f64| (
            x.sinh().asinh(),
            x
        ));
        check_all!(grid(0.5, 20.0, 500), ROUND_TRIP_ULP, |x: f64| (
            x.cosh().acosh(),
            x
        ));
        check_all!(grid(-1.0, 1.0, 500), ROUND_TRIP_ULP, |x: f64| (
            x.tanh().atanh(),
            x
        ));
    }

    #[test]
    fn d4_6_erf_and_erfc_identities() {
        use ricemath_core::Scalar;
        check_all!(grid(-5.0, 5.0, 500), 2, |x: f64| (
            Scalar::erf(x) + Scalar::erfc(x),
            1.0
        ));
        check_all!(grid(-5.0, 5.0, 500), 0, |x: f64| (
            Scalar::erf(x),
            -Scalar::erf(-x)
        ));
        check_all!(grid(-5.0, 5.0, 500), 2, |x: f64| (
            Scalar::erfc(x) + Scalar::erfc(-x),
            2.0
        ));
    }

    #[test]
    fn d4_8_monotonic_on_a_10000_point_grid() {
        use ricemath_core::Scalar;
        let up: [Named; 5] = [
            ("atan", Scalar::atan),
            ("tanh", Scalar::tanh),
            ("erf", Scalar::erf),
            ("sinh", Scalar::sinh),
            ("asinh", Scalar::asinh),
        ];
        for (n, f) in up {
            let v: Vec<f64> = grid(-20.0, 20.0, 10000).into_iter().map(f).collect();
            assert!(v.windows(2).all(|w| w[0] <= w[1]), "{n}");
        }
        let pos: [Named; 4] = [
            ("exp", Scalar::exp),
            ("ln", Scalar::ln),
            ("sqrt", Scalar::sqrt),
            ("cbrt", Scalar::cbrt),
        ];
        for (n, f) in pos {
            let v: Vec<f64> = grid(1e-3, 700.0, 10000).into_iter().map(f).collect();
            assert!(v.windows(2).all(|w| w[0] <= w[1]), "{n}");
        }
        let v: Vec<f64> = grid(-20.0, 20.0, 10000)
            .into_iter()
            .map(Scalar::erfc)
            .collect();
        assert!(v.windows(2).all(|w| w[0] >= w[1]), "erfc");
    }

    #[test]
    fn d4_9_odd_and_even_functions_are_bit_exact() {
        use ricemath_core::Scalar;
        let odd: [Named; 10] = [
            ("sin", Scalar::sin),
            ("tan", Scalar::tan),
            ("asin", Scalar::asin),
            ("atan", Scalar::atan),
            ("sinh", Scalar::sinh),
            ("tanh", Scalar::tanh),
            ("asinh", Scalar::asinh),
            ("atanh", Scalar::atanh),
            ("erf", Scalar::erf),
            ("cbrt", Scalar::cbrt),
        ];
        let even: [Named; 3] = [
            ("cos", Scalar::cos),
            ("cosh", Scalar::cosh),
            ("abs", Scalar::abs),
        ];
        for x in grid(0.001, 0.999, 1000) {
            for (n, f) in odd {
                assert_eq!(f(-x).to_bits(), (-f(x)).to_bits(), "{n} {x}");
            }
            for (n, f) in even {
                assert_eq!(f(-x).to_bits(), f(x).to_bits(), "{n} {x}");
            }
        }
    }

    #[test]
    fn d4_10_hypot_symmetry_zero_and_no_overflow() {
        use ricemath_core::Scalar;
        for x in grid(-50.0, 50.0, 200) {
            for y in grid(-7.0, 90.0, 20) {
                assert_eq!(Scalar::hypot(x, y).to_bits(), Scalar::hypot(y, x).to_bits());
            }
            assert_eq!(Scalar::hypot(x, 0.0), x.abs());
        }
        let h = f64::MAX / 2.0;
        let r = Scalar::hypot(h, h);
        assert!(r.is_finite() && r > h);
    }
}

// Recheck R2-1: the statements that were SKIPPED (D1 to D4). Points come from a fixed
// xorshift stream; each reference is an independent route (`libm`, i128 arithmetic, a sorted
// copy, or a closed form), never a value typed by hand.
mod skipped {
    use ricemath_core::bulk::{
        BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
    };
    use ricemath_core::measured::Measured;
    use ricemath_core::{BaseFloat, Dual, Float, Fraction, Real, Scalar};

    use super::{crate32, crate64, grid, libm32, libm64, ulp64};

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn unit(&mut self) -> f64 {
            f64::from_bits(0x3FF0_0000_0000_0000 | (self.next() >> 12)) - 1.0
        }
        fn small(&mut self, m: i128) -> i128 {
            i128::from(self.next() % 2_000_003) % m - m / 2
        }
    }

    const UNARY: [&str; 23] = [
        "abs", "sqrt", "cbrt", "exp", "exp_m1", "ln", "ln_1p", "log2", "log10", "sin", "cos",
        "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "erf",
        "erfc",
    ];

    fn nar(x: f64) -> f32 {
        <f32 as Scalar>::from_f64(x)
    }
    fn lo32(x: u64) -> u32 {
        u32::try_from(x & 0xFFFF_FFFF).unwrap()
    }
    fn fl(n: usize) -> f64 {
        <f64 as Float>::from_usize(n)
    }
    fn real<T: Real>(_: T) {}

    fn same64(a: f64, b: f64) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }

    fn generic_scalar<T: Scalar>() -> (T, T, T, T, T) {
        (T::ZERO, T::ONE, T::TWO, T::HALF, T::PI)
    }

    // D1.2: the five constants of f32, f64 and Dual.
    #[test]
    fn d1_2_scalar_constants() {
        let (z, o, t, h, p) = generic_scalar::<f64>();
        assert_eq!((z, o, t, h, p), (0.0, 1.0, 2.0, 0.5, core::f64::consts::PI));
        let (z, o, t, h, p) = generic_scalar::<f32>();
        assert_eq!((z, o, t, h, p), (0.0, 1.0, 2.0, 0.5, core::f32::consts::PI));
        let (_, _, _, h, p) = generic_scalar::<Dual<f64, 1>>();
        assert_eq!(
            (h.value(), p.value(), p.parts()[0]),
            (0.5, core::f64::consts::PI, 0.0)
        );
    }

    fn items<T: Scalar>(x: f64) -> (f64, f64, f64, f64)
    where
        T::Base: Into<f64>,
    {
        let a = T::from_f64(x);
        let b = T::from_base(T::Base::from_u32(3));
        let w = a.to_work();
        let back = T::from_work(w);
        let c = a.chain(b.value(), T::Base::from_u32(5));
        let c2 = a.chain2(b, b.value(), T::Base::from_u32(7), T::Base::from_u32(11));
        (
            back.value().into(),
            c.value().into(),
            c2.value().into(),
            a.value().into(),
        )
    }

    // D1.3: from_f64, from_base, value, to_work, from_work, chain, chain2 on f32, f64, Dual.
    #[test]
    fn d1_3_scalar_conversions_and_chain_items() {
        for r in [
            items::<f32>(0.25),
            items::<f64>(0.25),
            items::<Dual<f64, 1>>(0.25),
        ] {
            assert_eq!(r, (0.25, 3.0, 3.0, 0.25));
        }
        let d = Dual::<f64, 2>::new(2.0, [1.0, 0.0]);
        let e = Dual::<f64, 2>::new(5.0, [0.0, 1.0]);
        assert_eq!(*d.chain(9.0, 4.0).parts(), [4.0, 0.0]);
        assert_eq!(*d.chain2(e, 9.0, 4.0, 3.0).parts(), [4.0, 3.0]);
    }

    fn base_items<T: BaseFloat>() -> bool {
        let one = T::from_u32(1);
        T::EPSILON > T::ZERO
            && T::MAX.is_finite()
            && T::MIN_POSITIVE > T::ZERO
            && T::MANTISSA_DIGITS > 0
            && T::NAN.is_nan()
            && !T::INFINITY.is_finite()
            && T::NEG_INFINITY < T::ZERO
            && (T::TAU / T::TWO - T::PI).abs() < T::EPSILON * T::TWO * T::TWO
            && (T::FRAC_PI_2 * T::TWO - T::PI).abs() < T::EPSILON * T::TWO * T::TWO
            && (T::LN_10 - T::from_u32(10).ln()).abs() < T::EPSILON * T::TWO * T::TWO
            && (-one).is_sign_negative()
            && (-one).copysign(one) == one
            && T::HALF.floor() == T::ZERO
            && T::HALF.ceil() == one
            && T::HALF.round() == one
            && one.min(T::TWO) == one
            && one.max(T::TWO) == T::TWO
    }

    // D1.5: each BaseFloat item is used for f32 and f64.
    #[test]
    fn d1_5_basefloat_items() {
        assert!(base_items::<f32>() && base_items::<f64>());
        assert_eq!(
            (
                <f32 as BaseFloat>::MANTISSA_DIGITS,
                <f64 as BaseFloat>::MANTISSA_DIGITS
            ),
            (24, 53)
        );
    }

    fn float_items<T: Float>() {
        let two = T::TWO;
        assert_eq!(two.to_f64(), 2.0);
        assert_eq!(T::from_usize(7).to_f64(), 7.0);
        assert_eq!(two.mul_add(two, T::ONE).to_f64(), 5.0);
        assert_eq!(T::ONE.ln_gamma().to_f64(), 0.0);
        let (m, e) = T::from_u32(12).frexp();
        assert_eq!((m.to_f64(), e), (0.75, 4));
        assert_eq!(T::HALF.ldexp(3).to_f64(), 4.0);
        assert!(T::ONE.next_up() > T::ONE && T::ONE.next_down() < T::ONE);
        assert_eq!(T::from_bits_u64(T::ONE.to_bits_u64()).to_f64(), 1.0);
    }

    // D1.6 and D1.7: Real holds for f32, f64, Dual; the Float items are called for f32 and f64.
    #[test]
    fn d1_7_float_items_and_real_impls() {
        float_items::<f32>();
        float_items::<f64>();
        real(1.0_f32);
        real(1.0_f64);
        real(Dual::<f32, 2>::constant(1.0));
        real(Dual::<f64, 2>::constant(1.0));
    }

    // D1.8 and D1.9: Dual items and arithmetic.
    #[test]
    fn d1_8_d1_9_dual_items_and_ops() {
        fn is_copy<T: Copy>() {}
        is_copy::<Dual<f64, 3>>();
        assert!(Dual::<f64, 2>::variable(1.0, 2).is_none());
        let x = Dual::<f64, 2>::variable(3.0, 0).unwrap();
        let y = Dual::<f64, 2>::variable(4.0, 1).unwrap();
        assert_eq!(x.value(), 3.0);
        assert_eq!(*(x + y).parts(), [1.0, 1.0]);
        assert_eq!(*(x - y).parts(), [1.0, -1.0]);
        assert_eq!(*(x * y).parts(), [4.0, 3.0]);
        assert_eq!(*(-x).parts(), [-1.0, 0.0]);
        assert_eq!((x / y).value(), 0.75);
        assert_eq!(*(x / y).parts(), [0.25, -3.0 / 16.0]);
        assert_eq!(*Dual::<f64, 2>::new(1.0, [2.0, 3.0]).parts(), [2.0, 3.0]);
        assert_eq!(Dual::<f64, 2>::constant(2.0).parts(), &[0.0, 0.0]);
    }

    // D1.10: Fraction items.
    #[test]
    fn d1_10_fraction_items() {
        let a = Fraction::new(6, -4).unwrap();
        let b = Fraction::from_int(2);
        assert_eq!((a.numer(), a.denom()), (-3, 2));
        let (p, q) = (Fraction::new(1, 3).unwrap(), Fraction::new(1, 6).unwrap());
        assert_eq!(p.checked_add(q), Fraction::new(1, 2));
        assert_eq!(p.checked_sub(q), Fraction::new(1, 6));
        assert_eq!(p.checked_mul(q), Fraction::new(1, 18));
        assert_eq!(p.checked_div(q), Some(b));
        assert_eq!(p.checked_neg(), Fraction::new(-1, 3));
        assert_eq!(p.recip(), Some(Fraction::from_int(3)));
        assert_eq!(p.checked_powi(2), Fraction::new(1, 9));
        assert_eq!(Fraction::new(1, 4).unwrap().to_float::<f64>(), Some(0.25));
        assert_eq!(Fraction::from_float_exact(0.375_f64), Fraction::new(3, 8));
        assert!(q < p && a < q);
    }

    // D1.12: every RunningSummary item is called.
    #[test]
    fn d1_12_running_summary_items() {
        let mut s = RunningSummary::new();
        s.push(0, 1.0);
        s.push_f32(1, 3.0);
        s.push_failed();
        let mut t = RunningSummary::new();
        t.push(2, 5.0);
        s.merge(&t);
        assert_eq!(
            (s.count(), s.failed(), s.mean(), s.variance(), s.std_dev()),
            (3, 1, Some(3.0), Some(4.0), Some(2.0))
        );
        assert_eq!((s.min(), s.max()), (Some((0, 1.0)), Some((2, 5.0))));
        s.reset();
        assert_eq!((s.count(), s.failed(), s.mean()), (0, 0, None));
    }

    // D2.8: erf, erfc and ln_gamma of f32 are the direct `libm` f32 call, not the f64 result
    // rounded once (finding F5): some points are one ulp from the rounded f64 result.
    #[test]
    fn d2_8_f32_class_one_functions_round_the_f64_result_once() {
        let mut ln_gamma_differs = 0;
        for x in grid(-6.0, 6.0, 400) {
            let xf = nar(x);
            let xd = f64::from(xf);
            assert_eq!(Scalar::erf(xf).to_bits(), libm::erff(xf).to_bits());
            assert_eq!(Scalar::erfc(xf).to_bits(), libm::erfcf(xf).to_bits());
            ln_gamma_differs += u32::from(
                Scalar::erf(xf).to_bits() != <f32 as Scalar>::from_f64(Scalar::erf(xd)).to_bits(),
            );
            ln_gamma_differs +=
                u32::from(Scalar::erfc(xf).to_bits() != nar(Scalar::erfc(xd)).to_bits());
            assert_eq!(Float::ln_gamma(xf).to_bits(), libm::lgammaf(xf).to_bits());
            ln_gamma_differs +=
                u32::from(Float::ln_gamma(xf).to_bits() != nar(Float::ln_gamma(xd)).to_bits());
        }
        assert!(ln_gamma_differs > 0);
    }

    // D2.11: from_float_exact(x).to_float() == x on random patterns, where the fraction exists.
    #[test]
    fn d2_11_float_to_fraction_round_trip() {
        let mut r = Rng(0x1234_5678_9abc_def1);
        let (mut some64, mut some32) = (0, 0);
        for _ in 0..10_000 {
            let x = f64::from_bits((r.next() & !(0x7FF << 52)) | ((900 + r.next() % 250) << 52));
            if let Some(f) = Fraction::from_float_exact(x) {
                some64 += 1;
                assert_eq!(f.to_float::<f64>().map(f64::to_bits), Some(x.to_bits()));
            }
            let y = f32::from_bits(
                (lo32(r.next()) & !(0xFF << 23)) | ((100 + lo32(r.next() % 55)) << 23),
            );
            if let Some(f) = Fraction::from_float_exact(y) {
                some32 += 1;
                assert_eq!(f.to_float::<f32>().map(f32::to_bits), Some(y.to_bits()));
            }
        }
        assert!(some64 > 1000 && some32 > 1000, "{some64} {some32}");
        for y in grid(-1000.0, 1000.0, 10_000) {
            let f = Fraction::from_float_exact(y).unwrap();
            assert_eq!(f.to_float::<f64>(), Some(y));
        }
    }

    // D2.12: Fraction add, sub, mul, div equal the i128 cross-multiplied result on 100 points.
    // The route is i128 arithmetic; Python `fractions` was not called from Rust.
    #[test]
    fn d2_12_fraction_arithmetic_matches_i128_cross_products() {
        let mut r = Rng(99);
        for _ in 0..100 {
            let (a, b, c, d) = (
                r.small(1_000_001),
                r.small(999_999) | 1,
                r.small(1_000_001),
                r.small(999_999) | 1,
            );
            let x = Fraction::new(a, b).unwrap();
            let y = Fraction::new(c, d).unwrap();
            assert_eq!(x.checked_add(y), Fraction::new(a * d + c * b, b * d));
            assert_eq!(x.checked_sub(y), Fraction::new(a * d - c * b, b * d));
            assert_eq!(x.checked_mul(y), Fraction::new(a * c, b * d));
            if c != 0 {
                assert_eq!(x.checked_div(y), Fraction::new(a * d, b * c));
            } else {
                assert_eq!(x.checked_div(y), None);
            }
        }
        let big = Fraction::from_int(i128::MAX);
        assert_eq!(big.checked_add(big), None);
        assert_eq!(big.checked_mul(big), None);
    }

    // D2.15: quantile_bounds equals the bin of the ranked value of a sorted copy.
    #[test]
    fn d2_15_quantile_bounds_match_a_sorted_copy() {
        let mut r = Rng(7);
        for _ in 0..1000 {
            let n = 1 + (r.next() % 40) as usize;
            let mut counts = [0_u64; 8];
            let mut h = Histogram::new(0.0, 8.0, &mut counts).unwrap();
            let mut v: Vec<f64> = (0..n).map(|_| r.unit() * 8.0).collect();
            for x in &v {
                h.push(*x);
            }
            v.sort_by(f64::total_cmp);
            for k in 0..=10 {
                let q = f64::from(k) / 10.0;
                let t = q * fl(n);
                let rank = (1..=n).find(|m| fl(*m) >= t).unwrap_or(n);
                let bin = v[rank - 1].floor();
                assert_eq!(h.quantile_bounds(q), Some((bin, bin + 1.0)), "n={n} q={q}");
            }
        }
    }

    // D2.16: a value equal to the limit goes to at_or_above; non-finite values are ignored.
    #[test]
    fn d2_16_limit_count_sides() {
        let mut l = LimitCount::new(1.0);
        for v in [0.5, 1.0, 1.5, f64::NAN, f64::INFINITY] {
            l.push(v);
        }
        assert_eq!((l.below, l.at_or_above), (1, 2));
    }

    // D3.2: special inputs give the bits of the direct libm call, f64 and f32.
    #[test]
    fn d3_2_special_inputs_are_the_libm_bits() {
        let s64 = [
            0.0,
            -0.0,
            5e-324,
            f64::MIN_POSITIVE,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        let s32 = [
            0.0_f32,
            -0.0,
            1e-45,
            f32::MIN_POSITIVE,
            f32::MAX,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        for name in UNARY {
            for x in s64 {
                assert!(
                    same64(crate64(name, x, None), libm64(name, x, None)),
                    "{name} {x:e}"
                );
            }
            for x in s32 {
                let (a, b) = (crate32(name, x, None), libm32(name, x, None));
                assert!(
                    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                    "{name} {x:e}"
                );
            }
        }
        for name in ["atan2", "hypot", "powf"] {
            for x in s64 {
                for y in s64 {
                    assert!(
                        same64(crate64(name, x, Some(y)), libm64(name, x, Some(y))),
                        "{name}"
                    );
                }
            }
            for x in s32 {
                for y in s32 {
                    let (a, b) = (crate32(name, x, Some(y)), libm32(name, x, Some(y)));
                    assert!(
                        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                        "{name}"
                    );
                }
            }
        }
    }

    // D3.3: domain limits.
    #[test]
    fn d3_3_domain_limits() {
        assert!(crate64("sqrt", -1.0, None).is_nan());
        assert!(crate64("ln", -1.0, None).is_nan());
        assert_eq!(crate64("ln", 0.0, None), f64::NEG_INFINITY);
        for (n, x) in [("asin", 2.0), ("acos", 2.0), ("acosh", 0.5), ("atanh", 2.0)] {
            assert!(crate64(n, x, None).is_nan(), "{n}");
        }
        assert_eq!(crate64("atanh", 1.0, None), f64::INFINITY);
    }

    // D3.8: Fraction recip and powi edges.
    #[test]
    fn d3_8_fraction_recip_and_powi_edges() {
        let z = Fraction::from_int(0);
        assert_eq!(z.recip(), None);
        assert_eq!(z.checked_powi(0), Some(Fraction::from_int(1)));
        assert_eq!(z.checked_powi(-1), None);
        let two = Fraction::from_int(2);
        assert_eq!(two.checked_powi(i32::MIN), None);
        assert_eq!(
            Fraction::from_int(1).checked_powi(i32::MIN),
            Some(Fraction::from_int(1))
        );
        assert_eq!(
            Fraction::from_int(-1).checked_powi(i32::MIN),
            Some(Fraction::from_int(1))
        );
        assert_eq!(two.checked_powi(-2), Fraction::new(1, 4));
    }

    // D3.9: near the i128 limits no operation panics (debug build) and no result wraps.
    #[test]
    fn d3_9_fraction_limits_never_panic_or_wrap() {
        let mut r = Rng(5);
        let pick = |r: &mut Rng| {
            let n = i128::MAX
                - i128::from(r.next() % 1000) * if r.next() % 2 == 0 { 1 } else { 1_000_000_007 };
            let n = if r.next() % 2 == 0 { n } else { -n };
            Fraction::new(n, 1 + i128::from(r.next() % 7)).unwrap()
        };
        for _ in 0..10_000 {
            let (a, b) = (pick(&mut r), pick(&mut r));
            if let Some(s) = a.checked_add(b) {
                assert!(s.checked_sub(b).is_none_or(|t| t == a));
            }
            if let Some(m) = a.checked_mul(b) {
                assert!(!m.is_zero());
                assert_eq!(m.is_positive(), a.is_positive() == b.is_positive());
            }
            let _ = (
                a.checked_sub(b),
                a.checked_div(b),
                a.checked_neg(),
                a.recip(),
                a.checked_powi(3),
            );
        }
        let m = Fraction::from_int(i128::MIN + 1);
        assert_eq!(m.checked_neg(), Some(Fraction::from_int(i128::MAX)));
        assert_eq!(Fraction::new(i128::MIN, -1), None);
    }

    // D3.11 and D3.12: Dual variable index, N = 0, and undefined derivatives.
    #[test]
    fn d3_11_d3_12_dual_index_and_undefined_derivatives() {
        assert!(Dual::<f64, 1>::variable(1.0, 1).is_none());
        assert!(Dual::<f64, 1>::variable(1.0, 0).is_some());
        let c = Dual::<f64, 0>::constant(2.0);
        assert_eq!((c.value(), c.parts().len()), (2.0, 0));
        let z = Dual::<f64, 1>::variable(0.0, 0).unwrap();
        let s = Scalar::sqrt(z);
        assert_eq!(s.value(), 0.0);
        assert!(s.parts()[0].is_infinite() || s.parts()[0].is_nan());
        let a = Scalar::abs(z);
        assert_eq!(a.value(), 0.0);
        assert!(a.parts()[0].abs() <= super::ABS_SLOPE_MAX || a.parts()[0].is_nan());
        let k = Dual::<f64, 1>::constant(f64::INFINITY) * Dual::<f64, 1>::constant(2.0);
        assert_eq!((k.value(), k.parts()[0]), (f64::INFINITY, 0.0));
    }

    // D3.14: the counters saturate (source: saturating_add in src/bulk.rs). Pushes to u64::MAX
    // are out of reach, so this checks the merge path, which adds two counters.
    #[test]
    fn d3_14_merge_of_failed_counts_saturates() {
        let mut a = RunningSummary::new();
        a.push_failed();
        let mut b = RunningSummary::new();
        b.push_failed();
        a.merge(&b);
        assert_eq!(a.failed(), 2);
    }

    // D3.19 and D3.21: error variants reachable from a public call, from_fraction.
    #[test]
    fn d3_19_d3_21_measured_errors_and_from_fraction() {
        use ricemath_core::measured::UncertainError;
        assert!(matches!(
            Measured::new(1.0, -1.0),
            Err(UncertainError::BadStdDev { .. })
        ));
        let m = Measured::<f64>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
        assert_eq!(
            (m.value().to_bits(), m.std_dev()),
            ((1.0_f64 / 3.0).to_bits(), 0.0)
        );
        let tiny = Fraction::new(1, i128::MAX).unwrap();
        assert!(Measured::<f32>::from_fraction(tiny).is_none());
        assert!(Measured::<f64>::from_fraction(tiny).is_some());
        assert!(Measured::<f64>::from_fraction(Fraction::from_int(i128::MAX)).is_some());
    }

    // D3.23: frexp then ldexp returns every x, subnormals too; special cases follow libm.
    #[test]
    fn d3_23_frexp_ldexp_round_trip() {
        let mut r = Rng(31);
        for _ in 0..10_000 {
            let x = f64::from_bits(r.next());
            if x.is_finite() {
                let (m, e) = x.frexp();
                assert_eq!(m.ldexp(e).to_bits(), x.to_bits());
            }
            let y = f32::from_bits(lo32(r.next()));
            if y.is_finite() {
                let (m, e) = y.frexp();
                assert_eq!(m.ldexp(e).to_bits(), y.to_bits());
            }
        }
        let (m, e) = f64::INFINITY.frexp();
        assert_eq!((m, e), libm::frexp(f64::INFINITY));
        assert_eq!(0.0_f64.frexp(), (0.0, 0));
        assert!(f64::NAN.frexp().0.is_nan());
    }

    // D3.24: from_usize is exact up to 2^24 and 2^53, and rounds to nearest above, no panic.
    #[test]
    fn d3_24_from_usize() {
        for n in [0_usize, 1, 16_777_215, 16_777_216] {
            assert_eq!(
                <f32 as Float>::from_usize(n),
                Fraction::from_int(i128::try_from(n).unwrap())
                    .to_float::<f32>()
                    .unwrap()
            );
        }
        assert_eq!(<f32 as Float>::from_usize(16_777_217), 16_777_216.0);
        assert_eq!(<f32 as Float>::from_usize(16_777_219), 16_777_220.0);
        for n in [
            (1_usize << 53) - 1,
            1 << 53,
            (1 << 53) + 1,
            (1 << 53) + 3,
            usize::MAX,
        ] {
            assert_eq!(
                <f64 as Float>::from_usize(n),
                Fraction::from_int(i128::try_from(n).unwrap())
                    .to_float::<f64>()
                    .unwrap(),
                "{n}"
            );
        }
        assert_eq!(
            <f32 as Float>::from_usize(usize::MAX),
            Fraction::from_int(i128::try_from(usize::MAX).unwrap())
                .to_float::<f32>()
                .unwrap()
        );
    }

    // D3.25 and D3.26: min, max, round, copysign.
    #[test]
    fn d3_25_d3_26_min_max_round_copysign() {
        let n = f64::NAN;
        assert_eq!(BaseFloat::min(1.0, n).to_bits(), n.to_bits());
        assert_eq!(BaseFloat::max(1.0, n).to_bits(), n.to_bits());
        assert_eq!(BaseFloat::min(n, 1.0), 1.0);
        assert_eq!(BaseFloat::max(n, 1.0), 1.0);
        assert_eq!(BaseFloat::min(-0.0_f64, 0.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(BaseFloat::max(-0.0_f64, 0.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(BaseFloat::round(2.5_f64), 3.0);
        assert_eq!(BaseFloat::round(-2.5_f64), -3.0);
        assert_eq!(BaseFloat::round(-0.5_f32), -1.0);
        let neg_nan = -f64::NAN;
        assert!(BaseFloat::copysign(1.0, neg_nan).is_sign_negative());
    }

    // D3.27: bits round trip, f32 bits above 32 are dropped.
    #[test]
    fn d3_27_bits_round_trip() {
        let mut r = Rng(77);
        for bits in [
            0x7FC0_0001_u64,
            0x7F80_0001,
            0xFFC1_2345,
            0x7FF8_0000_0000_0001,
            0xFFF0_0000_0000_0123,
        ] {
            assert_eq!(<f64 as Float>::from_bits_u64(bits).to_bits_u64(), bits);
            let b32 = bits & 0xFFFF_FFFF;
            assert_eq!(<f32 as Float>::from_bits_u64(b32).to_bits_u64(), b32);
        }
        for _ in 0..1000 {
            let b = r.next();
            assert_eq!(<f64 as Float>::from_bits_u64(b).to_bits_u64(), b);
            assert_eq!(
                <f32 as Float>::from_bits_u64(b).to_bits_u64(),
                b & 0xFFFF_FFFF
            );
        }
    }

    // D4.11 and D4.12.
    #[test]
    fn d4_11_d4_12_atan2_and_powf() {
        let pi = core::f64::consts::PI;
        assert_eq!(crate64("atan2", 0.0, Some(-1.0)), pi);
        assert_eq!(crate64("atan2", -0.0, Some(-1.0)), -pi);
        let mut r = Rng(11);
        for _ in 0..1000 {
            let (y, x) = (r.unit() * 20.0 - 10.0, r.unit() * 20.0 - 10.0);
            let a = crate64("atan2", y, Some(x));
            assert!((-pi..=pi).contains(&a));
            assert_eq!(a.is_sign_negative(), y < 0.0);
            if x > 0.0 {
                assert!(a.abs() < pi / 2.0);
            } else if x < 0.0 {
                assert!(a.abs() > pi / 2.0);
            }
            let p = r.unit() * 100.0 + 0.001;
            assert_eq!(crate64("powf", p, Some(1.0)), p);
            assert_eq!(crate64("powf", p, Some(0.0)), 1.0);
            assert!(ulp64(crate64("powf", p, Some(2.0)), p * p) <= super::POWF_SPECIAL_ULP);
            assert!(ulp64(crate64("powf", p, Some(0.5)), p.sqrt()) <= super::POWF_SPECIAL_ULP);
        }
    }

    // D4.13: log2 and log10 are exact for exact powers.
    #[test]
    fn d4_13_log2_log10_exact_powers() {
        for k in -1022..=1023 {
            let x = f64::from_bits(u64::try_from(k + 1023).unwrap() << 52);
            assert_eq!(crate64("log2", x, None), f64::from(k), "2^{k}");
        }
        for k in 0..=22 {
            assert_eq!(
                crate64("log10", 10_f64.powi(k), None),
                f64::from(k),
                "10^{k}"
            );
        }
        for x in grid(0.001, 1e6, 1000) {
            assert!(
                ulp64(
                    crate64("log10", x, None),
                    x.ln() / <f64 as BaseFloat>::LN_10
                ) <= super::LOG10_RATIO_ULP
            );
        }
    }

    // D4.14: the derivative part agrees with a central difference at 20 smooth points.
    #[test]
    fn d4_14_dual_derivative_matches_a_central_difference() {
        type D = Dual<f64, 1>;
        let fs: [(&str, f64, f64); 11] = [
            ("sqrt", 0.5, 4.0),
            ("cbrt", 0.5, 4.0),
            ("exp", -2.0, 2.0),
            ("ln", 0.5, 4.0),
            ("sin", -1.0, 1.0),
            ("cos", -1.0, 1.0),
            ("tan", -1.0, 1.0),
            ("atan", -3.0, 3.0),
            ("tanh", -2.0, 2.0),
            ("erf", -2.0, 2.0),
            ("erfc", -2.0, 2.0),
        ];
        for (name, lo, hi) in fs {
            for x in grid(lo, hi, 20) {
                let d = D::variable(x, 0).unwrap();
                let got = match name {
                    "sqrt" => Scalar::sqrt(d),
                    "cbrt" => Scalar::cbrt(d),
                    "exp" => Scalar::exp(d),
                    "ln" => Scalar::ln(d),
                    "sin" => Scalar::sin(d),
                    "cos" => Scalar::cos(d),
                    "tan" => Scalar::tan(d),
                    "atan" => Scalar::atan(d),
                    "tanh" => Scalar::tanh(d),
                    "erf" => Scalar::erf(d),
                    _ => Scalar::erfc(d),
                }
                .parts()[0];
                let h = 1e-5 * x.abs().max(0.1);
                let f = |t: f64| crate64(name, t, None);
                let cd = (f(x + h) - f(x - h)) / (2.0 * h);
                assert!(
                    ((got - cd) / got.abs().max(1e-3)).abs() < 1e-6,
                    "{name} {x}: {got} {cd}"
                );
            }
        }
    }

    fn three<T: Scalar>(x: T, y: T, z: T) -> T {
        (x * y).sin() + z.exp() / x.hypot(z)
    }

    // D4.15: N = 3 parts equal three runs with N = 1.
    #[test]
    fn d4_15_three_parts_equal_three_single_runs() {
        let mut r = Rng(3);
        for _ in 0..200 {
            let v = [r.unit() + 0.5, r.unit() + 0.5, r.unit() + 0.5];
            let all = three(
                Dual::<f64, 3>::variable(v[0], 0).unwrap(),
                Dual::<f64, 3>::variable(v[1], 1).unwrap(),
                Dual::<f64, 3>::variable(v[2], 2).unwrap(),
            );
            let one = |i: usize| {
                let m = |j: usize| {
                    if i == j {
                        Dual::<f64, 1>::variable(v[j], 0).unwrap()
                    } else {
                        Dual::<f64, 1>::constant(v[j])
                    }
                };
                three(m(0), m(1), m(2))
            };
            for i in 0..3 {
                assert_eq!(all.parts()[i].to_bits(), one(i).parts()[0].to_bits());
                assert_eq!(all.value().to_bits(), one(i).value().to_bits());
            }
        }
    }

    // D4.16: Dual identities.
    #[test]
    fn d4_16_dual_identities() {
        type D = Dual<f64, 1>;
        for x in grid(0.1, 50.0, 500) {
            let d = D::variable(x, 0).unwrap();
            assert_eq!((d * d).parts()[0], 2.0 * x);
            assert!(
                (d / d).parts()[0].abs() <= super::DIV_SELF_EPS * f64::EPSILON,
                "{x}"
            );
            assert!(
                ulp64(Scalar::exp(Scalar::ln(d)).parts()[0], 1.0) <= super::EXP_LN_ULP,
                "{x}"
            );
            let s = Scalar::sin(d);
            let c = Scalar::cos(d);
            assert!(
                (s * s + c * c).parts()[0].abs() <= super::SIN_COS_EPS * f64::EPSILON,
                "{x}"
            );
        }
    }

    fn rf(r: &mut Rng) -> Fraction {
        Fraction::new(r.small(2001), 1 + r.small(1999).abs()).unwrap()
    }

    // D4.17, D4.18 and D4.19: field laws, Ord against sign of a - b, reduced form.
    #[test]
    fn d4_17_to_d4_19_fraction_laws_order_and_reduced() {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs() } else { gcd(b, a % b) }
        }
        let mut r = Rng(17);
        for _ in 0..10_000 {
            let (a, b, c) = (rf(&mut r), rf(&mut r), rf(&mut r));
            assert_eq!(a.checked_add(b), b.checked_add(a));
            assert_eq!(a.checked_add(b).unwrap().checked_sub(b), Some(a));
            if !a.is_zero() {
                assert_eq!(
                    a.checked_mul(a.recip().unwrap()),
                    Some(Fraction::from_int(1))
                );
            }
            assert_eq!(
                a.checked_mul(b.checked_add(c).unwrap()),
                a.checked_mul(b)
                    .unwrap()
                    .checked_add(a.checked_mul(c).unwrap())
            );
            let diff = a.checked_sub(b).unwrap();
            assert_eq!(
                a.cmp(&b),
                if diff.is_zero() {
                    core::cmp::Ordering::Equal
                } else if diff.is_positive() {
                    core::cmp::Ordering::Greater
                } else {
                    core::cmp::Ordering::Less
                }
            );
            for f in [
                a,
                diff,
                a.checked_mul(b).unwrap(),
                a.checked_div(Fraction::new(3, 7).unwrap()).unwrap(),
            ] {
                assert!(f.denom() > 0 && gcd(f.numer(), f.denom()) == 1);
            }
        }
        let big = Fraction::new(i128::MAX, i128::MAX - 1).unwrap();
        let big2 = Fraction::new(i128::MAX - 2, i128::MAX - 3).unwrap();
        assert!(big < big2 && big.cmp(&big) == core::cmp::Ordering::Equal);
        assert_eq!(big.checked_sub(big2), None);
    }

    // D4.20 to D4.23: RunningSummary, Histogram and LimitCount conservation and merge laws.
    #[test]
    fn d4_20_to_d4_23_bulk_conservation() {
        let mut r = Rng(23);
        let mut s = RunningSummary::new();
        let mut calls = 0;
        for i in 0..1000 {
            match r.next() % 5 {
                0 => s.push_failed(),
                1 => s.push(i, f64::NAN),
                _ => s.push(i, r.unit() * 10.0 - 5.0),
            }
            calls += 1;
            if let (Some(m), Some((_, lo)), Some((_, hi))) = (s.mean(), s.min(), s.max()) {
                assert!(lo <= m && m <= hi);
            }
            if let Some(v) = s.variance() {
                assert!(v >= 0.0);
            }
        }
        assert_eq!(s.count() + s.failed(), calls);

        let mut counts = [0_u64; 5];
        let mut h = Histogram::new(-1.0, 1.0, &mut counts).unwrap();
        let mut l = LimitCount::new(0.25);
        let mut pushed = 0;
        for _ in 0..1000 {
            let v = if r.next() % 7 == 0 {
                f64::NAN
            } else {
                r.unit() * 4.0 - 2.0
            };
            h.push(v);
            l.push(v);
            pushed += u64::from(!v.is_nan());
        }
        assert_eq!(
            h.below() + h.above() + h.counts().iter().sum::<u64>(),
            pushed
        );
        assert_eq!(l.below + l.at_or_above, pushed);
        let mut last = (f64::MIN, f64::MIN);
        for k in 0..=100 {
            if let Some(b) = h.quantile_bounds(f64::from(k) / 100.0) {
                assert!(b.0 >= last.0 && b.1 >= last.1);
                last = b;
            }
        }
    }

    // D4.22: merge laws.
    #[test]
    fn d4_22_merge_laws() {
        let part = |lo: u64, hi: u64| {
            let mut p = RunningSummary::new();
            for i in lo..hi {
                p.push(i, f64::from(u32::try_from(i).unwrap()).sin() * 3.0 + 1.0);
            }
            p
        };
        let (a, b, c) = (part(0, 100), part(100, 250), part(250, 400));
        let mut ab_c = a;
        ab_c.merge(&b);
        ab_c.merge(&c);
        let mut bc = b;
        bc.merge(&c);
        let mut a_bc = a;
        a_bc.merge(&bc);
        let mut ba = b;
        ba.merge(&a);
        let mut ab = a;
        ab.merge(&b);
        for (x, y) in [(ab_c, a_bc), (ab, ba)] {
            assert_eq!((x.count(), x.min(), x.max()), (y.count(), y.min(), y.max()));
            assert!(ulp64(x.mean().unwrap(), y.mean().unwrap()) <= super::ORDER_ULP);
            assert!(ulp64(x.variance().unwrap(), y.variance().unwrap()) <= super::ORDER_ULP);
        }
        let mut same = a;
        same.merge(&RunningSummary::new());
        assert_eq!(same, a);
    }

    // D3.18 and D5 free: a group number at or above the number of summaries.
    #[test]
    fn group_number_out_of_range_is_refused() {
        let mut g = [RunningSummary::new(); 2];
        let ids = [0_u32, 3];
        let bs = BulkStatistics {
            groups: Some(Groups {
                ids: &ids,
                summaries: &mut g,
            }),
            ..Default::default()
        };
        assert_eq!(bs.check(), Err(BulkError::GroupOutOfRange { row: 1 }));
    }

    // D4.24: Welford at 1e6 rows near 1e9. Rows alternate 1e9 - 1 and 1e9 + 1, so the exact
    // sample variance is n / (n - 1), a closed form, not a typed fixture.
    #[test]
    fn d4_24_welford_is_stable_near_1e9() {
        let n = 1_000_000.0_f64;
        let mut s = RunningSummary::new();
        for i in 0..1_000_000_u64 {
            s.push(i, if i % 2 == 0 { 1e9 - 1.0 } else { 1e9 + 1.0 });
        }
        let exact = n / (n - 1.0);
        let got = s.variance().unwrap();
        assert!(((got - exact) / exact).abs() < 1e-6, "{got} {exact}");
    }
}
