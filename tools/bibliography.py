"""Bibliography register: check it, or write the files that come from it.

Run: python3 -I tools/bibliography.py --check [--root DIR]
     python3 -I tools/bibliography.py --write [--root DIR]
Standard library only. The register is docs/bibliography/works.toml and functions.toml.
The form is explained in docs/bibliography/README.md.
"""

import argparse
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


def read_text(path):
    return path.read_text(encoding="utf-8") if path.exists() else ""


def type_of_impl(line):
    """The type name of an inherent impl header, or None for a trait impl."""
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


def public_functions(root):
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


def slug(heading):
    text = re.sub(r"[^\w\- ]", "", heading.strip().lower())
    return text.replace(" ", "-")


def headings(path):
    return {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*?)\s*$", read_text(path), re.M)}


def load(root):
    base = root / "docs" / "bibliography"
    works = tomllib.loads(read_text(base / "works.toml"))
    funcs = tomllib.loads(read_text(base / "functions.toml"))
    gaps = {}
    for line in read_text(root / "docs" / "missing-citations.txt").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {n.strip() for n in read_text(base / "first-gaps.txt").splitlines() if n.strip()}
    return works, funcs, gaps, first


def entry_for(funcs, name):
    if name in funcs:
        return name, funcs[name]
    wild = name.split("::")[0] + "::*"
    return (wild, funcs[wild]) if wild in funcs else (None, None)


def method_ok(root, entry):
    target = entry.get("method", "")
    if not target.startswith("docs/methods/") or "#" not in target:
        return False
    file, _, anchor = target.partition("#")
    return anchor in headings(root / file)


