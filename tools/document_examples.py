"""Run Python examples from a worked examples page and compare their output."""

from __future__ import annotations

import contextlib
import io
import re
import sys
from pathlib import Path


def blocks(section: str, language: str) -> str:
    match = re.search(rf"```{language}\n(.*?)```", section, re.DOTALL)
    if match is None:
        raise ValueError(f"missing {language} block")
    return match.group(1)


def check(path: Path) -> int:
    page = path.read_text(encoding="utf-8")
    sections = re.split(r"^## .+$", page, flags=re.MULTILINE)[1:]
    if len(sections) < 3:
        raise ValueError("worked examples page needs at least three examples")
    for number, section in enumerate(sections, 1):
        code = blocks(section, "python")
        expected = blocks(section, "text")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            exec(compile(code, f"{path}:example-{number}", "exec"), {})
        if output.getvalue() != expected:
            raise ValueError(
                f"example {number} output differs: expected {expected!r}, "
                f"got {output.getvalue()!r}"
            )
    return len(sections)


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: document_examples.py PAGE")
    count = check(Path(sys.argv[1]))
    print(f"Python documentation examples: {count} passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
