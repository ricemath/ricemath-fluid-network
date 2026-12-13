#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Usage: python3 -I tools/check_pages.py [--self-test]
"""
import glob
import os
import re
import sys

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-fluid-network/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"


def _lang(name, path):
    return f"[{name}]({path})"


def _uc(name, key):
    return _lang(name + " (under construction)", UC + key)


LANGUAGES = "**Languages:** " + " | ".join([
    _lang("Rust", BASE + "README.md"),
    _lang("Go", BASE + "go/README.md"),
    _lang("Python", BASE + "python/README.md"),
    _lang("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    _lang("C", BASE + "docs/c-api.md"),
    _uc("R", "r"),
    _lang("Perl", BASE + "docs/perl.md"),
    _uc("Java", "java"),
    _uc("Ada", "ada"),
    _uc("Kotlin", "kotlin"),
    _uc("Fortran", "fortran"),
    _lang("MATLAB and Octave", BASE + "docs/matlab.md"),
    _uc("C# and .NET", "csharp"),
    _lang("Excel", BASE + "docs/excel.md"),
    _uc("PHP", "php"),
    _uc("Swift", "swift"),
    _uc("Visual Basic", "vb"),
])

FOOTER = f"""---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.

{MARK}"""

BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
NOTES = "\n## Technical notes"
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
CANON = "docs/pages/functions.md"
NO_FUNCTIONS = ("functions.md", "under-construction.md")


def crate_functions(lib_text):
    """Lowercase names in the `pub use` lines of the crate root."""
    names = []
    for stmt in re.findall(r"^pub use [^;]*;", lib_text, re.M | re.S):
        for word in re.findall(r"[A-Za-z_][A-Za-z_0-9]*", stmt.split("::", 1)[1]):
            if word.islower() and word not in ("crate", "self") and word not in names:
                names.append(word)
    return names


def norm(name):
    return name.replace("_", "").lower()


def sections(text):
    """Map each `###` header (name only) to its In-plain-words paragraph or None."""
    found = {}
    for part in re.split(r"^### ", text, flags=re.M)[1:]:
        title, _, body = part.partition("\n")
        name = title.strip().strip("`").split("(")[0].strip("` ")
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.S)
        found[name] = " ".join(m.group(1).split()) if m else None
    return found


def match(name, funcs, go=True):
    """The crate function that a page header names, or None."""
    for f in funcs:
        key = norm(f)
        n = norm(name)
        if n == key or (go and n == "new" + key):
            return f
    return None


def check_canon(text, funcs):
    faults = []
    secs = sections(text)
    for f in funcs:
        if f not in secs:
            faults.append(f"no ### header for the function {f}")
        elif not secs[f]:
            faults.append(f"no In plain words paragraph for {f}")
    return faults


def check_page(label, text, canon, funcs):
    """Faults of one page; none when the page has no user-page line."""
    if MARK not in text:
        return []
    faults = []
    base = os.path.basename(label)
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    if base not in NO_FUNCTIONS and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text.split(NOTES)[0]
    faults += [f"banned text: {b}" for b in BANNED if b in body]
    if base in NO_FUNCTIONS:
        return faults
    secs = sections(text)
    seen = set()
    for name, para in secs.items():
        f = match(name, funcs)
        if f is None:
            continue
        seen.add(f)
        if para != canon.get(f):
            faults.append(f"the In plain words paragraph of {name} differs from functions.md")
    skip = re.findall(r"^Not in this language:(.*)$", text, re.M)
    skipped = {match(w, funcs) for line in skip for w in re.findall(r"[A-Za-z_0-9]+", line)}
    faults += [f"function {f} is neither documented nor named in a Not in this language line"
               for f in funcs if f not in seen and f not in skipped]
    return faults


def run(root):
    with open(os.path.join(root, "src/lib.rs"), encoding="utf-8") as fh:
        funcs = crate_functions(fh.read())
    with open(os.path.join(root, CANON), encoding="utf-8") as fh:
        canon_text = fh.read()
    problems = [f"{CANON}: {x}" for x in check_canon(canon_text, funcs)]
    canon = sections(canon_text)
    paths = sorted({p for pat in PAGES for p in glob.glob(os.path.join(root, pat))})
    for path in paths:
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        label = os.path.relpath(path, root)
        problems += [f"{label}: {x}" for x in check_page(label, text, canon, funcs)]
    return problems, len(funcs), len(paths)


def self_test():
    lib = "pub use a::{alpha_beta, Thing};\npub use b::gamma;\n"
    funcs = crate_functions(lib)
    assert funcs == ["alpha_beta", "gamma"], funcs
    canon_text = "### alpha_beta\n\n**In plain words:** One.\n\n### gamma\n\n**In plain words:** Two.\n"
    assert check_canon(canon_text, funcs) == []
    assert check_canon("### alpha_beta\n\n**In plain words:** One.\n", funcs)
    assert check_canon("### alpha_beta\n\n**In plain words:** One.\n\n### gamma\n\nx\n", funcs)
    canon = sections(canon_text)
    good = (f"{LANGUAGES}\n\n### AlphaBeta\n\n**In plain words:** One.\n\n### NewGamma\n\n"
            f"**In plain words:** Two.\n\n## Release notes\n\nx\n\n{FOOTER}\n")
    assert check_page("p.md", good, canon, funcs) == []
    assert check_page("p.md", "no marker, nothing checked", canon, funcs) == []

    def bad(text, word):
        out = check_page("p.md", text, canon, funcs)
        assert any(word in x for x in out), (word, out)

    bad(good.replace("### NewGamma\n\n**In plain words:** Two.\n\n", ""), "gamma")
    bad(good.replace("**In plain words:** Two.", "**In plain words:** Changed."), "differs")
    bad(good.replace("justanyone.com", "example.org"), "footer")
    bad(good.replace(LANGUAGES, "**Languages:** none"), "Languages")
    bad(good.replace("## Release notes", "## Notes"), "Release notes")
    bad(good.replace("x\n\n---", "see PLAN.md\n\n---"), "banned text: PLAN.md")
    ok_tech = good.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER)
    assert check_page("p.md", ok_tech, canon, funcs) == []
    skipped = good.replace("### NewGamma\n\n**In plain words:** Two.\n\n", "Not in this language: Gamma\n\n")
    assert check_page("p.md", skipped, canon, funcs) == []
    print("check_pages self-test: ok")


def main():
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    problems, nfuncs, npages = run(os.getcwd())
    for p in problems:
        print("FAIL", p)
    if problems:
        return 1
    print(f"check_pages: {nfuncs} functions, {npages} pages looked at: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
