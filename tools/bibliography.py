"""Bibliography register: check it, or write the files that come from it.

Run: python3 -I tools/bibliography.py --check [--root DIR]
     python3 -I tools/bibliography.py --write [--root DIR]
Standard library only. The register is docs/bibliography/works.toml and functions.toml.
The form is explained in docs/bibliography/README.md.
"""

import argparse
import dataclasses
import pathlib
import re
import sys
import tomllib

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
SELF_MADE = {"derived", "definition"}
START, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"
FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
BLOB = "https://github.com/ricemath/ricemath-num-core/blob/main/docs/pages/bibliography.md"
NO_LOCATOR = ("", "missing")


@dataclasses.dataclass
class Register:
    """The register and the public functions of one repository."""

    root: pathlib.Path
    works: dict
    funcs: dict
    gaps: dict
    first: set
    public: dict


def read_text(path: pathlib.Path) -> str:
    """Return the text of a file, or an empty text when it does not exist."""
    return path.read_text(encoding="utf-8") if path.exists() else ""


def type_of_impl(line: str) -> str | None:
    """Return the type name of an inherent impl header, or None for a trait impl."""
    rest = line[len("impl"):]
    if rest.startswith("<"):
        depth = 0
        for index, char in enumerate(rest):
            depth += char == "<"
            depth -= char == ">"
            if depth == 0:
                rest = rest[index + 1:]
                break
    rest = rest.split("{")[0]
    if re.search(r"\sfor\s", rest):
        return None
    found = re.match(r"\s*(\w+)", rest)
    return found.group(1) if found else None


def public_functions(root: pathlib.Path) -> dict:
    """Map each public function name to (file, line index) from src/*.rs."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        current = None
        for index, line in enumerate(read_text(path).splitlines()):
            if line.startswith("impl"):
                current = type_of_impl(line)
            elif line.startswith("}"):
                current = None
            match = FN.match(line)
            if match is None:
                continue
            indent, name = match.groups()
            if indent == "":
                found[name] = (path, index)
            elif current is not None and len(indent) == 4:
                found[f"{current}::{name}"] = (path, index)
    return found


def slug(heading: str) -> str:
    """Return the anchor of a Markdown heading."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def headings(path: pathlib.Path) -> set:
    """Return the anchors of all headings of a Markdown file."""
    found = re.finditer(r"^#+\s+(.*?)\s*$", read_text(path), re.MULTILINE)
    return {slug(m.group(1)) for m in found}


def load(root: pathlib.Path) -> Register:
    """Read the register files of a repository."""
    base = root / "docs" / "bibliography"
    gaps = {}
    for line in read_text(root / "docs" / "missing-citations.txt").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {n.strip() for n in read_text(base / "first-gaps.txt").splitlines() if n.strip()}
    return Register(
        root,
        tomllib.loads(read_text(base / "works.toml")),
        tomllib.loads(read_text(base / "functions.toml")),
        gaps,
        first,
        public_functions(root),
    )


def entry_for(reg: Register, name: str) -> tuple:
    """Return (key, entry) of a function: its own entry or the `Type::*` entry."""
    if name in reg.funcs:
        return name, reg.funcs[name]
    wild = name.partition("::")[0] + "::*"
    return (wild, reg.funcs[wild]) if wild in reg.funcs else (None, None)


def method_ok(reg: Register, entry: dict) -> bool:
    """Tell whether `method` names an existing heading of a docs/methods file."""
    target = entry.get("method", "")
    if not target.startswith("docs/methods/") or "#" not in target:
        return False
    file, _, anchor = target.partition("#")
    return anchor in headings(reg.root / file)


def is_complete(reg: Register, name: str, seen: tuple = ()) -> bool:
    """Tell whether the entry `name` is complete by the rules of the README."""
    entry = reg.funcs[name]
    kind = entry.get("kind")
    if kind == "same-as":
        other = entry.get("of")
        return other in reg.funcs and other not in seen and is_complete(reg, other, (*seen, name))
    if kind in SELF_MADE:
        return method_ok(reg, entry)
    good = [
        r for r in entry.get("refs", [])
        if r.get("read") in ("direct", "via") and r.get("locator", "missing") not in NO_LOCATOR
    ]
    return method_ok(reg, entry) and bool(good)


