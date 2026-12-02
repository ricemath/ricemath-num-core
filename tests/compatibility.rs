//! Compatibility examples compiled on the host and without std for thumb.
#![no_std]
use ricemath_core::{Dual, Float, Real, Scalar};

// Class 1: convert once into the f64 work type, then round once on return.
fn class_one<T: Real>(x: T) -> T {
    T::from_work(x.to_work() * x.to_work())
}
// Class 2: every operation uses the caller's type.
fn class_two<T: Scalar>(x: T) -> T {
    x * x
}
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
    // Reuse the committed oracle table; abs is exact at both precisions.
    for row in include_str!("fixtures/functions.tsv").lines() {
        let mut fields = row.split('\t');
        if fields.next() != Some("abs") {
            continue;
        }
        let kind = fields.next().ok_or("type")?;
        let input = fields.next().ok_or("input")?;
        let _other = fields.next();
        let expected = fields.next().ok_or("value")?;
        if kind == "f32" {
            assert_eq!(Scalar::abs(input.parse::<f32>()?).to_bits(), expected.parse::<f32>()?.to_bits());
        } else {
            assert_eq!(Scalar::abs(input.parse::<f64>()?).to_bits(), expected.parse::<f64>()?.to_bits());
        }
    }
    Ok(())
}

#[test]
fn package_contents_are_complete_and_private_free() -> Result<(), std::boxed::Box<dyn core::error::Error>> {
    let output = std::process::Command::new("cargo")
        .args(["package", "--list", "--offline", "--locked", "--allow-dirty"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success());
    let list = core::str::from_utf8(&output.stdout)?;
    for required in ["Cargo.toml", "src/lib.rs", "src/scalar.rs", "src/float.rs", "src/dual.rs", "src/rules.rs", "LICENSE-MIT", "LICENSE-APACHE", "README.md", "CHANGELOG.md", "NOTICE", "PROVENANCE.md", "docs/compatibility.md"] {
        assert!(list.lines().any(|path| path == required), "missing {required}");
    }
    for path in list.lines() {
        assert!(matches!(path, "Cargo.toml" | "Cargo.toml.orig" | "Cargo.lock" | "LICENSE-MIT" | "LICENSE-APACHE" | "README.md" | "CHANGELOG.md" | "NOTICE" | "PROVENANCE.md" | "docs/compatibility.md") || path.starts_with("src/"), "unexpected {path}");
        let content = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(if path == "Cargo.toml.orig" { "Cargo.toml" } else { path }))?;
        for private in ["/home/", "/Users/", "PRIVATE KEY", "ghp_", "github_pat_"] {
            assert!(!content.contains(private), "private content in {path}");
        }
    }
    Ok(())
}
