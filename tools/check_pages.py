"""Check the user pages and functions.md. Option: --self-test."""

import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BASE = "https://github.com/ricemath/ricemath-fluid-network/blob/main/"
# Each item: the name, then the page path.
_LANGS = (
    "Rust README.md|Go go/README.md|Python python/README.md|"
    "JavaScript and TypeScript wasm/js/README.md|C docs/c-api.md|R r/README.md|Perl docs/perl.md|"
    "Java java/README.md|Ada docs/ada.md|Kotlin kotlin/README.md|Fortran fortran/README.md|"
    "MATLAB and Octave docs/matlab.md|"
    "C# and .NET csharp/README.md|Excel docs/excel.md|PHP php/README.md|Swift swift/README.md|"
    "Visual Basic vb/README.md|COBOL cobol/README.md"
)


def _link(item: str) -> str:
    """Give the Markdown link of one language item."""
    name, _, target = item.rpartition(" ")
    return f"[{name}]({BASE}{target})"


LANGUAGES = "**Languages:** " + " | ".join(_link(i) for i in _LANGS.split("|"))
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARK
)
_BAN = (
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap"
)
BANNED = _BAN.split("|")
NOTES = "\n## Technical notes"
_PG = (
    "README.md r/README.md python/README.md wasm/js/README.md go/README.md "
    "fortran/README.md java/README.md csharp/README.md cobol/README.md "
    "kotlin/README.md php/README.md swift/README.md vb/README.md "
    "docs/*.md docs/pages/*.md docs/guide/numbers-with-an-uncertainty.md"
)
PAGES = _PG.split()
CANON = "docs/pages/functions.md"
NO_FUNCTIONS = (
    "functions.md",
    "under-construction.md",
    "numbers-with-an-uncertainty.md",
)


def crate_functions(lib_text: str) -> list[str]:
    """Lowercase names in the `pub use` lines of the crate root.

    The `_u` and `_propagate` forms are left out: the section of the plain function covers them.
    """
    names = []
    for stmt in re.findall(r"^pub use [^;]*;", lib_text, re.MULTILINE | re.DOTALL):
        for word in re.findall(r"[A-Za-z_][A-Za-z_0-9]*", stmt.partition("::")[2]):
            if word.islower() and word not in ("crate", "self") and word not in names:
                names.append(word)
    forms = {f"{n}{end}" for n in names for end in ("_u", "_propagate")}
    return [n for n in names if n not in forms]


def norm(name: str) -> str:
    """Give a name without case and without underscores."""
    return name.replace("_", "").lower()


def sections(text: str) -> dict[str, str | None]:
    """Map each `###` header (name only) to its In-plain-words paragraph or None."""
    found = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title, _, body = part.partition("\n")
        name = title.strip().strip("`").split("(")[0].strip("` ")
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        found[name] = " ".join(m.group(1).split()) if m else None
    return found


def match(name: str, funcs: list[str]) -> str | None:
    """Give the crate function that a page header names, or None."""
    for f in funcs:
        key = norm(f)
        n = norm(name)
        if n == key or n == "new" + key:
            return f
    return None


def check_canon(text: str, funcs: list[str]) -> list[str]:
    """Check that functions.md has a section for each function."""
    faults = []
    secs = sections(text)
    for f in funcs:
        if f not in secs:
            faults.append(f"no ### header for the function {f}")
        elif not secs[f]:
            faults.append(f"no In plain words paragraph for {f}")
    return faults


