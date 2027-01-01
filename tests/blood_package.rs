//! Repository contracts for the native Blood package, without executing other programs.
use std::path::Path;

const WORKSPACE: &str = include_str!("../blood/workspace.blood");
const CORE: &str = include_str!("../blood/core/package.blood");
const CHECK: &str = include_str!("../blood/check/package.blood");
const SOURCE: &str = include_str!("../blood/core/measured.blood");
const NATIVE_TESTS: &str = include_str!("../blood/core/measured_tests.blood");
const BUGS: &str = include_str!("../blood/COMPILER-BUGS.md");

// Given the workspace, when inspected, then the library, checker, example and benchmarks are native and pinned.
#[test]
fn workspace_and_package_contracts() {
    assert_eq!(
        WORKSPACE.trim(),
        "Workspace { members: [\"core\", \"check\", \"example\", \"bench\"], toolchain: \"0.0.25\" }"
    );
    assert_eq!(
        CORE.trim(),
        "Package { name: \"ricemath_core\", version: \"0.1.3\", caps: [] }"
    );
    for field in [
        "entry: \"check.main\"",
        "deps: [Dep { name: \"ricemath_core\" }]",
        "caps: [.Env, .Fs, .Stdio]",
    ] {
        assert!(CHECK.contains(field), "missing {field}");
    }
    assert_eq!(
        include_str!("../blood/bench/package.blood").trim(),
        "Package { name: \"bench\", deps: [Dep { name: \"ricemath_core\" }], caps: [] }"
    );
    let ignored = include_str!("../.gitignore");
    for pattern in ["blood/.blood/", "blood/*/.blood/"] {
        assert!(ignored.lines().any(|line| line == pattern));
    }
    assert!(include_str!("../blood/check/check.blood").contains("pub fn main()"));
    let example = include_str!("../blood/example/package.blood");
    for field in [
        "entry: \"example.main\"",
        "deps: [Dep { name: \"ricemath_core\" }]",
        "caps: [.Stdio]",
    ] {
        assert!(example.contains(field), "missing {field}");
    }
}