def check_ref(key: str, ref: dict, works: dict) -> list:
    """Return the problems of one ref."""
    out = []
    if ref.get("work") not in works:
        out.append(f"{key}: ref names work {ref.get('work')!r}, which is not in works.toml; add it")
    if ref.get("read") not in READS:
        out.append(f"{key}: ref read must be direct, via or none")
    if ref.get("role") not in ROLES:
        out.append(f"{key}: ref role must be one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        out.append(f"{key}: a via ref needs `via` = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in NO_LOCATOR:
        out.append(f"{key}: a {ref['read']} ref needs a locator; write the one you read")
    return out


def check_entry(reg: Register, key: str, entry: dict) -> list:
    """Return the problems of one entry of functions.toml."""
    if key.endswith("::*"):
        known = any(n.startswith(key[:-1]) for n in reg.public)
        return [] if known else [f"{key}: no such type in src/; remove the entry"]
    out = []
    if key not in reg.public:
        out.append(f"{key}: not a public function in src/; remove the entry")
    kind = entry.get("kind")
    if kind not in KINDS:
        out.append(f"{key}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in reg.funcs:
            out.append(f"{key}: same-as needs `of` = the name of an entry")
        if entry.get("refs"):
            out.append(f"{key}: same-as has no refs")
    elif not method_ok(reg, entry):
        out.append(f"{key}: method must be docs/methods/<module>.md#<heading>, heading must exist")
    for ref in entry.get("refs", []):
        out += check_ref(key, ref, reg.works)
    return out


def check_public(reg: Register, name: str) -> list:
    """Return the problems of one public function against the entries and the gap list."""
    used, entry = entry_for(reg, name)
    if entry is None:
        if name in reg.gaps:
            return []
        return [f"{name}: public function with no entry; add it to functions.toml or the gap list"]
    complete = is_complete(reg, used)
    if complete and name in reg.gaps:
        return [f"{name}: complete, so remove it from missing-citations.txt"]
    if not complete and name not in reg.gaps:
        return [f"{name}: not complete; add it to missing-citations.txt with a reason"]
    return []


def problems_in_register(reg: Register) -> list:
    """Return every problem of the register, each as one sentence with the name."""
    out = []
    for key, entry in reg.funcs.items():
        out += check_entry(reg, key, entry)
    for name in reg.public:
        out += check_public(reg, name)
    for name in reg.gaps:
        if name not in reg.public:
            out.append(f"{name}: in missing-citations.txt but not a public function in src/")
        if name not in reg.first:
            out.append(f"{name}: not in first-gaps.txt; the gap list may only get shorter")
    return out


def describe_refs(entry: dict, works: dict) -> list:
    """Return one plain line for each ref of an entry."""
    lines = []
    for ref in entry.get("refs", []):
        work = works.get(ref["work"], {})
        who = ", ".join(work.get("authors", []))
        lines.append(
            f"{ref['work']}: {who} ({work.get('year', '?')}), {ref.get('locator', 'missing')}; "
            f"role {ref.get('role')}; read {ref.get('read')}",
        )
    return lines


def reference_lines(entry: dict, works: dict, gap: str | None) -> list:
    """Return the text lines of the References part of one function."""
    kind = entry["kind"]
    if kind == "same-as":
        text = [f"Same method as `{entry['of']}`."]
    else:
        text = [f"Method: {entry['method']}."]
        if kind in SELF_MADE:
            verb = "derives" if kind == "derived" else "defines"
            text.append(f"This repository {verb} it; no outside source is used.")
        text += describe_refs(entry, works)
    if gap:
        text.append(f"Gap: {gap}.")
    return text


def doc_block(lines: list, index: int) -> tuple:
    """Return (start, top): the doc lines of the function at `index` are lines[start:top]."""
    top = index
    while top > 0 and lines[top - 1].lstrip().startswith("#["):
        top -= 1
    start = top
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    return start, top


def cut_references(block: list) -> list:
    """Return the doc lines without an old References part."""
    for pos, text in enumerate(block):
        if text.strip() == "/// # References":
            spaced = pos > 0 and block[pos - 1].strip() == "///"
            return block[: pos - 1 if spaced else pos]
    return block


def with_references(reg: Register, name: str, line: str, block: list) -> list:
    """Return the doc lines of a function with its new References part."""
    block = cut_references(block)
    _, entry = entry_for(reg, name)
    if entry is None:
        return block
    pad = line[: len(line) - len(line.lstrip())]
    gap = "///" if any(t.strip() == "///" for t in block) else None
    add = [pad + gap] if gap else []
    add.append(pad + "/// # References")
    add += [pad + gap] if gap else []
    add += [pad + "/// " + t for t in reference_lines(entry, reg.works, reg.gaps.get(name))]
    return block + add


def render_src(reg: Register) -> dict:
    """Return the new text of each src file."""
    by_file = {}
    for name, (path, index) in reg.public.items():
        by_file.setdefault(path, []).append((index, name))
    out = {}
    for path, items in by_file.items():
        lines = read_text(path).splitlines()
        for index, name in sorted(items, reverse=True):
            start, top = doc_block(lines, index)
            lines[start:top] = with_references(reg, name, lines[index], lines[start:top])
        out[path.relative_to(reg.root).as_posix()] = "\n".join(lines) + "\n"
    return out


def render_bib(works: dict) -> str:
    """Return works.bib."""
    out = []
    for key, work in works.items():
        kind = {"paper": "article", "book": "book"}.get(work.get("kind"), "misc")
        out.append(f"@{kind}{{{key},")
        fields = {
            "author": " and ".join(work.get("authors", [])), "title": work.get("title"),
            "year": work.get("year"), "journal": work.get("container"),
            "volume": work.get("volume"), "number": work.get("issue"), "pages": work.get("pages"),
            "publisher": work.get("publisher"), "doi": work.get("doi"), "url": work.get("url"),
        }
        out += [f"  {k} = {{{v}}}," for k, v in fields.items() if v not in (None, "")]
        out.append("}")
    return "\n".join(out) + ("\n" if out else "")


def read_words(work: str, funcs: dict) -> str:
    """Return the read state of a work in plain words."""
    states = {r["read"] for e in funcs.values() for r in e.get("refs", []) if r["work"] == work}
    words = {"direct": "read directly", "via": "read through another work", "none": "not read"}
    return ", ".join(words[s] for s in sorted(states)) or "not cited"


def render_page(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    out = ["# Bibliography", "", "Generated by `tools/bibliography.py --write`. Do not edit.", ""]
    if not reg.works:
        note = ("No outside work is cited yet. The functions that are listed in "
                "`docs/missing-citations.txt` still need a source or a full derivation.")
        out += [note, ""]
    for key, work in reg.works.items():
        who = ", ".join(work.get("authors", []))
        title = f"{who} ({work.get('year', '?')}). {work.get('title', '')}"
        users = sorted(
            n for n, e in reg.funcs.items() if any(r["work"] == key for r in e.get("refs", []))
        )
        names = ", ".join(f"`{n}`" for n in users) or "no function"
        out += [f"## {key}", "", title, "", f"Read state: {read_words(key, reg.funcs)}.", "",
                f"Used by: {names}.", ""]
    return "\n".join(out)


def render_functions_page(reg: Register) -> dict:
    """Return docs/pages/functions.md with one Sources line for each function section."""
    path = reg.root / "docs" / "pages" / "functions.md"
    if not path.exists():
        return {}
    out, section, name = [], [], None

    def flush() -> None:
        if not section:
            return
        section[:] = [t for t in section if not t.startswith("**Sources:**")]
        while section and section[-1] == "":
            section.pop()
        entry = entry_for(reg, name)[1] if name else None
        if entry is not None:
            lines = reference_lines(entry, reg.works, None)
            section.extend(["", "**Sources:** " + " ".join(lines)])
        out.extend([*section, ""])
        section.clear()

    for line in read_text(path).splitlines():
        if line.startswith("#"):
            flush()
            found = re.match(r"^###\s+`([^`]+)`\s*$", line)
            name = found.group(1) if found else None
        section.append(line)
    flush()
    return {"docs/pages/functions.md": "\n".join(out).rstrip("\n") + "\n"}


def render_readme(reg: Register) -> dict:
    """Return README.md with the one Sources line between the markers."""
    text = read_text(reg.root / "README.md")
    if START not in text or END not in text:
        return {}
    done = sum(1 for n in reg.public if n not in reg.gaps)
    line = (f"Sources: {len(reg.public)} public functions, {done} with a complete source or "
            f"derivation, {len(reg.gaps)} in the gap list, {len(reg.works)} cited works. "
            f"See [the bibliography]({BLOB}).")
    head, rest = text.split(START, 1)
    tail = rest.split(END, 1)[1]
    return {"README.md": f"{head}{START}\n{line}\n{END}{tail}"}


def generated(reg: Register) -> dict:
    """Return every file that --write makes, as {relative path: text}."""
    files = render_src(reg)
    files["docs/bibliography/works.bib"] = render_bib(reg.works)
    files["docs/pages/bibliography.md"] = render_page(reg)
    files.update(render_functions_page(reg))
    files.update(render_readme(reg))
    return files


def main(argv: list) -> int:
    """Run --check or --write and return the exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    args = parser.parse_args(argv)
    try:
        reg = load(pathlib.Path(args.root))
    except (tomllib.TOMLDecodeError, OSError) as error:
        print(f"bibliography: cannot read the register: {error}", file=sys.stderr)
        return 1
    files = generated(reg)
    if args.write:
        for rel, text in files.items():
            target = reg.root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        return 0
    found = problems_in_register(reg)
    found += [
        f"{rel}: differs from what --write gives; run tools/bibliography.py --write"
        for rel, text in files.items() if read_text(reg.root / rel) != text
    ]
    for text in found:
        print(f"bibliography: {text}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
