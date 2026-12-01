"""Require Usage, Examples, See also, and (for Result returns) Errors on public functions.

Scan Rust source tokens, retaining outer line docs and ignoring comments and literals.
This is a source convention check, not a Rust type resolver: Result aliases and
macro-generated items are outside its scope. Restricted pub(...) items are internal.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'//[^\n]*|/\*|\br(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|b?"(?:\\.|[^"\\])*"|b?\'(?:\\(?:u\{[^}]*\}|x..|.)|[^\'\\\n])\''
    r"|->|::|[A-Za-z_][A-Za-z_0-9]*|[^\s]",
    re.DOTALL,
)


def tokens(source: str) -> list[tuple[str, int]]:
    """Tokenize enough Rust syntax to separate functions from source examples."""
    result = []
    position = 0
    while match := TOKEN.search(source, position):
        value = match.group()
        position = match.end()
        if value == "/*":
            depth = 1
            for delimiter in re.finditer(r"/\*|\*/", source[position:]):
                depth += 1 if delimiter.group() == "/*" else -1
                if depth == 0:
                    position += delimiter.end()
                    break
            else:
                position = len(source)
        elif value.startswith("//"):
            if value.startswith("///") and not value.startswith("////"):
                result.append((value, match.start()))
        elif '"' in value or (value.startswith("'") and len(value) > 1):
            result.append(("LITERAL", match.start()))
        else:
            result.append((value, match.start()))
    return result


def attached_docs(items: list[str], index: int) -> list[str]:
    """Read the attached /// block through any intervening outer attributes."""
    lines = []
    index -= 1
    while index >= 0:
        if items[index].startswith("///"):
            lines.append(items[index][3:].strip())
            index -= 1
        elif items[index] == "]":
            depth = 1
            index -= 1
            while index >= 0 and depth:
                depth += (items[index] == "]") - (items[index] == "[")
                index -= 1
            if index < 0 or items[index] != "#":
                break
            index -= 1
        else:
            break
    return list(reversed(lines))


def doc_headings(items: list[str], index: int) -> set[str]:
    """Collect section headings outside Markdown code fences."""
    headings = set()
    fence = ""
    for line in attached_docs(items, index):
        if fence:
            if re.fullmatch(rf"{re.escape(fence[0])}{{{len(fence)},}}\s*", line):
                fence = ""
        elif opening := re.match(r"(`{3,}|~{3,})", line):
            fence = opening.group()
        elif line.startswith("# "):
            headings.add(line.rstrip("# ").strip())
    return headings


def returns_result(items: list[str], index: int) -> bool:
    """Check the return type after the parameter list, skipping generic bounds."""
    angles = 0
    while index < len(items):
        value = items[index]
        if value == "(" and angles == 0:
            break
        angles += (value == "<") - (value == ">")
        index += 1
    depth = 1
    index += 1
    while index < len(items) and depth:
        depth += (items[index] == "(") - (items[index] == ")")
        index += 1
    if items[index : index + 1] != ["->"]:
        return False
    index += 1
    if items[index : index + 1] == ["::"]:
        index += 1
    while index + 1 < len(items) and items[index + 1] == "::":
        index += 2
    return items[index : index + 2] == ["Result", "<"]


def public_functions(items: list[str]) -> Iterator[tuple[int, int]]:
    """Yield pub and fn token positions, including methods and qualified functions."""
    for index, value in enumerate(items):
        if value != "pub":
            continue
        cursor = index + 1
        while cursor < len(items) and items[cursor] in {
            "const", "async", "unsafe", "extern", "LITERAL",
        }:
            cursor += 1
        if items[cursor : cursor + 1] == ["fn"]:
            yield index, cursor


def check_source(source: str, name: str) -> list[str]:
    """Return file:line diagnostics for all missing public-function sections."""
    lexed = tokens(source)
    items = [value for value, _ in lexed]
    faults = []
    for public, function in public_functions(items):
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(items, function + 2):
            required.append("# Errors")
        headings = doc_headings(items, public)
        missing = [heading for heading in required if heading not in headings]
        if missing:
            line = source.count("\n", 0, lexed[public][1]) + 1
            faults.append(
                f"{name}:{line}: {items[function + 1]}: missing {', '.join(missing)}",
            )
    return faults


def main() -> int:
    """Check every Rust source file recursively and fail on any missing section."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        name = path.relative_to(ROOT).as_posix()
        faults.extend(check_source(path.read_text(encoding="utf-8"), name))
    if faults:
        print("\n".join(faults))
        return 1
    print("public function docs: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
