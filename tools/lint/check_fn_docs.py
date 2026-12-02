"""Check public function rustdoc sections using only the standard library.

Run with python3 -I tools/lint/check_fn_docs.py [source-directory]. The default
is this crate's src directory. Diagnostics name the file, function line and
missing sections. Restricted pub(crate) and trait methods are not pub fn items.
"""

import pathlib
import re
import sys

FUNCTION = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b",
)
TOKEN = re.compile(
    r'//[^\n]*|/\*|r(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|"(?:\\[\s\S]|[^"\\])*"|\'(?:\\[^\n]|[^\'\\\n])\'',
)
RESULT = re.compile(r"->\s*(?:::)?(?:\w+::)*Result\s*<")
REQUIRED = ("Usage", "Examples", "See also")


def mask_non_code(source: str) -> str:
    """Blank comments and literals, preserving offsets and handling nested comments."""
    parts = []
    cursor = 0
    while match := TOKEN.search(source, cursor):
        start, end = match.span()
        parts.append(source[cursor:start])
        if match.group() == "/*":
            depth = 1
            while depth and end < len(source):
                marker = re.search(r"/\*|\*/", source[end:])
                if marker is None:
                    end = len(source)
                    break
                depth += 1 if marker.group() == "/*" else -1
                end += marker.end()
        parts.append(re.sub(r"[^\n]", " ", source[start:end]))
        cursor = end
    parts.append(source[cursor:])
    return "".join(parts)


def preceding_docs(source: str, code: str, start: int) -> set[str]:
    """Find headings outside code fences in the attached /// block."""
    original = source[:start].splitlines()
    masked = code[:start].splitlines()
    docs = []
    brackets = 0
    for original_line, masked_line in zip(reversed(original), reversed(masked), strict=True):
        clean = masked_line.strip()
        if clean or brackets:
            brackets += clean.count("]") - clean.count("[")
            if brackets or clean.startswith("#["):
                continue
            break
        text = original_line.strip()
        if text.startswith("///") and not text.startswith("////"):
            docs.append(text[3:].strip())
    found = set()
    fence = ""
    for line in reversed(docs):
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence and line.startswith("# "):
            found.add(line[2:].rstrip("#").strip())
    return found


def check_file(path: pathlib.Path, root: pathlib.Path) -> tuple[list[str], int]:
    """Report missing sections in each pub fn, including associated functions."""
    source = path.read_text(encoding="utf-8")
    code = mask_non_code(source)
    faults = []
    count = 0
    for match in FUNCTION.finditer(code):
        count += 1
        end = re.search(r"[;{]", code[match.end():])
        signature = code[match.end():match.end() + end.start()] if end else code[match.end():]
        # Only the return type requires Errors, not an argument containing Result.
        parameters = signature.find("(")
        depth = 0
        close = parameters
        for close in range(parameters, len(signature)):
            depth += (signature[close] == "(") - (signature[close] == ")")
            if depth == 0:
                break
        required = (*REQUIRED, "Errors") if RESULT.search(signature[close + 1:]) else REQUIRED
        present = preceding_docs(source, code, match.start())
        missing = [f"# {section}" for section in required if section not in present]
        if missing:
            line = code.count("\n", 0, match.start()) + 1
            faults.append(
                f"{path.relative_to(root)}:{line}: {match[1]}: missing {', '.join(missing)}",
            )
    return faults, count


def main() -> int:
    """Check src/**/*.rs, printing all faults and returning a failing exit status."""
    root = pathlib.Path(__file__).resolve().parents[2]
    source_dir = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "src"
    paths = sorted(source_dir.rglob("*.rs"))
    if not paths:
        print(f"check_fn_docs: no Rust source files in {source_dir}")
        return 1
    faults = []
    total = 0
    for path in paths:
        found, count = check_file(path, source_dir.parent)
        faults.extend(found)
        total += count
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print(f"function rustdoc sections: ok, {total} public functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
