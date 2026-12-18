# Copyright (c) 2026 Kevin J. Rice
"""Check the executable example, documented output and complete public API table."""

import re
import subprocess
import sys
from pathlib import Path

import pyrmathfluidnetwork as api

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read the nonempty text block immediately following the example marker."""
    marker = f"<!-- expected output of {example} -->\n```text\n"
    assert document.count(marker) == 1
    output, separator, _ = document.split(marker)[1].partition("```")
    assert separator
    assert output.strip()
    return output


def test_example_output() -> None:
    """Given the example, when run, then its output equals both language documents."""
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, "python/examples/example.py")
    result = subprocess.run(  # Execute the repository example with the current Python.
        # argv[0] is a label; executable selects the current interpreter.
        args=["/python", "python/examples/example.py"],
        executable=sys.executable,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert not result.stderr
    assert expected == output_block(
        (ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c"
    )


def test_document_sections_and_api() -> None:
    """Given the document, when read, then required sections and every export appear."""
    document = (ROOT / "docs/python.md").read_text()
    for section in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        assert f"## {section}\n" in document
    table = document.split("## API\n")[1].split("\n## ")[0]
    names = set(
        re.findall(
            r"`(\w+)`",
            "\n".join(
                line.split("|")[1]
                for line in table.splitlines()
                if line.startswith("|")
            ),
        )
    )
    assert names == set(vars(api)["__all__"])
