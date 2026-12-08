"""Lint standard v1 check (standard library only): python3 -I tools/lint/check_lints.py.

The rules R1 to R6 of the ricemath lint standard v1 (plan file 29, section 1.9):

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every workspace
   Cargo.toml has `[lints]` with `workspace = true` and no `[lints.*]` table; src/lib.rs has
   `#![forbid(unsafe_code)]`.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   below (blank and `#` lines are not compared); the compilerOptions of
   tools/lint/tsconfig.lint.json are equal (as JSON).
R3 no `allow(` lint attribute (also in cfg_attr) in .rs files; each `expect(` attribute has
   `reason = "`; no noqa comment in .py files.
R4 per file, the lint names of the expect attributes (before `reason`) plus each NOLINT,
   NOLINTNEXTLINE, cppcheck-suppress and `//nolint:` marker, counted, equal
   tools/lint/baseline.txt (`<path> <count>` lines).
R5 tools/lint/ruff-baseline.toml holds only `extend = "ruff.toml"` and the table
   `[lint.extend-per-file-ignores]`; when ruff is on PATH, the (file, code) pairs of
   `ruff check --config tools/lint/ruff.toml` over the .py files of tools/ and tests/ equal its
   pairs.
R6 `--self-test`: a temporary copy (no target/) passes, and fails after each of:
   `#[allow(dead_code)]` in src/lib.rs; pedantic set to "warn"; an unlisted
   `#[expect(clippy::unwrap_used, reason = "x")]` in src.

Prints `check_lints: <path>: <fault>` per fault and exits 1; else
`lint standard v1: ok, <N> baseline exceptions`.
"""

import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
SKIP = {"target", ".git", "node_modules"}

