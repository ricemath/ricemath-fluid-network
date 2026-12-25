"""Bibliography register tool (standard library only).

python3 -I tools/bibliography.py --check [--root DIR]   fail when the register is wrong
python3 -I tools/bibliography.py --write [--root DIR]   write the generated files

The register is docs/bibliography/works.toml (works), docs/bibliography/functions.toml (public
functions), docs/missing-citations.txt (the gap list), docs/bibliography/first-gaps.txt (the
gap list at the start; it only gets shorter) and docs/methods/<module>.md (method sections).
The form is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from collections.abc import Iterator
from pathlib import Path

READS = {"direct": 2, "via": 1, "none": 0}
KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
OWN = {"derived", "definition"}
READ_WORDS = {
    "direct": "read directly by the authors of this library",
    "via": "read only through another work",
    "none": "not read by the authors; the formula is used as published elsewhere",
}
MARK = ("<!-- bibliography:start -->", "<!-- bibliography:end -->")


def slug(heading: str) -> str:
    """GitHub style anchor of a heading."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.lower()).replace(" ", "-")


def walk(path: Path) -> Iterator[tuple[str, int]]:
    """Yield (name, line index) of each public function of a source file."""
    impl = None
    for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
        if line.startswith("}"):
            impl = None
        m = re.match(r"impl(?:<.*?>)?\s+(?:.*\sfor\s+)?([A-Za-z_]\w*)", line)
        if m:
            impl = m.group(1)
        m = re.match(r"(\s*)pub fn (\w+)", line)
        if m:
            name = (
                m.group(2)
                if not m.group(1)
                else (f"{impl}::{m.group(2)}" if impl else None)
            )
            if name:
                yield name, i


def scan_public(root: Path) -> dict[str, Path]:
    """Return each public function of src/ as `name` or `Type::method`, with its file."""
    found: dict[str, Path] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        for name, _ in walk(path):
            found.setdefault(name, path)
    return found


def load(root: Path) -> dict:
    """Read the register files."""
    reg = root / "docs" / "bibliography"

    def toml(name: str) -> dict:
        p = reg / name
        return tomllib.loads(p.read_text(encoding="utf-8")) if p.is_file() else {}

    def lines(p: Path) -> dict[str, str]:
        out: dict[str, str] = {}
        if p.is_file():
            for ln in p.read_text(encoding="utf-8").splitlines():
                if ln.strip() and not ln.startswith("#"):
                    name, _, why = ln.partition("\t")
                    out[name] = why
        return out

    return {
        "works": toml("works.toml"),
        "funcs": toml("functions.toml"),
        "gaps": lines(root / "docs" / "missing-citations.txt"),
        "first": lines(reg / "first-gaps.txt"),
    }


