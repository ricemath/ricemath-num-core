"""Enforce fresh offline native Blood execution and Rust reference replay."""

import argparse
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
DIAGNOSTIC = "ERROR: the Blood functions and the table"


def code_only(source: str) -> str:
    """Strip comments while retaining quoted manifest values and line boundaries."""
    pattern = r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*[\s\S]*?\*/'
    return re.sub(pattern, lambda m: m[0] if m[0].startswith('"') else "\n", source)


def compact(source: str) -> str:
    """Ignore layout without altering whitespace within quoted manifest values."""
    return "".join(re.findall(r'"(?:\\.|[^"\\])*"|[^\s]', code_only(source)))


def check_native_code(path: Path, folder: Path, tokens: str) -> None:
    """Reject foreign linkage, system access and prohibited standard mathematics."""
    forbidden = [r"\bextern\b"]
    if path.name == "package.blood":
        forbidden.append(r"\bffi\s*:")
    if path.is_relative_to(folder / "core"):
        forbidden.append(r"\b(?:" + "|".join(MATH) + r")\s*\(")
        if not path.name.endswith("_tests.blood"):
            forbidden.append(r"\bstd\s*\.\s*sys\s*\.")
    for pattern in forbidden:
        if re.search(pattern, tokens):
            msg = f"{path}: forbidden native source: {pattern}"
            raise ValueError(msg)


def check_sources(root: Path) -> int:
    """Check native manifests and sources, returning the declared test count."""
    folder = root / "blood"
    workspace = folder / "workspace.blood"
    expected = 'Workspace { members: ["core", "check"], toolchain: "0.0.25" }'
    if compact(workspace.read_text()) != compact(expected):
        msg = f"{workspace}: expected {expected}"
        raise ValueError(msg)
    version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
    core = folder / "core/package.blood"
    expected = f'Package {{ name: "ricemath_core", version: "{version}", caps: [] }}'
    if compact(core.read_text()) != compact(expected):
        msg = f"{core}: expected {expected}; no dependencies or ffi"
        raise ValueError(msg)
    count = 0
    for path in sorted(folder.rglob("*.blood")):
        if ".blood" in path.relative_to(folder).parts:
            continue
        code = code_only(path.read_text())
        # Strings are data, except manifest keys/values checked above.
        tokens = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)
        check_native_code(path, folder, tokens)
        count += len(re.findall(r'^\s*test\s+"', code, re.MULTILINE))
    if count == 0:
        msg = f"{folder}: no native source tests"
        raise ValueError(msg)
    return count


def check_dual_sources(root: Path) -> None:
    """Account for every dual API while its const-generic type is unavailable."""
    names = ["new", "constant", "variable", "parts", "value", "chain", "chain2"]
    rust = (root / "src/dual.rs").read_text()
    declarations = re.findall(r"pub (?:const )?fn (\w+)\(", rust)
    if declarations != names:
        msg = "dual Rust declaration inventory changed; review Blood coverage"
        raise ValueError(msg)
    path = root / "blood/core/dual.blood"
    source = path.read_text()
    omissions = re.findall(r"^// Not ported: (\w+): ([^\n]*\S) *$", source, re.MULTILINE)
    expected = [variant for name in names for variant in (name, name + "_f32")]
    if [name for name, _ in omissions] != expected:
        msg = f"{path}: each dual function needs its own precision-specific reason"
        raise ValueError(msg)
    # No body can faithfully receive Dual<T, N> until the type is expressible.
    # Keep omissions at the module head and forbid a substitute implementation.
    if code_only(source).strip() != "namespace ricemath_core":
        msg = f"{path}: unported dual methods must have no substitute implementation"
        raise ValueError(msg)
    print("blood dual: 7 dual functions, 14 precision-specific omissions", flush=True)


def check_summary(output: str, expected: int) -> None:
    """Require one live summary proving every source test ran successfully."""
    pattern = (
        r"\bpicked=(\d+) executed=(\d+) passed=(\d+) "
        r"failed=(\d+) skipped=(\d+) refused=(\d+)\b"
    )
    summaries = re.findall(pattern, output)
    if (
        expected <= 0
        or len(summaries) != 1
        or tuple(map(int, summaries[0])) != (expected, expected, expected, 0, 0, 0)
        or re.search(r"\bcached=", output)
    ):
        msg = f"blood test: expected fresh picked=executed=passed={expected}, no failures or skips"
        raise ValueError(msg)


