//! Dual functions against the oracle, plain bits, special cases and trait bounds.
use ricemath_core::{Dual, Float, Real, Scalar};

type R<A = ()> = Result<A, Box<dyn core::error::Error>>;
/// The one relative bound for f64 (fixture scale: abs(expected), or 1 at zero).
const F64_BOUND: f64 = 1e-12;
/// The one relative bound for f32.
const F32_BOUND: f64 = 1e-5;
const UNARY: [&str; 22] = [
    "abs", "sqrt", "cbrt", "exp", "exp_m1", "ln", "ln_1p", "log2", "log10", "sin", "cos", "tan",
    "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "erf",
];
const BINARY: [&str; 3] = ["atan2", "hypot", "powf"];

fn apply<S: Scalar>(name: &str, x: S, y: S) -> S {
    match name {
        "abs" => x.abs(),
        "sqrt" => x.sqrt(),
        "cbrt" => x.cbrt(),
        "exp" => x.exp(),
        "exp_m1" => x.exp_m1(),
        "ln" => x.ln(),
        "ln_1p" => x.ln_1p(),
        "log2" => x.log2(),
        "log10" => x.log10(),
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "asin" => x.asin(),
        "acos" => x.acos(),
        "atan" => x.atan(),
        "sinh" => x.sinh(),
        "cosh" => x.cosh(),
        "tanh" => x.tanh(),
        "asinh" => x.asinh(),
        "acosh" => x.acosh(),
        "atanh" => x.atanh(),
        "erf" => x.erf(),
        "erfc" => x.erfc(),
        "atan2" => x.atan2(y),
        "hypot" => x.hypot(y),
        _ => x.powf(y),
    }
}

fn check_bound(actual: f64, expected: f64, bound: f64, what: &str) {
    if expected.is_nan() {
        assert!(actual.is_nan(), "{what}: {actual} should be NaN");
    } else {
        let scale = if expected == 0.0 { 1.0 } else { expected.abs() };
        assert!(
            (actual - expected).abs() <= bound * scale,
            "{what}: {actual} != {expected}"
        );
    }
}

fn oracle<T: Float<Work = f64>>(bound: f64, kind: &str) -> R {
    let seeds_x = [2.0, 0.0, -0.5];
    let seeds_y = [0.25, 0.0, 3.0];
    let mut rows = 0;
    for line in include_str!("fixtures/functions.tsv").lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let name = f[0];
        if f.len() < 7
            || f[1] != kind
            || !(UNARY.contains(&name) || BINARY.contains(&name) || name == "erfc")
        {
            continue;
        }
        let binary = BINARY.contains(&name);
        let x = T::from_f64(f[2].parse()?);
        let y = if binary {
            T::from_f64(f[3].parse()?)
        } else {
            T::ZERO
        };
        let parse = |s: &str| s.parse::<f64>().unwrap_or(0.0);
        let (dx, dy) = (parse(f[5]), if f[6] == "-" { 0.0 } else { parse(f[6]) });
        let exp_x = f[5] == "nan";
        let exp_y = f[6] == "nan";
        let sx = seeds_x.map(T::from_f64);
        let sy = if name == "powf" {
            [T::ZERO; 3]
        } else {
            seeds_y.map(T::from_f64)
        };
        let result = apply(name, Dual::new(x, sx), Dual::new(y, sy));
        for k in 0..3 {
            let mut expected = 0.0;
            let mut nan = false;
            for (seed, d, undefined) in [
                (seeds_x[k], dx, exp_x),
                (if name == "powf" { 0.0 } else { seeds_y[k] }, dy, exp_y),
            ] {
                if seed != 0.0 {
                    nan |= undefined;
                    expected += d * seed;
                }
            }
            let part = result.parts()[k].to_f64();
            if seeds_x[k] == 0.0 && (!binary || name == "powf") {
                assert_eq!(part.to_bits(), 0.0_f64.to_bits(), "{name} inactive part");
            } else {
                let expected = if nan { f64::NAN } else { expected };
                check_bound(
                    part,
                    expected,
                    bound,
                    &format!("{name} {kind} {x:?} {y:?} part {k}"),
                );
            }
        }
        rows += 1;
    }
    assert!(rows > 150);
    Ok(())
}

#[test]
fn dual_functions_match_independent_derivatives() -> R {
    oracle::<f32>(F32_BOUND, "f32")?;
    oracle::<f64>(F64_BOUND, "f64")
}

fn bits<T: Float<Work = f64>>(edges: &[f64]) {
    for name in UNARY.iter().chain(&BINARY).chain(&["erfc"]) {
        for &a in edges {
            for &b in edges {
                let (x, y) = (T::from_f64(a), T::from_f64(b));
                let dual = apply(
                    name,
                    Dual::new(x, [T::ONE, T::ZERO]),
                    Dual::new(y, [T::ZERO, T::ONE]),
                );
                assert_eq!(
                    dual.value().to_bits_u64(),
                    apply(name, x, y).to_bits_u64(),
                    "{name}({a}, {b})"
                );
            }
        }
    }
}