RUST_TABLES = """
[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

TEXTS = {
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """
line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", \
"INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """
Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,\
-bugprone-easily-swappable-parameters,-readability-identifier-length,\
-readability-magic-numbers,-readability-math-missing-parentheses,\
-readability-uppercase-literal-suffix,-cert-err33-c,\
-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}

TSCONFIG_OPTIONS = {
    "strict": True, "allowJs": True, "checkJs": True, "noEmit": True, "noUnusedLocals": True,
    "noUnusedParameters": True, "noImplicitReturns": True, "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True, "noImplicitOverride": True, "target": "es2022",
    "lib": ["es2022", "dom"], "module": "nodenext", "moduleResolution": "nodenext", "types": [],
}

NOQA = "# " + "noqa"
MARKERS = ("NOLINTNEXTLINE", "NOLINT", "cppcheck-suppress", "//nolint:")
ALLOW_ATTR = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?\b)?allow\s*\(")
EXPECT_ATTR = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?\b)?expect\s*\(")


def meaningful(text: str) -> list[str]:
    """Return the lines of a text without blank and `#` lines, stripped."""
    return [s.strip() for s in text.splitlines() if s.strip() and not s.strip().startswith("#")]


def files(root: pathlib.Path, suffix: str) -> list[pathlib.Path]:
    """Return the files with a suffix below root, without target/, .git/, node_modules/."""
    return sorted(p for p in root.rglob(f"*{suffix}")
                  if p.is_file() and not SKIP & set(p.relative_to(root).parts))


def table(text: str, name: str) -> list[str]:
    """Return the meaningful lines of one TOML table of a text."""
    out: list[str] = []
    inside = False
    for line in meaningful(text):
        if line.startswith("["):
            inside = line == f"[{name}]"
            continue
        if inside:
            out.append(line)
    return out


def rule1(root: pathlib.Path) -> list[str]:
    """R1: the workspace lint tables, the member [lints] tables, forbid(unsafe_code)."""
    cargo = root / "Cargo.toml"
    text = cargo.read_text(encoding="utf-8") if cargo.is_file() else ""
    faults = [f"Cargo.toml: [{name}] differs from lint standard v1"
              for name in ("workspace.lints.rust", "workspace.lints.clippy")
              if table(text, name) != table(RUST_TABLES, name)]
    for path in files(root, "Cargo.toml"):
        rel = path.relative_to(root)
        lines = meaningful(path.read_text(encoding="utf-8"))
        if "[package]" not in lines:
            continue
        if table("\n".join(lines), "lints") != ["workspace = true"]:
            faults.append(f"{rel}: needs [lints] with workspace = true only")
        if any(s.startswith("[lints.") for s in lines):
            faults.append(f"{rel}: has its own [lints.*] table")
    lib = root / "src" / "lib.rs"
    if not lib.is_file() or "#![forbid(unsafe_code)]" not in lib.read_text(encoding="utf-8"):
        faults.append("src/lib.rs: needs #![forbid(unsafe_code)]")
    return faults


def rule2(root: pathlib.Path) -> list[str]:
    """R2: the lint configuration files equal the standard texts."""
    faults = []
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file():
            faults.append(f"{rel}: missing")
        elif meaningful(path.read_text(encoding="utf-8")) != meaningful(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8"))["compilerOptions"]
    except (OSError, ValueError, KeyError):
        options = None
    if options != TSCONFIG_OPTIONS:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")
    return faults


def attribute_body(text: str, start: int) -> str:
    """Return the text of an attribute from its open parenthesis to the matching close."""
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return text[start + 1:i]
    return text[start + 1:]


def expect_names(text: str) -> tuple[int, int]:
    """Return the number of lint names in expect attributes and of those without a reason."""
    names = no_reason = 0
    for m in EXPECT_ATTR.finditer(text):
        body = attribute_body(text, m.end() - 1)
        head, sep, _ = body.partition("reason")
        if not sep or not re.search(r'reason\s*=\s*"', body):
            no_reason += 1
        names += len([n for n in head.split(",") if re.search(r"[A-Za-z]", n)])
    return names, no_reason


def rule3_and_counts(root: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    """R3 faults, and the exception count of each file for R4."""
    faults: list[str] = []
    counts: dict[str, int] = {}
    for path in files(root, ".rs"):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8")
        if ALLOW_ATTR.search(text):
            faults.append(f"{rel}: has an allow lint attribute (use expect with a reason)")
        names, no_reason = expect_names(text)
        if no_reason:
            faults.append(f"{rel}: an expect attribute has no reason")
        n = names + sum(text.count(m) for m in MARKERS if m != "NOLINT")
        n += text.count("NOLINT") - text.count("NOLINTNEXTLINE")
        if n:
            counts[rel] = n
    faults += [f"{path.relative_to(root)}: has a noqa comment" for path in files(root, ".py")
               if NOQA in path.read_text(encoding="utf-8")]
    for suffix in (".c", ".h", ".go"):
        for path in files(root, suffix):
            text = path.read_text(encoding="utf-8")
            n = sum(text.count(m) for m in MARKERS if m != "NOLINT")
            n += text.count("NOLINT") - text.count("NOLINTNEXTLINE")
            if n:
                counts[str(path.relative_to(root))] = n
    return faults, counts


def rule4(root: pathlib.Path, counts: dict[str, int]) -> list[str]:
    """R4: the counted exceptions equal tools/lint/baseline.txt."""
    base: dict[str, int] = {}
    path = root / "tools" / "lint" / "baseline.txt"
    for line in meaningful(path.read_text(encoding="utf-8") if path.is_file() else ""):
        rel, _, n = line.rpartition(" ")
        base[rel] = int(n) if n.isdigit() else -1
    faults = [f"{rel}: {n} lint exceptions, tools/lint/baseline.txt says {base.get(rel, 0)}"
              for rel, n in sorted(counts.items()) if base.get(rel) != n]
    faults += [f"{rel}: tools/lint/baseline.txt says {n}, the file has none"
               for rel, n in sorted(base.items()) if rel not in counts]
    return faults


def baseline_pairs(text: str) -> tuple[set[tuple[str, str]], list[str]]:
    """Return the (file, code) pairs of ruff-baseline.toml and its structure faults."""
    pairs: set[tuple[str, str]] = set()
    faults = []
    lines = meaningful(text)
    if lines[:2] != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        faults.append("tools/lint/ruff-baseline.toml: must start with extend and the table")
    for line in lines[2:]:
        m = re.fullmatch(r'"([^"]+)"\s*=\s*\[(.*)\]', line)
        if not m:
            faults.append(f"tools/lint/ruff-baseline.toml: not a per-file line: {line}")
            continue
        pairs |= {(m.group(1), c) for c in re.findall(r'"([A-Z]+[0-9]+)"', m.group(2))}
    return pairs, faults


def rule5(root: pathlib.Path, *, run_ruff: bool) -> list[str]:
    """R5: the ruff baseline holds only its table, and it equals the findings of ruff."""
    path = root / "tools" / "lint" / "ruff-baseline.toml"
    if not path.is_file():
        return ["tools/lint/ruff-baseline.toml: missing"]
    pairs, faults = baseline_pairs(path.read_text(encoding="utf-8"))
    ruff = shutil.which("ruff")
    if not run_ruff or ruff is None:
        return faults
    py = [str(p.relative_to(root)) for d in ("tools", "tests") for p in files(root / d, ".py")]
    if not py:
        return faults
    # A literal argv holds no outside input: env finds ruff on PATH as shutil.which did, and ruff
    # reads the folders tools and tests. The exclude list replaces the default of ruff with SKIP,
    # so ruff reads the same files as files().
    done = subprocess.run(["/usr/bin/env", "ruff", "check", "--config", "tools/lint/ruff.toml",
                           "--output-format", "json", "--exit-zero", "--no-respect-gitignore",
                           "--exclude", "target", "--exclude", ".git", "--exclude", "node_modules",
                           "tools", "tests"],
                          cwd=root, capture_output=True, text=True, check=False)
    try:
        found = {(str(pathlib.Path(f["filename"]).resolve().relative_to(root.resolve())),
                  f["code"]) for f in json.loads(done.stdout or "[]")}
    except ValueError:
        return [*faults, f"ruff: no JSON output: {done.stderr.strip()[:200]}"]
    faults += [f"{rel}: ruff finds {code}, not in tools/lint/ruff-baseline.toml"
               for rel, code in sorted(found - pairs)]
    faults += [f"{rel}: tools/lint/ruff-baseline.toml lists {code}, ruff does not find it"
               for rel, code in sorted(pairs - found)]
    return faults


def check(root: pathlib.Path, *, run_ruff: bool = True) -> tuple[list[str], int]:
    """Return the faults of the rules R1 to R5 and the number of baseline exceptions."""
    faults = rule1(root) + rule2(root)
    f3, counts = rule3_and_counts(root)
    faults += f3 + rule4(root, counts) + rule5(root, run_ruff=run_ruff)
    return faults, sum(counts.values())


def self_test(root: pathlib.Path) -> list[str]:
    """R6: a copy passes, and each of three mutations of the copy fails."""
    faults = []
    mutations = [
        ("src/lib.rs", "#![forbid(unsafe_code)]", "#![forbid(unsafe_code)]\n#[allow(dead_code)]"),
        ("Cargo.toml", 'pedantic = { level = "deny", priority = -1 }',
         'pedantic = { level = "warn", priority = -1 }'),
        ("src/lib.rs", "#![forbid(unsafe_code)]",
         '#![forbid(unsafe_code)]\n#[expect(clippy::unwrap_used, reason = "x")]'),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "copy"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP))
        if check(copy, run_ruff=False)[0]:
            faults.append("self-test: the copy of the repository does not pass")
        for rel, old, new in mutations:
            path = copy / rel
            text = path.read_text(encoding="utf-8")
            path.write_text(text.replace(old, new, 1), encoding="utf-8")
            if not check(copy, run_ruff=False)[0]:
                faults.append(f"self-test: the mutation {new.splitlines()[-1]!r} passes")
            path.write_text(text, encoding="utf-8")
    return faults


def main() -> None:
    """Run the check, or the self-test with --self-test."""
    root = HERE.parent.parent
    if "--self-test" in sys.argv[1:]:
        faults = self_test(root)
        for f in faults:
            print(f"check_lints: {f}")
        if faults:
            sys.exit(1)
        print("lint standard v1: self-test ok, 3 mutations rejected")
        return
    faults, n = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        sys.exit(1)
    print(f"lint standard v1: ok, {n} baseline exceptions")


if __name__ == "__main__":
    main()
