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
    expected = 'Workspace { members: ["core", "check", "example", "bench"], toolchain: "0.0.25" }'
    if compact(workspace.read_text()) != compact(expected):
        msg = f"{workspace}: expected {expected}"
        raise ValueError(msg)
    version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
    core = folder / "core/package.blood"
    expected = f'Package {{ name: "ricemath_core", version: "{version}", caps: [] }}'
    if compact(core.read_text()) != compact(expected):
        msg = f"{core}: expected {expected}; no dependencies or ffi"
        raise ValueError(msg)
    bench = folder / "bench/package.blood"
    expected = 'Package { name: "bench", deps: [Dep { name: "ricemath_core" }], caps: [] }'
    if compact(bench.read_text()) != compact(expected):
        msg = f"{bench}: expected {expected}; no extra dependencies or ffi"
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


def rust_scopes(code: str) -> list[tuple[int, int, str, bool]]:
    """Locate balanced inherent implementation and public trait bodies."""
    scopes = []
    for match in re.finditer(r"\b(pub\s+trait|impl)\s+([^{};]+)\{", code):
        header = match[2].strip()
        if header.startswith("<"):
            depth = 0
            for index, char in enumerate(header):
                depth += (char == "<") - (char == ">")
                if depth == 0:
                    header = header[index + 1:].strip()
                    break
        owner = re.match(r"\w+", header)
        if owner is None or " for " in header:
            continue
        depth = 1
        end = match.end()
        while depth and end < len(code):
            depth += (code[end] == "{") - (code[end] == "}")
            end += 1
        scopes.append((match.end(), end, owner[0], match[1].startswith("pub")))
    return scopes


def rust_public_names(root: Path) -> set[str]:
    """Read qualified inherent functions and public trait declarations, including macros."""
    names = set()
    for path in sorted((root / "src").rglob("*.rs")):
        code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code_only(path.read_text()))
        scopes = rust_scopes(code)
        for match in re.finditer(r"\bpub\s+(?:const\s+)?fn\s+(\w+)\b", code):
            owners = [scope for scope in scopes if scope[0] <= match.start() < scope[1]]
            owner = max(owners)[2] + "." if owners else ""
            names.add(owner + match[1])
        for start, end, owner, public_trait in scopes:
            if not public_trait:
                continue
            body = code[start:end]
            names.update(owner + "." + name for name in re.findall(r"\bfn\s+(\w+)", body))
            for macro in re.finditer(r"\b(operations|methods)!\(([\s\S]*?)\);", body):
                pattern = r"\b(\w+)\s*\(" if macro[1] == "operations" else r"\b(\w+)\s*:"
                names.update(owner + "." + name for name in re.findall(pattern, macro[2]))
    if not names:
        msg = "Blood coverage: no Rust public functions found"
        raise ValueError(msg)
    return names


def blood_public_names(root: Path) -> set[str]:
    """Inventory library functions without treating examples or tests as implementations."""
    names = set()
    for path in sorted((root / "blood/core").glob("*.blood")):
        if path.name.endswith("_tests.blood"):
            continue
        names.update(re.findall(r"\bpub\s+fn\s+([\w.]+)", code_only(path.read_text())))
    return names


def blood_omissions(root: Path) -> dict[str, str]:
    """Qualify every explicit Not ported declaration by its module's public type."""
    names = {}
    for path in sorted((root / "blood/core").glob("*.blood")):
        pattern = r"^// Not ported: ([\w., ]+): (.+)$"
        for match in re.finditer(pattern, path.read_text(), re.MULTILINE):
            for item in match[1].split(","):
                name = item.strip()
                if "." not in name and name not in {"Field", "Field_f32"}:
                    owner = "Dual" if path.stem == "dual" else "Measured"
                    name = owner + "." + name
                names[name] = match[2]
    return names


def check_page(root: Path, output: str | None = None) -> None:
    """Check the user example, live output and qualified public API coverage."""
    page = (root / "blood/README.md").read_text()
    blocks = re.findall(r"^```blood\n([\s\S]*?)^```", page, re.MULTILINE)
    if blocks != [(root / "blood/example/example.blood").read_text()]:
        msg = "Blood page: example code differs from blood/example/example.blood"
        raise ValueError(msg)
    expected = re.findall(r"^```output\n([\s\S]*?)^```", page, re.MULTILINE)
    if len(expected) != 1 or (output is not None and output != expected[0]):
        msg = "Blood page: example output differs from blood/README.md"
        raise ValueError(msg)
    lines = [line for line in page.splitlines() if line.startswith("Not in this language:")]
    if len(lines) != 1:
        msg = "Blood page: expected one Not in this language: line"
        raise ValueError(msg)
    documented = dict(re.findall(
        r"`([\w.]+)`: (.*?)(?=; `[\w.]+`: |$)", lines[0],
    ))
    missing = (rust_public_names(root) - blood_public_names(root)) - documented.keys()
    omissions = blood_omissions(root)
    missing |= omissions.keys() - documented.keys()
    wrong = {name for name, reason in omissions.items() if documented.get(name) != reason}
    if missing or wrong:
        details = ", ".join(sorted(missing | wrong))
        msg = "Blood page: missing function or omission reason: " + details
        raise ValueError(msg)
    print("blood page: example and public function coverage checked", flush=True)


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
    checked(["blood", "check"], work / "bench")
    tests = checked(["blood", "test"], work)
    check_summary(tests.stdout + tests.stderr, count)
    check_page(root)
    checked(["blood", "lint"], work)
    checked(["blood", "build", "check.main", "-o", str(target / "replay")], work)
    checked(["blood", "build", "example.main", "-o", str(target / "example")], work)
    example = checked([str(target / "example")], work)
    check_page(root, example.stdout)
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
    parser.add_argument("--page", type=Path)
    parser.add_argument("--example-output", type=Path)
    args = parser.parse_args()
    try:
        if args.page is not None:
            output = args.example_output.read_text() if args.example_output is not None else None
            check_page(args.page, output)
        elif args.sources is not None:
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
