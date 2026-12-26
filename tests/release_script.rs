//! The release check script expands its optional argument array safely under `set -u`, as bash 3.2 (macOS) needs.
mod tool_present;

use std::process::Command;

fn script_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tools/release/release_ci_test.sh"
    );
    std::fs::read_to_string(path).expect("the release script is readable")
}

#[test]
fn release_script_has_no_bare_args_expansion() {
    let text = script_text();
    // The guarded form contains the bare text too; remove it before looking for a bare use.
    let unguarded = text.replace("${args[@]+\"${args[@]}\"}", "");
    assert!(
        !unguarded.contains("\"${args[@]}\""),
        "a bare \"${{args[@]}}\" fails under set -u on bash 3.2 when args is empty"
    );
    assert!(text.contains("${args[@]+\"${args[@]}\"}"));
}

#[test]
fn release_script_argument_expansion_works_under_set_u() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    // The same expansion as the script, with an empty and a filled argument list.
    let snippet = r#"
set -euo pipefail
args=()
set -- ${args[@]+"${args[@]}"}
echo "empty:$#"
args=(--target riscv64gc-unknown-linux-gnu)
set -- ${args[@]+"${args[@]}"}
echo "filled:$#:$1:$2"
"#;
    let output = Command::new("bash")
        .args(["-c", snippet])
        .output()
        .expect("bash runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "empty:0\nfilled:2:--target:riscv64gc-unknown-linux-gnu\n"
    );
}