def is_complete(root, funcs, works, name, entry, seen=()):
    kind = entry.get("kind")
    if kind == "same-as":
        other = entry.get("of")
        if other in seen or other not in funcs:
            return False
        return is_complete(root, funcs, works, other, funcs[other], (*seen, name))
    if kind in SELF_MADE:
        return method_ok(root, entry)
    if not method_ok(root, entry):
        return False
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def problems_in_register(root, works, funcs, gaps, first, public):
    out = []
    for key, entry in funcs.items():
        if key.endswith("::*"):
            if not any(n.startswith(key[:-1]) for n in public):
                out.append(f"{key}: no such type in src/; remove the entry")
            continue
        if key not in public:
            out.append(f"{key}: not a public function in src/; remove the entry")
        kind = entry.get("kind")
        if kind not in KINDS:
            out.append(f"{key}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if entry.get("of") not in funcs:
                out.append(f"{key}: same-as needs `of` = the name of an entry")
            if entry.get("refs"):
                out.append(f"{key}: same-as has no refs")
        elif not method_ok(root, entry):
            out.append(f"{key}: method must be docs/methods/<module>.md#<heading> with an existing heading")
        for ref in entry.get("refs", []):
            work = ref.get("work")
            if work not in works:
                out.append(f"{key}: ref names work {work!r}, which is not in works.toml; add it")
            if ref.get("read") not in READS:
                out.append(f"{key}: ref read must be direct, via or none")
            if ref.get("role") not in ROLES:
                out.append(f"{key}: ref role must be one of {sorted(ROLES)}")
            if ref.get("read") == "via" and ref.get("via") not in works:
                out.append(f"{key}: a via ref needs `via` = the key of the work that was read")
            if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
                out.append(f"{key}: a {ref['read']} ref needs a locator; write the one you read")
    for name in public:
        used, entry = entry_for(funcs, name)
        if entry is None and name not in gaps:
            out.append(f"{name}: public function with no entry; add it to functions.toml or to missing-citations.txt")
        if entry is not None and name in gaps and is_complete(root, funcs, works, used, entry):
            out.append(f"{name}: complete, so remove it from missing-citations.txt")
        if entry is not None and name not in gaps and not is_complete(root, funcs, works, used, entry):
            out.append(f"{name}: not complete; add it to missing-citations.txt with a reason")
    for name in gaps:
        if name not in public:
            out.append(f"{name}: in missing-citations.txt but not a public function in src/")
        if name not in first:
            out.append(f"{name}: not in first-gaps.txt; the gap list may only get shorter")
    return out


def describe_refs(entry, works):
    lines = []
    for ref in entry.get("refs", []):
        work = works.get(ref["work"], {})
        who = ", ".join(work.get("authors", []))
        lines.append(
            f"{ref['work']}: {who} ({work.get('year', '?')}), {ref.get('locator', 'missing')}; "
            f"role {ref.get('role')}; read {ref.get('read')}"
        )
    return lines


def reference_lines(name, entry, works, gap):
    kind = entry["kind"]
    if kind == "same-as":
        text = [f"Same method as `{entry['of']}`."]
    else:
        text = [f"Method: {entry['method']}."]
        if kind in SELF_MADE:
            text.append(f"This repository {'derives' if kind == 'derived' else 'defines'} it; no outside source is used.")
        text += describe_refs(entry, works)
    if gap:
        text.append(f"Gap: {gap}.")
    return text


def render_src(root, works, funcs, gaps, public):
    """New text of each src file with the `# References` block of each function."""
    by_file = {}
    for name, (path, index) in public.items():
        used, entry = entry_for(funcs, name)
        by_file.setdefault(path, []).append((index, name, used, entry))
    out = {}
    for path, items in by_file.items():
        lines = read_text(path).splitlines()
        for index, name, used, entry in sorted(items, reverse=True):
            top = index
            while top > 0 and lines[top - 1].lstrip().startswith("#["):
                top -= 1
            start = top
            while start > 0 and lines[start - 1].lstrip().startswith("///"):
                start -= 1
            block = lines[start:top]
            for pos, text in enumerate(block):
                if text.strip() == "/// # References":
                    spaced = pos > 0 and block[pos - 1].strip() == "///"
                    block = block[: pos - 1 if spaced else pos]
                    break
            if entry is not None:
                pad = re.match(r"\s*", lines[index]).group(0)
                spaced = any(t.strip() == "///" for t in block)
                add = ([pad + "///"] if spaced else []) + [pad + "/// # References"]
                add += [pad + "///"] if spaced else []
                body = reference_lines(name, entry, works, gaps.get(name))
                add += [pad + "/// " + t for t in body]
                block = block + add
            lines[start:top] = block
        out[path.relative_to(root).as_posix()] = "\n".join(lines) + "\n"
    return out


def work_title(work):
    return f"{', '.join(work.get('authors', []))} ({work.get('year', '?')}). {work.get('title', '')}"


def render_bib(works):
    out = []
    for key, work in works.items():
        kind = {"paper": "article", "book": "book"}.get(work.get("kind"), "misc")
        out.append(f"@{kind}{{{key},")
        fields = {"author": " and ".join(work.get("authors", [])), "title": work.get("title"),
                  "year": work.get("year"), "journal": work.get("container"), "volume": work.get("volume"),
                  "number": work.get("issue"), "pages": work.get("pages"), "publisher": work.get("publisher"),
                  "doi": work.get("doi"), "url": work.get("url")}
        out += [f"  {k} = {{{v}}}," for k, v in fields.items() if v not in (None, "")]
        out.append("}")
    return "\n".join(out) + ("\n" if out else "")


def read_words(work, funcs):
    states = {r["read"] for e in funcs.values() for r in e.get("refs", []) if r["work"] == work}
    if not states:
        return "not cited"
    words = {"direct": "read directly", "via": "read through another work", "none": "not read"}
    return ", ".join(words[s] for s in sorted(states))


def render_page(works, funcs):
    out = ["# Bibliography", "", "Generated by `tools/bibliography.py --write`. Do not edit by hand.", ""]
    if not works:
        out += ["No outside work is cited yet. The functions that are listed in "
                "`docs/missing-citations.txt` still need a source or a full derivation.", ""]
    for key, work in works.items():
        out += [f"## {key}", "", work_title(work), "", f"Read state: {read_words(key, funcs)}.", ""]
        users = sorted(n for n, e in funcs.items() if any(r["work"] == key for r in e.get("refs", [])))
        out += ["Used by: " + (", ".join(f"`{n}`" for n in users) or "no function") + ".", ""]
    return "\n".join(out)


def render_functions_page(root, works, funcs):
    path = root / "docs" / "pages" / "functions.md"
    if not path.exists():
        return {}
    lines = read_text(path).splitlines()
    out, section, name = [], [], None

    def flush():
        if not section:
            return
        section[:] = [t for t in section if not t.startswith("**Sources:**")]
        while section and section[-1] == "":
            section.pop()
        used, entry = entry_for(funcs, name) if name else (None, None)
        if entry is not None:
            section.extend(["", "**Sources:** " + " ".join(reference_lines(name, entry, works, None))])
        out.extend(section + [""])
        section.clear()

    for line in lines:
        if line.startswith("#"):
            flush()
            found = re.match(r"^###\s+`([^`]+)`\s*$", line)
            name = found.group(1) if found else None
        section.append(line)
    flush()
    return {"docs/pages/functions.md": "\n".join(out).rstrip("\n") + "\n"}


def render_readme(root, works, funcs, gaps, public):
    text = read_text(root / "README.md")
    if START not in text or END not in text:
        return {}
    done = sum(1 for n in public if n not in gaps)
    line = (f"Sources: {len(public)} public functions, {done} with a complete source or derivation, "
            f"{len(gaps)} in the gap list, {len(works)} cited works. "
            "See [the bibliography](https://github.com/ricemath/ricemath-num-core/blob/main/docs/pages/bibliography.md).")
    head, rest = text.split(START, 1)
    tail = rest.split(END, 1)[1]
    return {"README.md": f"{head}{START}\n{line}\n{END}{tail}"}


def generated(root, works, funcs, gaps, public):
    files = render_src(root, works, funcs, gaps, public)
    files["docs/bibliography/works.bib"] = render_bib(works)
    files["docs/pages/bibliography.md"] = render_page(works, funcs)
    files.update(render_functions_page(root, works, funcs))
    files.update(render_readme(root, works, funcs, gaps, public))
    return files


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    args = parser.parse_args(argv)
    root = pathlib.Path(args.root)
    try:
        works, funcs, gaps, first = load(root)
    except (tomllib.TOMLDecodeError, OSError) as error:
        print(f"bibliography: cannot read the register: {error}", file=sys.stderr)
        return 1
    public = public_functions(root)
    files = generated(root, works, funcs, gaps, public)
    if args.write:
        for rel, text in files.items():
            target = root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        return 0
    found = problems_in_register(root, works, funcs, gaps, first, public)
    for rel, text in files.items():
        if read_text(root / rel) != text:
            found.append(f"{rel}: differs from what --write gives; run tools/bibliography.py --write")
    for text in found:
        print(f"bibliography: {text}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