#[test]
fn dual_values_have_the_same_bits_as_plain_floats() {
    let edges = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -2.5,
        3.0,
        20.0,
        1e20,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    bits::<f32>(&edges);
    bits::<f64>(&edges);
}

fn one<T: Float<Work = f64>>(name: &str, x: f64, y: f64) -> [f64; 2] {
    let d = apply(
        name,
        Dual::new(T::from_f64(x), [T::ONE, T::ZERO]),
        Dual::new(T::from_f64(y), [T::ZERO, T::ONE]),
    );
    d.parts().map(Float::to_f64)
}

fn undefined<T: Float<Work = f64>>() {
    for (name, x) in [
        ("abs", 0.0),
        ("sqrt", 0.0),
        ("cbrt", 0.0),
        ("ln", 0.0),
        ("ln", f64::INFINITY),
        ("ln_1p", -1.0),
        ("log2", 0.0),
        ("log10", 0.0),
        ("asin", 1.0),
        ("asin", -1.0),
        ("acos", 1.0),
        ("acos", -1.0),
        ("acosh", 1.0),
        ("atanh", 1.0),
        ("atanh", -1.0),
    ] {
        let p = one::<T>(name, x, 0.0);
        assert!(p[0].is_nan(), "{name}({x})");
        assert_eq!(p[1], 0.0, "{name} inactive");
    }
    for (name, x, y) in [
        ("atan2", 0.0, 0.0),
        ("atan2", 0.0, -1.0),
        ("atan2", -0.0, -1.0),
        ("hypot", 0.0, 0.0),
    ] {
        assert!(
            one::<T>(name, x, y).iter().all(|p| p.is_nan()),
            "{name}({x}, {y})"
        );
    }
    assert_eq!(one::<T>("atan2", 0.0, 2.0), [0.5, 0.0]);
    assert_eq!(one::<T>("hypot", 0.0, 2.0), [0.0, 1.0]);
    for (name, x) in [("exp", 0.5), ("sin", 0.5), ("sqrt", 4.0), ("erfc", 0.5)] {
        assert!(one::<T>(name, x, 0.0).iter().all(|p| p.is_finite()));
    }
}

#[test]
fn undefined_derivatives_are_nan_and_inactive_parts_are_zero() {
    undefined::<f32>();
    undefined::<f64>();
}

fn power<T: Float<Work = f64>>() {
    let d = |x: f64, y: f64, active: bool| {
        let e = Dual::new(
            T::from_f64(y),
            [T::ZERO, if active { T::ONE } else { T::ZERO }],
        );
        let r = Dual::new(T::from_f64(x), [T::ONE, T::ZERO]).powf(e);
        r.parts().map(Float::to_f64)
    };
    assert!(d(0.0, 0.9, false)[0].is_nan());
    assert_eq!(d(0.0, 1.0, false), [1.0, 0.0]);
    assert!(d(0.0, 1.0, true)[0].is_nan());
    assert_eq!(d(0.0, 2.0, false), [0.0, 0.0]);
    assert_eq!(d(0.0, 0.0, false), [0.0, 0.0]);
    assert_eq!(d(2.0, 3.0, false), [12.0, 0.0]);
    assert_eq!(d(-2.0, 3.0, false), [12.0, 0.0]);
    let p = d(2.0, 3.0, true);
    assert_eq!(p[0], 12.0);
    check_bound(p[1], 8.0 * core::f64::consts::LN_2, 1e-5, "exponent");
    assert!(d(-2.0, 3.0, true)[1].is_nan());
    assert!(d(0.0, 2.0, true)[1].is_nan());
    assert!(d(2.0, 3.0, false).iter().all(|p| !p.is_nan()));
}

#[test]
fn powf_boundaries_and_constant_exponent_are_correct() {
    power::<f32>();
    power::<f64>();
}

fn scalar_caller<T: Scalar>(x: T) -> T {
    x.sin() * x.exp() + T::HALF
}
fn real_caller<T: Real>(x: T) -> T {
    scalar_caller(x).atan2(x.hypot(T::ONE))
}

#[test]
fn plain_and_dual_callers_compile_on_both_bounds() {
    let (a, b) = (1.5_f64, 1.5_f32);
    assert_eq!(scalar_caller(Dual::new(a, [1.0])).value(), scalar_caller(a));
    assert_eq!(scalar_caller(Dual::new(b, [1.0])).value(), scalar_caller(b));
    assert_eq!(real_caller(Dual::new(a, [1.0])).value(), real_caller(a));
    assert_eq!(real_caller(Dual::new(b, [1.0])).value(), real_caller(b));
}