def check_page(label: str, text: str, canon: dict, funcs: list[str]) -> list[str]:
    """Faults of one page; none when the page has no user-page line."""
    if MARK not in text:
        return []
    faults = []
    base = Path(label).name
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    if base not in NO_FUNCTIONS and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text.partition(NOTES)[0]
    faults += [f"banned text: {b}" for b in BANNED if b in body]
    if base in NO_FUNCTIONS:
        return faults
    if PREP in text:
        return faults
    secs = sections(text)
    seen = set()
    for name, para in secs.items():
        f = match(name, funcs)
        if f is None:
            continue
        seen.add(f)
        if para != canon.get(f):
            faults.append(
                f"the In plain words paragraph of {name} differs from functions.md"
            )
    skip = re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE)
    skipped = {
        match(w, funcs) for line in skip for w in re.findall(r"[A-Za-z_0-9]+", line)
    }
    faults += [
        f"function {f} is neither documented nor named in a Not in this language line"
        for f in funcs
        if f not in seen and f not in skipped
    ]
    return faults


def run(root: Path) -> tuple[list[str], int, int]:
    """Check all pages under root; give the faults, the function count and the page count."""
    funcs = crate_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    canon_text = (root / CANON).read_text(encoding="utf-8")
    problems = [f"{CANON}: {x}" for x in check_canon(canon_text, funcs)]
    canon = sections(canon_text)
    paths = sorted({p for pat in PAGES for p in root.glob(pat)})
    for path in paths:
        label = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8")
        problems += [f"{label}: {x}" for x in check_page(label, text, canon, funcs)]
    return problems, len(funcs), len(paths)


def self_test() -> None:
    """Check the checker on small pages, one fault at a time."""
    lib = "pub use a::{alpha_beta, Thing};\npub use b::gamma;\n"
    funcs = crate_functions(lib)
    assert funcs == ["alpha_beta", "gamma"], funcs
    one = "### alpha_beta\n\n**In plain words:** One.\n"
    canon_text = one + "\n### gamma\n\n**In plain words:** Two.\n"
    assert check_canon(canon_text, funcs) == []
    assert check_canon(one, funcs)
    assert check_canon(one + "\n### gamma\n\nx\n", funcs)
    canon = sections(canon_text)
    good = (
        f"{LANGUAGES}\n\n### AlphaBeta\n\n**In plain words:** One.\n\n### NewGamma\n\n"
        f"**In plain words:** Two.\n\n## Release notes\n\nx\n\n{FOOTER}\n"
    )
    assert check_page("p.md", good, canon, funcs) == []
    assert check_page("p.md", "no marker, nothing checked", canon, funcs) == []
    def bad(text: str, word: str) -> None:
        out = check_page("p.md", text, canon, funcs)
        assert any(word in x for x in out), (word, out)

    bad(good.replace("### NewGamma\n\n**In plain words:** Two.\n\n", ""), "gamma")
    bad(
        good.replace("**In plain words:** Two.", "**In plain words:** Changed."),
        "differs",
    )
    bad(good.replace("justanyone.com", "example.org"), "footer")
    bad(good.replace(LANGUAGES, "**Languages:** none"), "Languages")
    bad(good.replace("## Release notes", "## Notes"), "Release notes")
    bad(good.replace("x\n\n---", "see PLAN.md\n\n---"), "banned text: PLAN.md")
    ok_tech = good.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER)
    assert check_page("p.md", ok_tech, canon, funcs) == []
    gone = "### NewGamma\n\n**In plain words:** Two.\n\n"
    skipped = good.replace(gone, "Not in this language: Gamma\n\n")
    assert check_page("p.md", skipped, canon, funcs) == []
    assert "cobol/README.md" in PAGES
    stub = f"{PREP}\n\nStub.\n\n## Release notes\n\nNo release yet.\n\n"
    prep = f"{LANGUAGES}\n\n" + stub + FOOTER + "\n"
    assert check_page("kotlin/README.md", prep, canon, funcs) == []
    bad("".join(prep.partition(PREP)[::2]), "gamma")
    print("check_pages self-test: ok")


def main() -> int:
    """Run the self-test or the page check; give the exit code."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    problems, nfuncs, npages = run(Path.cwd())
    for p in problems:
        print("FAIL", p)
    if problems:
        return 1
    print(f"check_pages: {nfuncs} functions, {npages} pages looked at: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
