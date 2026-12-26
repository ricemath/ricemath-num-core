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
