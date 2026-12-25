//! `tools/bibliography.py --check` fails, with the name, for each broken register on a small sample.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../tool_present/mod.rs"]
mod tool_present;

const SRC: &str = "pub struct T;\nimpl T {\n    /// Doc.\n    pub fn one(self) {}\n}\n";
const WORKS: &str =
    "[brent1973]\nkind = \"paper\"\nauthors = [\"Brent, R.\"]\ntitle = \"A title\"\nyear = 1973\n";
const METHOD: &str = "# Methods\n\n## One\n\nText.\n";
const DERIVED: &str =
    "[\"T::one\"]\nkind = \"derived\"\nmethod = \"docs/methods/t.md#one\"\nrefs = []\n";

/// A sample repository under the test folder. Each test has its own folder.
fn sample(name: &str, src: &str, works: &str, funcs: &str, gaps: &str, first: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("bibliography-{name}"));
    let _ = fs::remove_dir_all(&root);
    for dir in ["src", "docs/bibliography", "docs/methods"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("src/lib.rs"), src).unwrap();
    fs::write(root.join("docs/bibliography/works.toml"), works).unwrap();
    fs::write(root.join("docs/bibliography/functions.toml"), funcs).unwrap();
    fs::write(root.join("docs/bibliography/first-gaps.txt"), first).unwrap();
    fs::write(root.join("docs/missing-citations.txt"), gaps).unwrap();
    fs::write(root.join("docs/methods/t.md"), METHOD).unwrap();
    root
}

/// Runs the tool; `None` when python3 is missing, else (success, stderr).
fn run(root: &Path, mode: &str) -> Option<(bool, String)> {
    if !tool_present::tool_present("python3", "--version") {
        return None;
    }
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(mode)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// Writes the generated files, then checks.
fn written_check(root: &Path) -> Option<(bool, String)> {
    run(root, "--write")?;
    run(root, "--check")
}

fn fails_with(root: &Path, text: &str) {
    if let Some((ok, err)) = written_check(root) {
        assert!(
            !ok && err.contains(text),
            "wanted failure with {text:?}, got ok={ok} {err}"
        );
    }
}

#[test]
fn a_complete_sample_passes() {
    let root = sample("good", SRC, WORKS, DERIVED, "", "");
    if let Some((ok, err)) = written_check(&root) {
        assert!(ok, "{err}");
    }
}

#[test]
fn a_public_function_with_no_entry_fails_and_is_named() {
    let root = sample("noentry", SRC, WORKS, "", "", "");
    fails_with(&root, "T::one: public function with no entry");
}

#[test]
fn an_unread_function_must_be_in_the_gap_list() {
    let funcs = "[\"T::one\"]\nkind = \"published\"\nmethod = \"docs/methods/t.md#one\"\n\
        refs = [{work = \"brent1973\", locator = \"missing\", read = \"none\", role = \"formula\"}]\n";
    let root = sample("unread", SRC, WORKS, funcs, "", "");
    fails_with(
        &root,
        "T::one: not complete; add it to missing-citations.txt",
    );
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    let funcs = "[\"T::one\"]\nkind = \"published\"\nmethod = \"docs/methods/t.md#one\"\n\
        refs = [{work = \"brent1973\", locator = \"missing\", read = \"none\", role = \"formula\"}]\n";
    let root = sample("newgap", SRC, WORKS, funcs, "T::one\tnot read\n", "");
    fails_with(&root, "T::one: not in first-gaps.txt");
    let root = sample(
        "oldgap",
        SRC,
        WORKS,
        funcs,
        "T::one\tnot read\n",
        "T::one\n",
    );
    if let Some((ok, err)) = written_check(&root) {
        assert!(ok, "{err}");
    }
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let root = sample("complete", SRC, WORKS, DERIVED, "T::one\told\n", "T::one\n");
    fails_with(&root, "T::one: complete, so remove it");
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    let funcs = format!(
        "{DERIVED}\n[\"T::gone\"]\nkind = \"derived\"\nmethod = \"docs/methods/t.md#one\"\n"
    );
    let root = sample("gone", SRC, WORKS, &funcs, "", "");
    fails_with(&root, "T::gone: not a public function in src/");
}

#[test]
fn a_ref_to_an_unknown_work_fails() {
    let funcs = "[\"T::one\"]\nkind = \"published\"\nmethod = \"docs/methods/t.md#one\"\n\
        refs = [{work = \"nobody1\", locator = \"p. 1\", read = \"direct\", role = \"formula\"}]\n";
    let root = sample("nowork", SRC, WORKS, funcs, "", "");
    fails_with(&root, "nobody1");
}

#[test]
fn a_via_ref_without_via_and_a_direct_ref_without_locator_fail() {
    let via = "[\"T::one\"]\nkind = \"published\"\nmethod = \"docs/methods/t.md#one\"\n\
        refs = [{work = \"brent1973\", locator = \"p. 1\", read = \"via\", role = \"formula\"}]\n";
    fails_with(&sample("via", SRC, WORKS, via, "", ""), "needs `via`");
    let direct = "[\"T::one\"]\nkind = \"published\"\nmethod = \"docs/methods/t.md#one\"\n\
        refs = [{work = \"brent1973\", locator = \"missing\", read = \"direct\", role = \"formula\"}]\n";
    fails_with(
        &sample("locator", SRC, WORKS, direct, "", ""),
        "needs a locator",
    );
}

#[test]
fn a_missing_method_heading_fails() {
    let funcs = DERIVED.replace("#one", "#nothing");
    fails_with(
        &sample("heading", SRC, WORKS, &funcs, "", ""),
        "method must be",
    );
}

#[test]
fn a_hand_edited_generated_file_fails() {
    let root = sample("edited", SRC, WORKS, DERIVED, "", "");
    if run(&root, "--write").is_none() {
        return;
    }
    fs::write(root.join("docs/pages/bibliography.md"), "hand edit\n").unwrap();
    let (ok, err) = run(&root, "--check").unwrap();
    assert!(
        !ok && err.contains("differs from what --write gives"),
        "{err}"
    );
}

#[test]
fn the_register_of_this_crate_is_green() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if let Some((ok, err)) = run(&root, "--check") {
        assert!(ok, "{err}");
    }
}
