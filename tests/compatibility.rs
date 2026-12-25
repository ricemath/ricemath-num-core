//! Compatibility examples compiled on the host and without std for thumb.
#![no_std]
#[cfg(test)]
use ricemath_core::Float;
use ricemath_core::{Dual, Fraction, Real, Scalar};
#[cfg(test)]
mod tool_present;

/// Class 1: convert once into the f64 work type, then round once on return.
fn class_one<T: Real>(x: T) -> T {
    T::from_work(x.to_work() * x.to_work())
}
/// Class 2: every operation uses the caller's type.
fn class_two<T: Scalar>(x: T) -> T {
    x * x
}
/// A `const` fraction builds with Rust 1.85 for a microcontroller target.
const THIRD: Option<Fraction> = Fraction::new(1, 3);
const _: () = assert!(THIRD.is_some());
const _: fn(f32) -> f32 = class_one::<f32>;
const _: fn(Dual<f32, 1>) -> Dual<f32, 1> = class_one::<Dual<f32, 1>>;
const _: fn(f32) -> f32 = class_two::<f32>;
const _: fn(Dual<f32, 1>) -> Dual<f32, 1> = class_two::<Dual<f32, 1>>;

#[cfg(test)]
extern crate std;

#[test]
fn sealed_bounds_keep_existing_callers_valid() {
    fn float<T: Float>(x: T) -> f64 {
        x.to_f64()
    }
    assert_eq!(float(class_one(class_two(2.0_f32))), 16.0);
    assert_eq!(float(class_one(class_two(2.0_f64))), 16.0);
    assert_eq!(class_one(Dual::new(2.0_f32, [1.0])).parts(), &[4.0]);
    assert_eq!(class_one(Dual::new(2.0_f64, [1.0])).parts(), &[4.0]);
    assert_eq!(class_two(Dual::new(2.0_f32, [1.0])).parts(), &[4.0]);
    assert_eq!(class_two(Dual::new(2.0_f64, [1.0])).parts(), &[4.0]);
    assert!(include_str!("../docs/compatibility.md").contains("Class 1"));
}

#[test]
fn no_std_example_values_are_correct() {
    assert_eq!(class_two(3.0_f32).to_bits(), 9.0_f32.to_bits());
    let result = class_two(Dual::new(3.0_f32, [1.0]));
    assert_eq!(result.value().to_bits(), 9.0_f32.to_bits());
    assert_eq!(result.parts(), &[6.0]);
    let result = class_one(Dual::new(3.0_f32, [1.0]));
    assert_eq!(result.value().to_bits(), 9.0_f32.to_bits());
    assert_eq!(result.parts(), &[6.0]);
}

#[test]
fn same_bits_with_both_libm_feature_sets() -> Result<(), std::boxed::Box<dyn core::error::Error>> {
    use std::io::Write;
    let mut table = std::vec::Vec::new();
    macro_rules! apply {
        ($x:ident, $y:ident, $name:expr; $($unary:ident),*; $($binary:ident),*) => {
            match $name {
                $(stringify!($unary) => Scalar::$unary($x),)*
                $(stringify!($binary) => Scalar::$binary($x, $y),)*
                "add" => $x + $y, "sub" => $x - $y,
                "mul" => $x * $y, "div" => $x / $y,
                _ => return Err("unknown oracle operation".into()),
            }
        };
    }
    macro_rules! record {
        ($t:ty, $x:expr, $y:expr, $name:expr) => {{
            let (x, y): ($t, $t) = ($x, $y);
            let value = apply!(x, y, $name; abs, sqrt, cbrt, exp, exp_m1, ln, ln_1p, log2, log10,
                sin, cos, tan, asin, acos, atan, sinh, cosh, tanh, asinh, acosh,
                atanh, erf, erfc; atan2, hypot, powf);
            // The oracle marks NaNs without a sign or payload. Exact edge bits
            // are checked against each build's direct libm by float_bits.rs.
            if value.is_nan() {
                writeln!(table, "nan")?;
            } else {
                writeln!(table, "{:x}", value.to_bits())?;
            }
            value
        }};
    }
    for row in include_str!("fixtures/functions.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
        .skip(1)
    {
        let mut fields = row.split('\t');
        let name = fields.next().ok_or("operation")?;
        let kind = fields.next().ok_or("type")?;
        let input = fields.next().ok_or("input")?;
        let other = fields.next().ok_or("other")?;
        let expected = fields.next().ok_or("value")?;
        let other = if other == "-" { "0" } else { other };
        if kind == "f32" {
            let actual = record!(f32, input.parse()?, other.parse()?, name);
            if name == "abs" {
                assert_eq!(actual.to_bits(), expected.parse::<f32>()?.to_bits());
            }
        } else {
            let actual = record!(f64, input.parse()?, other.parse()?, name);
            if name == "abs" {
                assert_eq!(actual.to_bits(), expected.parse::<f64>()?.to_bits());
            }
        }
    }
    for name in [
        "abs", "sqrt", "exp", "ln", "sin", "cos", "erf", "erfc", "atan2", "hypot", "powf",
    ] {
        for x in [
            0.0,
            -0.0,
            f64::from_bits(1),
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            let _ = record!(f64, x, -0.0, name);
        }
        for x in [
            0.0,
            -0.0,
            f32::from_bits(1),
            f32::MAX,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            let _ = record!(f32, x, -0.0, name);
        }
    }
    if let Some(path) = std::env::var_os("NUMCORE_BIT_TABLE") {
        std::fs::write(path, table)?;
    }
    Ok(())
}

#[test]
fn package_contents_are_complete_and_private_free()
-> Result<(), std::boxed::Box<dyn core::error::Error>> {
    if !tool_present::tool_present("cargo", "--version") {
        return Ok(());
    }
    let output = std::process::Command::new("cargo")
        .args([
            "package",
            "--list",
            "--offline",
            "--locked",
            "--allow-dirty",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success());
    let list = core::str::from_utf8(&output.stdout)?;
    for required in [
        "Cargo.toml",
        "src/lib.rs",
        "src/scalar.rs",
        "src/float.rs",
        "src/dual.rs",
        "src/rules.rs",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "README.md",
        "CHANGELOG.md",
        "NOTICE",
        "PROVENANCE.md",
        "docs/compatibility.md",
    ] {
        assert!(
            list.lines().any(|path| path == required),
            "missing {required}"
        );
    }
    for path in list.lines() {
        assert!(
            matches!(
                path,
                "Cargo.toml"
                    | "Cargo.toml.orig"
                    | "Cargo.lock"
                    | ".cargo_vcs_info.json"
                    | "LICENSE-MIT"
                    | "LICENSE-APACHE"
                    | "README.md"
                    | "CHANGELOG.md"
                    | "NOTICE"
                    | "PROVENANCE.md"
                    | "docs/compatibility.md"
            ) || path.starts_with("src/"),
            "unexpected {path}"
        );
        if path == ".cargo_vcs_info.json" {
            continue;
        }
        let content = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(if path == "Cargo.toml.orig" {
                "Cargo.toml"
            } else {
                path
            }),
        )?;
        for private in ["/home/", "/Users/", "PRIVATE KEY", "ghp_", "github_pat_"] {
            assert!(!content.contains(private), "private content in {path}");
        }
    }
    Ok(())
}