def entry_of(funcs: dict, name: str) -> dict | None:
    """Entry of a function, or the `Type::*` entry that covers it."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", 1)[0] + "::*")
    return None


def headings(root: Path, method: str) -> bool:
    """Check that `docs/methods/<module>.md#<heading>` exists."""
    file, _, anchor = method.partition("#")
    p = root / file
    if not file.startswith("docs/methods/") or not anchor or not p.is_file():
        return False
    found = re.findall(r"^#+\s+(.*?)\s*$", p.read_text(encoding="utf-8"), re.MULTILINE)
    return anchor in {slug(h) for h in found}


def complete(root: Path, funcs: dict, name: str, seen: tuple = ()) -> bool:
    """Check that the function is complete by the rule of the register."""
    e = entry_of(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), (*seen, name))
    if kind in OWN:
        return headings(root, e.get("method", ""))
    return any(
        r.get("read") in ("direct", "via")
        and r.get("locator", "missing") not in ("", "missing")
        for r in e.get("refs", [])
    )


def spec_citations(root: Path) -> list[tuple[str, str, str]]:
    """Return (file, work, read) for each spec citation that has a `work:` line."""
    out = []
    for p in sorted((root / "spec").glob("*.yaml")):
        text = p.read_text(encoding="utf-8")
        for block in re.split(r"^\s*- (?=source:|\{source)", text, flags=re.MULTILINE)[
            1:
        ]:
            w = re.search(r"\bwork:\s*([\w-]+)", block)
            r = re.search(r"\bread:\s*(\w+)", block)
            if w:
                out.append((p.name, w.group(1), r.group(1) if r else ""))
    return out


def _entry_faults(root: Path, d: dict, public: dict[str, Path]) -> list[str]:
    """Return the faults of each function entry."""
    works, funcs = d["works"], d["funcs"]
    faults: list[str] = []
    for name, e in funcs.items():
        if name.endswith("::*"):
            prefix = name.removesuffix("*")
            exists = any(p.startswith(prefix) for p in public)
        else:
            exists = name in public
        if not exists:
            faults.append(f"{name}: no such public function in src/; remove the entry")
        if e.get("kind") not in KINDS:
            faults.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if e.get("kind") != "same-as" and not headings(root, e.get("method", "")):
            faults.append(
                f"{name}: method heading is missing; write the section in docs/methods/"
            )
        if e.get("kind") == "same-as" and e.get("of") not in public:
            faults.append(
                f'{name}: same-as names no public function; set of = "<plain name>"'
            )
        for r in e.get("refs", []):
            faults.extend(_ref_faults(name, r, works))
    return faults


def _ref_faults(name: str, r: dict, works: dict) -> list[str]:
    """Return the faults of one ref."""
    faults: list[str] = []
    if r.get("work") not in works:
        faults.append(
            f"{name}: ref names no work: {r.get('work')}; add it to works.toml"
        )
    rd = r.get("read")
    if rd not in READS:
        faults.append(f"{name}: read must be direct, via or none")
    if rd == "via" and r.get("via") not in works:
        faults.append(
            f'{name}: read is via but `via` names no work; set via = "<work key>"'
        )
    if rd in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
        faults.append(
            f"{name}: a direct or via ref needs a locator; write the page or equation"
        )
    return faults


def _gap_faults(root: Path, d: dict, public: dict[str, Path]) -> list[str]:
    """Return the faults of the gap lists against the entries."""
    funcs, gaps, first = d["funcs"], d["gaps"], d["first"]
    faults = [
        f'{n}: no entry; add ["{n}"] to docs/bibliography/functions.toml, '
        "or a line to docs/missing-citations.txt"
        for n in public
        if entry_of(funcs, n) is None and n not in gaps
    ]
    for name in gaps:
        if name not in public:
            faults.append(f"{name}: gap line names no public function; remove it")
        if name not in first:
            faults.append(
                f"{name}: gap name is not in first-gaps.txt; the list only gets shorter, "
                "fix the entry instead"
            )
        if complete(root, funcs, name):
            faults.append(
                f"{name}: complete function is in the gap list; remove the line"
            )
    faults.extend(
        f"{n}: first-gaps.txt names no public function; remove it"
        for n in first
        if n not in public
    )
    faults.extend(
        f"{n}: not complete; add `{n}<TAB>reason` to docs/missing-citations.txt"
        for n in funcs
        if n in public and not complete(root, funcs, n) and n not in gaps
    )
    return faults


def _spec_faults(root: Path, d: dict) -> list[str]:
    """Return the faults of the spec citations against the register."""
    best: dict[str, int] = {}
    for e in d["funcs"].values():
        for r in e.get("refs", []):
            k = r.get("work", "")
            best[k] = max(best.get(k, 0), READS.get(r.get("read"), 0))
    faults = []
    for fname, w, rd in spec_citations(root):
        if w not in d["works"]:
            faults.append(f"spec/{fname}: work {w} is not in works.toml")
        elif READS.get(rd, 0) > best.get(w, 0):
            faults.append(
                f"spec/{fname}: read {rd} for {w} says more than the register; lower it"
            )
    return faults


def check_faults(root: Path) -> list[str]:
    """Return the faults of the register, each with the name and what to write."""
    d = load(root)
    public = scan_public(root)
    faults = _entry_faults(root, d, public)
    faults += _gap_faults(root, d, public)
    faults += _spec_faults(root, d)
    for path, text in generate(root).items():
        p = root / path
        if not p.is_file() or p.read_text(encoding="utf-8") != text:
            faults.append(
                f"{path}: differs from the generated text; run tools/bibliography.py --write"
            )
    return sorted(set(faults))


def cite(w: dict) -> str:
    """One line text of a work."""
    who = "; ".join(w.get("authors", []))
    parts = [f"{who} ({w.get('year', '')}). {w.get('title', '')}."]
    if w.get("container"):
        c = w["container"]
        if w.get("volume"):
            c += f" {w['volume']}"
            if w.get("issue"):
                c += f"({w['issue']})"
        if w.get("pages"):
            c += f", {w['pages']}"
        parts.append(c + ".")
    if w.get("publisher"):
        parts.append(w["publisher"] + ".")
    if w.get("doi"):
        parts.append(f"doi:{w['doi']}")
    return " ".join(parts)


def short(key: str, w: dict) -> str:
    """Short form: family names of the authors and the year."""
    fam = [x.split(",")[0].title() for x in (w.get("authors") or [key])]
    who = (
        fam[0]
        if len(fam) == 1
        else (f"{fam[0]} and {fam[1]}" if len(fam) == 2 else f"{fam[0]} et al.")
    )
    return f"{who} ({w.get('year', '')})"


def users(funcs: dict) -> dict[str, list[str]]:
    """Map each work key to the functions that cite it."""
    out: dict[str, list[str]] = {}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            out.setdefault(r.get("work", ""), []).append(n)
    return out


def refs_text(root: Path, d: dict, name: str, indent: str) -> list[str]:
    """Return the `# References` rustdoc lines of a function."""
    e = entry_of(d["funcs"], name) or {}
    lines = [f"{indent}/// # References"]
    if e.get("kind") == "same-as":
        lines.append(f"{indent}/// - Same method as `{e.get('of')}`.")
        return lines
    for r in e.get("refs", []):
        w = d["works"].get(r.get("work"), {})
        loc = r.get("locator", "missing")
        lines.append(
            f"{indent}/// - {short(r.get('work', ''), w)}, {r.get('role', 'formula')}; "
            f"locator: {loc}; {READ_WORDS.get(r.get('read'), '')}."
        )
    if not e.get("refs"):
        lines.append(
            f"{indent}/// - No outside source: defined or derived in the method section."
        )
    lines.append(f"{indent}/// - Method: `{e.get('method', '')}`")
    if not complete(root, d["funcs"], name):
        lines.append(f"{indent}/// - Gap: {d['gaps'].get(name, 'not complete')}.")
    return lines


def doc_block(lines: list[str], i: int) -> tuple[int, int]:
    """Return the (start, end) of the doc lines above the `pub fn` line i (attributes skipped)."""
    j = i
    while j > 0 and lines[j - 1].lstrip().startswith("#["):
        j -= 1
    end = j
    while j > 0 and lines[j - 1].lstrip().startswith("///"):
        j -= 1
    return j, end


def gen_source(root: Path, d: dict, public: dict[str, Path]) -> dict[str, str]:
    """Return the source files with the generated `# References` sections."""
    out: dict[str, str] = {}
    byfile: dict[Path, list[str]] = {}
    for n, p in public.items():
        if entry_of(d["funcs"], n) is not None and "::*" not in n:
            byfile.setdefault(p, []).append(n)
    for p, names in byfile.items():
        lines = p.read_text(encoding="utf-8").split("\n")
        where = dict(reversed(list(walk(p))))
        for n in sorted((n for n in names if n in where), key=lambda n: -where[n]):
            i = where[n]
            found = re.match(r"\s*", lines[i])
            indent = found.group(0) if found else ""
            start, end = doc_block(lines, i)
            if start == end:
                continue
            block = lines[start:end]
            cut = [k for k, ln in enumerate(block) if ln.strip() == "/// # References"]
            if cut:
                block = block[: cut[0]]
            lines[start:end] = block + refs_text(root, d, n, indent)
        out[str(p.relative_to(root))] = "\n".join(lines)
    return out


def generate(root: Path) -> dict[str, str]:
    """Return every generated file as relative path -> text."""
    d = load(root)
    works, funcs = d["works"], d["funcs"]
    use = users(funcs)
    bib, page = (
        [],
        [
            "# Bibliography",
            "",
            "Each work of the register, the functions that use it and whether anyone read it.",
            "",
        ],
    )
    for key, w in works.items():
        kind = {"paper": "article", "book": "book", "report": "techreport"}.get(
            w.get("kind"), "misc"
        )
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title", "")),
            ("year", str(w.get("year", ""))),
            ("journal", w.get("container", "")),
            ("volume", str(w.get("volume", ""))),
            ("number", str(w.get("issue", ""))),
            ("pages", w.get("pages", "")),
            ("publisher", w.get("publisher", "")),
            ("doi", w.get("doi", "")),
            ("url", w.get("url", "")),
        ]
        bib.append(f"@{kind}{{{key},")
        bib += [f"  {k} = {{{v}}}," for k, v in fields if v]
        bib.append("}\n")
        reads = sorted(
            {
                r.get("read")
                for e in funcs.values()
                for r in e.get("refs", [])
                if r.get("work") == key
            }
        )
        state = "; ".join(READ_WORDS[r] for r in reads) or "not cited by a function yet"
        page += [
            f"## {key}",
            "",
            cite(w),
            "",
            f"Checked: {w.get('checked', 'no')}",
            "",
            f"Read state: {state}.",
            "",
            "Functions: "
            + (", ".join(f"`{n}`" for n in sorted(use.get(key, []))) or "none"),
            "",
        ]
    out = {
        "docs/bibliography/works.bib": "\n".join(bib),
        "docs/pages/bibliography.md": "\n".join(page),
    }
    public = scan_public(root)
    out.update(gen_source(root, d, public))
    fp = root / "docs" / "pages" / "functions.md"
    if fp.is_file():
        text = fp.read_text(encoding="utf-8").split("\n")
        res: list[str] = []
        current = None

        def flush() -> None:
            if current:
                while res and not res[-1].strip():
                    res.pop()
                res.extend(["", _sources_line(root, d, current), ""])

        for ln in text:
            if ln.startswith("**Sources:**"):
                continue
            m = re.match(r"###\s+(\w+)\s*$", ln)
            if ln.startswith("#"):
                flush()
                current = m.group(1) if m else None
            res.append(ln)
        flush()
        out["docs/pages/functions.md"] = "\n".join(res)
    rp = root / "README.md"
    if rp.is_file() and MARK[0] in rp.read_text(encoding="utf-8"):
        total = len(public)
        done = sum(1 for n in public if complete(root, funcs, n))
        line = (
            f"{done} of {total} public functions have a complete source and method entry; "
            f"the rest are listed as gaps. See [the bibliography](docs/pages/bibliography.md)."
        )
        text = rp.read_text(encoding="utf-8")
        a, rest = text.split(MARK[0], 1)
        b = rest.split(MARK[1], 1)[1]
        out["README.md"] = f"{a}{MARK[0]}\n{line}\n{MARK[1]}{b}"
    return out


def _sources_line(root: Path, d: dict, name: str) -> str:
    """Return the Sources line that ends a function section of the user page."""
    e = entry_of(d["funcs"], name)
    if e is None:
        return "**Sources:** in the gap list; sources and method not written yet."
    if e.get("kind") == "same-as":
        return f"**Sources:** same method as `{e.get('of', '')}`."
    bits = [
        short(r.get("work", ""), d["works"].get(r.get("work"), {}))
        + " ("
        + READ_WORDS.get(r.get("read"), "")
        + ")"
        for r in e.get("refs", [])
    ]
    done = complete(root, d["funcs"], name)
    text = "; ".join(bits) or (
        "defined or derived in the method section" if done else "no source is named"
    )
    gap = "" if done else f" Gap: {d['gaps'].get(name, 'not complete')}."
    return f"**Sources:** {text}.{gap}"


def main(argv: list[str]) -> int:
    """Command line."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        for path, text in generate(root).items():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(text, encoding="utf-8")
        return 0
    if "--check" in argv:
        faults = check_faults(root)
        for f in faults:
            print(f"bibliography: {f}")
        if not faults:
            print("bibliography: ok")
        return 1 if faults else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