// Given the Rust interface, when compared, then each method has a port or a documented omission.
#[test]
fn measured_interfaces_and_documented_limits() {
    let rust = include_str!("../src/measured.rs");
    for name in ["new", "exact", "value", "std_dev"] {
        assert!(rust.contains(&format!("fn {name}(")));
        assert!(SOURCE.contains(&format!("pub fn Measured.{name}(")));
        assert!(SOURCE.contains(&format!("pub fn Measured_f32.{name}_f32(")));
    }
    assert!(SOURCE.contains("new(value: f64, std_dev: f64)"));
    assert!(SOURCE.contains("new_f32(value: f32, std_dev: f32)"));
    assert!(SOURCE.contains("std_dev.is_finite() && std_dev >= 0.0"));
    assert!(SOURCE.contains("fail .BadStdDev { input: \"\" }"));
    for name in ["constant", "from_fraction"] {
        assert!(rust.contains(&format!("fn {name}(")));
        assert!(SOURCE.contains(&format!("// Not ported: {name}, {name}_f32:")));
        assert!(BUGS.contains(name));
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("blood/core");
    for unused in ["rules.blood", "scalar.blood", "float.blood"] {
        assert!(
            !root.join(unused).exists(),
            "unneeded generic/helper module {unused}"
        );
    }
}

// Given the concrete types, when inspected, then both precisions retain the Rust fields.
#[test]
fn measured_data_types() {
    for field in [
        "priv value: f64",
        "priv std_dev: f64",
        "priv value: f32",
        "priv std_dev: f32",
    ] {
        assert!(SOURCE.contains(field));
    }
    for item in [
        "WarningKind",
        "Warning",
        "Uncertain",
        "Uncertain_f32",
        "Unavailable",
        "UncertainError",
    ] {
        assert!(SOURCE.contains(item));
    }
    for payload in [
        "BadStdDev { input: str }",
        "BadCorrelation { reason: str }",
        "Unavailable(Unavailable)",
    ] {
        assert!(SOURCE.contains(payload));
    }
}

// Given the native test source, when inspected, then both precisions cover errors and edge bits.
#[test]
fn native_unit_coverage() {
    for case in [
        "measured constructors preserve f64 bits",
        "measured constructors preserve f32 bits",
        "new rejects every invalid f64 standard deviation",
        "new_f32 rejects every invalid f32 standard deviation",
        "new preserves f64 signed zero and accepts finite positive deviations",
        "new_f32 preserves f32 signed zero and accepts finite positive deviations",
        "exact and accessors preserve every f64 value including NaN payloads",
        "exact_f32 and accessors preserve every f32 value including NaN payloads",
        "error variants and warning fields preserve their payloads",
        "constructor failures propagate without changing their error",
    ] {
        assert!(NATIVE_TESTS.contains(&format!("test \"{case}\"")));
    }
    for prohibited in ["@skip", "@target", "@tag", "std.test.skip"] {
        assert!(!NATIVE_TESTS.contains(prohibited));
    }
    for edge in [
        "NEG_INFINITY",
        "INFINITY",
        "NAN",
        "MIN_POSITIVE",
        "MAX",
        "from_bits(1)",
        "-0.0",
        "to_bits()",
    ] {
        assert!(NATIVE_TESTS.contains(edge));
    }
}

fn check_native_folder(folder: &Path) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            assert_ne!(
                path.file_name().unwrap(),
                ".blood",
                "compiler store in source"
            );
            check_native_folder(&path);
            continue;
        }
        let in_blood_folder = path.parent().unwrap().file_name().unwrap() == "blood";
        let prose = [
            "COMPILER-BUGS.md",
            "README.md",
            "PERFORMANCE.md",
            "ANNOUNCEMENT.md",
        ];
        if in_blood_folder && prose.iter().any(|name| path.file_name().unwrap() == *name) {
            continue;
        }
        assert_eq!(path.extension().unwrap(), "blood", "{}", path.display());
        let text = std::fs::read_to_string(&path).unwrap();
        let code: String = text
            .lines()
            .map(|line| line.split("//").next().unwrap())
            .collect();
        for forbidden in ["extern ", "ffi:", "std.os.", "std.test.TrapChild"] {
            assert!(!code.contains(forbidden), "{}: {forbidden}", path.display());
        }
        if path.parent().unwrap().ends_with("core") && path.file_name().unwrap() != "package.blood"
        {
            assert!(text.starts_with("namespace ricemath_core\n"));
            for name in [
                "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos",
                "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "cbrt",
                "hypot", "erf", "erfc",
            ] {
                assert!(
                    !code.contains(&format!(".{name}(")),
                    "{}: {name}",
                    path.display()
                );
            }
            if !path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("_tests.blood")
            {
                assert!(!code.contains("std.sys."));
            }
        }
    }
}

// Given Blood sources, when inspected, then implementation and linkage restrictions hold.
#[test]
fn native_blood_restrictions() {
    check_native_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("blood"));
}

// Given the fault record, when inspected, then it explains each limit with a complete reproduction.
#[test]
fn compiler_fault_record() {
    assert!(BUGS.starts_with("# Compiler faults and language limits\n\n"));
    assert!(!BUGS.contains("<!-- user-page -->"));
    for part in [
        "Reproducer",
        "package.blood",
        "Commands",
        "Compiler",
        "Platform",
        "Expected",
        "Actual",
        "Workaround",
        "Notes",
        "attempted sizes",
    ] {
        assert!(BUGS.contains(part), "missing {part}");
    }
    for limit in ["i128", "const fn", "panic", "type Field"] {
        assert!(BUGS.contains(limit));
    }
    assert!(BUGS.contains("blood 0.0.25 (store vintage #e480e909)"));
}

// Given package tests, when run, then they only inspect repository files and finish without services.
#[test]
fn package_guardrails() {
    assert!(!SOURCE.contains("std.sys."));
    assert!(!NATIVE_TESTS.contains("std.sys."));
    assert!(!NATIVE_TESTS.contains("loop"));
    assert!(!NATIVE_TESTS.contains("while"));
}

// Given the replay contract, when inspected, then fresh Rust output is its only result oracle.
#[test]
fn reference_replay_contract() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let example = std::fs::read_to_string(root.join("examples/blood_table.rs")).unwrap();
    assert!(!example.contains("include_str!"));
    assert!(!example.contains("std::fs"));
    for method in ["new", "exact", "value", "std_dev"] {
        assert!(example.contains(&format!("Measured::{method}")));
    }
    let check = include_str!("../blood/check/check.blood");
    for contract in [
        "expected_keys",
        "seen",
        "compare_table",
        "ERROR: the Blood functions and the table",
    ] {
        assert!(check.contains(contract), "missing {contract}");
    }
}