def limited(args: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    """Run with the same memory, scheduling and offline constraints for every call."""
    environment = os.environ | {
        "BLOOD_TOOLCHAIN_AUTO": "0",
        "BLOOD_OFFLINE": "1",
        "BLOOD_GATE_COUNT": str(len(args)),
    }
    environment.update({f"BLOOD_GATE_ARG_{i}": value for i, value in enumerate(args)})
    return subprocess.run(
        [
            "/bin/bash",
            "-c",
            (
                "args=(); for ((i=0; i<BLOOD_GATE_COUNT; i++)); do "
                'key=BLOOD_GATE_ARG_$i; args+=("${!key}"); done; '
                'ulimit -v 8388608 && exec nice -n 10 "${args[@]}"'
            ),
        ],
        cwd=cwd,
        env=environment,
        text=True,
        capture_output=True,
        check=False,
    )


def checked(args: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    """Forward live process output and reject a failed command."""
    result = limited(args, cwd)
    print(result.stdout, end="", flush=True)
    print(result.stderr, end="", file=sys.stderr, flush=True)
    if result.returncode:
        msg = f"blood command failed ({result.returncode}): {' '.join(args)}"
        raise ValueError(msg)
    return result


def replay(root: Path, target: Path) -> None:
    """Compare the pristine table and prove three independent fault detections."""
    table = target / "table.tsv"
    original = table.read_text()
    lines = original.splitlines()
    program = str(target / "replay")
    result = checked([program, str(table)], root)
    if not lines or result.stdout != f"Compared {len(lines)} lines\n":
        msg = "blood replay: missing exact compared-line count"
        raise ValueError(msg)
    changed = lines.copy()
    fields = changed[0].split("\t")
    bits = fields[-1].split(",")
    bits[0] = f"{int(bits[0], 16) ^ 1:0{len(bits[0])}x}"
    fields[-1] = ",".join(bits)
    changed[0] = "\t".join(fields)
    for name, variant in (
        ("removed", lines[1:]),
        ("duplicated", [*lines, lines[0]]),
        ("changed", changed),
    ):
        damaged = target / f"{name}.tsv"
        damaged.write_text("\n".join(variant) + "\n")
        result = limited([program, str(damaged)], root)
        diagnostic = any(
            line.startswith(DIAGNOSTIC)
            for line in (result.stdout + result.stderr).splitlines()
        )
        if result.returncode == 0 or not diagnostic:
            msg = f"blood replay: {name} table did not fail with {DIAGNOSTIC}"
            raise ValueError(msg)
        print(
            f"blood replay: {name} table rejected with required diagnostic", flush=True
        )
    if table.read_text() != original:
        msg = "blood replay: original generated table changed"
        raise ValueError(msg)


def run_gate(root: Path) -> None:
    """Recreate the workspace, build native code and replay fresh Rust bits."""
    if shutil.which("blood") is None:
        msg = "required tool blood is not installed"
        raise ValueError(msg)
    count = check_sources(root)
    target = root / "target/blood"
    if target.exists():
        shutil.rmtree(target)
    target.mkdir(parents=True)
    work = target / "work"
    shutil.copytree(root / "blood", work, ignore=shutil.ignore_patterns(".blood"))
    version = checked(["blood", "--version"], work)
    if not version.stdout.startswith("blood 0.0.25 "):
        msg = "blood: required compiler version is 0.0.25"
        raise ValueError(msg)
    with (target / "table.tsv").open("w") as table:
        subprocess.run(
            [
                "/usr/bin/nice",
                "-n",
                "10",
                "cargo",
                "run",
                "--offline",
                "--locked",
                "--quiet",
                "-j",
                "2",
                "--example",
                "blood_table",
            ],
            cwd=root,
            stdout=table,
            check=True,
        )
    checked(["blood", "check"], work)
    tests = checked(["blood", "test"], work)
    check_summary(tests.stdout + tests.stderr, count)
    checked(["blood", "lint"], work)
    checked(["blood", "build", "check.main", "-o", str(target / "replay")], work)
    replay(work, target)
    check_dual_sources(root)
    checked(["node", "--test", "tools/blood_dual_complete.mjs"], root)


def main() -> int:
    """Expose isolated contract checks as well as the complete Blood step."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path)
    parser.add_argument("--dual-sources", type=Path)
    parser.add_argument("--summary", type=int)
    parser.add_argument("--replay", type=Path)
    args = parser.parse_args()
    try:
        if args.sources is not None:
            print(f"blood sources: {check_sources(args.sources)} tests")
        elif args.dual_sources is not None:
            check_dual_sources(args.dual_sources)
        elif args.summary is not None:
            check_summary(sys.stdin.read(), args.summary)
        elif args.replay is not None:
            replay(Path.cwd(), args.replay.resolve())
        else:
            run_gate(Path.cwd().resolve())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"gate: ERROR: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
