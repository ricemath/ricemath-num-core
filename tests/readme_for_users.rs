//! README.md is the crate page on crates.io: it must be written for Rust users.
use ricemath_core::Dual;

const README: &str = include_str!("../README.md");

/// Byte position of a heading line in the README, or `None`.
fn heading(name: &str) -> Option<usize> {
    let mut start = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(start);
        }
        start += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name_and_an_introduction() {
    assert_eq!(README.lines().next(), Some("# ricemath-core"));
    let intro = README.lines().nth(2).unwrap_or_default();
    assert!(intro.contains("number traits"), "intro: {intro}");
    assert!(README.contains("cargo add ricemath-core"));
}

#[test]
fn readme_headings_come_in_the_user_order() {
    let install = heading("## Install");
    let example = heading("## Example");
    let citations = heading("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    if let Some(other) = heading("## Other languages") {
        assert!(example < Some(other));
    }
}

#[test]
fn readme_has_no_factory_text() {
    for forbidden in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(forbidden), "README contains {forbidden:?}");
    }
}

/// Runnable copy of the README example (rustdoc also runs the README block in the gate).
#[test]
fn readme_example_runs() {
    fn dual_derivative_example() {
        let x = Dual::new(3.0_f32, [1.0]);
        let square = x * x;
        assert_eq!(square.value(), 9.0);
        assert_eq!(square.parts(), &[6.0]);
    }
    dual_derivative_example();
    for line in [
        "    let x = Dual::new(3.0_f32, [1.0]);",
        "    let square = x * x;",
        "    assert_eq!(square.value(), 9.0);",
        "    assert_eq!(square.parts(), &[6.0]);",
    ] {
        assert!(README.contains(line), "README example lost {line:?}");
    }
}
