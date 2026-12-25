//! Independent oracle fixture coverage and integrity checks.

mod tool_present;

const FUNCTIONS: [&str; 30] = [
    "abs", "sqrt", "cbrt", "exp", "exp_m1", "ln", "ln_1p", "log2", "log10", "sin", "cos", "tan",
    "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "hypot",
    "powf", "erf", "erfc", "add", "sub", "mul", "div",
];

fn coverage<'a>(lines: &(impl Iterator<Item = &'a str> + Clone)) -> Result<(), &'static str> {
    for name in FUNCTIONS {
        for kind in ["f32", "f64"] {
            if !lines.clone().any(|line| {
                let mut fields = line.split('\t');
                fields.next() == Some(name) && fields.next() == Some(kind)
            }) {
                return Err(name);
            }
        }
    }
    Ok(())
}

fn fixture() -> std::io::Result<String> {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/functions.tsv"
    ))
}

#[test]
fn fixture_has_every_function_and_both_types() -> Result<(), Box<dyn core::error::Error>> {
    let data = fixture()?;
    assert_eq!(coverage(&data.lines()), Ok(()));
    for line in data.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let mut fields = line.split('\t');
        let name = fields.next().ok_or("missing name")?;
        let kind = fields.next().ok_or("missing type")?;
        assert!(FUNCTIONS.contains(&name), "unknown function {name}");
        assert!(["f32", "f64"].contains(&kind));
        let x: f64 = fields.next().ok_or("missing x")?.parse()?;
        let y = fields.next().ok_or("missing y")?;
        let value: f64 = fields.next().ok_or("missing value")?.parse()?;
        assert!(x.is_finite() || name == "ln" && x == f64::INFINITY);
        assert!(y == "-" || y.parse::<f64>()?.is_finite());
        assert!(value.is_finite() || name == "ln" && !value.is_nan());
        let binary = ["atan2", "hypot", "powf", "add", "sub", "mul", "div"].contains(&name);
        assert_eq!(y != "-", binary);
        if kind == "f32" {
            assert!(value.is_infinite() || value.to_string().parse::<f32>()?.is_finite());
        }
        for index in 0..2 {
            let derivative = fields.next().ok_or("missing derivative")?;
            assert_eq!(derivative == "-", index == 1 && (!binary || name == "powf"));
            assert!(
                derivative == "-" || derivative == "nan" || derivative.parse::<f64>()?.is_finite()
            );
        }
        assert!(fields.next().is_none());
    }
    Ok(())
}

#[test]
fn coverage_check_rejects_a_missing_function() -> Result<(), Box<dyn core::error::Error>> {
    let data = fixture()?;
    for name in FUNCTIONS {
        for kind in ["f32", "f64"] {
            let incomplete = data.lines().filter(|line| {
                let mut fields = line.split('\t');
                !(fields.next() == Some(name) && fields.next() == Some(kind))
            });
            assert_eq!(coverage(&incomplete), Err(name));
        }
    }
    assert_eq!(
        coverage(
            &data
                .lines()
                .filter(|line| !line.starts_with("abs\t"))
                .chain(["abz\tf32"])
        ),
        Err("abs")
    );
    Ok(())
}

#[test]
fn undefined_derivatives_are_marked() -> Result<(), Box<dyn core::error::Error>> {
    let data = fixture()?;
    for kind in ["f32", "f64"] {
        for name in ["abs", "sqrt", "cbrt", "ln", "hypot", "powf"] {
            let mut found_zero = false;
            let mut found_infinity = false;
            for line in data.lines() {
                let mut fields = line.split('\t');
                if fields.next() != Some(name) || fields.next() != Some(kind) {
                    continue;
                }
                let x: f64 = fields.next().ok_or("missing x")?.parse()?;
                let y = fields.next().ok_or("missing y")?;
                if x != 0.0 && !(name == "ln" && x == f64::INFINITY) {
                    continue;
                }
                if name == "hypot" && y.parse::<f64>()? != 0.0 {
                    continue;
                }
                if name == "powf" {
                    assert!((y.parse::<f64>()? - 0.9).abs() < f64::from(f32::EPSILON));
                }
                let _value = fields.next().ok_or("missing value")?;
                assert_eq!(fields.next(), Some("nan"));
                assert_eq!(
                    fields.next(),
                    Some(if name == "hypot" { "nan" } else { "-" })
                );
                if x == 0.0 {
                    found_zero = true;
                } else {
                    found_infinity = true;
                }
            }
            assert!(found_zero, "missing undefined {name} {kind}");
            if name == "ln" {
                assert!(found_infinity, "missing ln infinity {kind}");
            }
        }
    }
    Ok(())
}

#[test]
fn fixture_hash_matches_manifest() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present::tool_present("python3", "--version") {
        return Ok(());
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import pathlib, runpy, tempfile
check = runpy.run_path('tools/check_fixtures.py')
check['main']()
for line in pathlib.Path('tests/fixtures/MANIFEST').read_text().splitlines():
    digest, rows, rel = line.split()
    if rel != 'tests/fixtures/functions.tsv':
        continue
    with tempfile.TemporaryDirectory() as directory:
        path = pathlib.Path(directory) / 'changed.tsv'
        data = bytearray(pathlib.Path(rel).read_bytes())
        data[-2] ^= 1
        path.write_bytes(data)
        errors = check['check_file'](str(path), digest, rows)
        assert any('sha256 differs' in error for error in errors), errors
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
