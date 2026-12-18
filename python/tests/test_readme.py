# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme: section order, example output, absolute links and no work text."""

import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathfluidnetwork as api

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python/README.md"
PYPROJECT = ROOT / "python/pyproject.toml"


def examples(document: str) -> list[tuple[str, str]]:
    """Return each python block that has a text block after it, as (code, expected output)."""
    found = []
    pattern = re.compile(
        r"^( *)```python\n((?:(?! *```).*\n)*?)\1```\n\n\s*Output:\n\n"
        r"\1```text\n((?:(?! *```).*\n)*?)\1```",
        re.MULTILINE,
    )
    for match in pattern.finditer(document):
        indent = match.group(1)
        code, output = (
            "".join(line.removeprefix(indent) + "\n" for line in part.splitlines())
            for part in (match.group(2), match.group(3))
        )
        found.append((code, output))
    return found


def run_example(code: str) -> subprocess.CompletedProcess[str]:
    """Run one example with the current Python and the package of the repository."""
    path = [str(ROOT / "python"), os.environ.get("PYTHONPATH", "")]
    env = os.environ | {"PYTHONPATH": os.pathsep.join(p for p in path if p)}
    return subprocess.run(  # Run the readme example with the current Python.
        # argv[0] is a label; executable selects the current interpreter; stdin holds the code.
        args=["/python", "-"],
        executable=sys.executable,
        input=code,
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )


def test_readme_example_output() -> None:
    """Given the readme, when each example runs, then it prints the output block after it."""
    document = README.read_text(encoding="utf-8")
    blocks = examples(document)
    assert len(blocks) >= 22, len(blocks)
    for code, expected in blocks:
        result = run_example(code)
        assert not result.stderr, result.stderr.splitlines()[-1:]
        assert result.returncode == 0
        assert result.stdout == expected, (code, result.stdout.splitlines())


def test_readme_sections_and_links() -> None:
    """Given the readme, when read, then the sections are in order and every link is absolute."""
    document = README.read_text(encoding="utf-8")
    assert document.splitlines()[0] == "# pyrmathfluidnetwork"
    assert (
        "pip install pyrmathfluidnetwork"
        in document.split("## Install\n")[1].split("\n## ")[0]
    )
    order = [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    positions = [document.index(f"\n## {section}\n") for section in order]
    assert positions == sorted(positions)
    assert document.rstrip().endswith("<!-- user-page -->")
    links = re.findall(r"\]\(([^)]*)\)", document)
    assert links
    for link in links:
        assert link.startswith(("https://", "#")), link
        if link.startswith("#"):
            assert f"\n### `{link[1:]}`\n" in document, link


def test_each_public_function_has_a_section() -> None:
    """Given the package, when its functions are listed, each has a section and an _f32 form."""
    document = README.read_text(encoding="utf-8")
    functions = [n for n in api.FUNCTIONS if not n.endswith("_f32")]
    assert len(functions) >= 34
    for name in functions:
        assert f"\n### `{name}`\n" in document, name
        assert f"{name}_f32" in api.FUNCTIONS
        section = (
            document.split(f"\n### `{name}`\n")[1].split("\n### ")[0].split("\n## ")[0]
        )
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            assert f"**{label}:**" in section, (name, label)


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the urls are complete."""
    text = PYPROJECT.read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    assert "readme = {" not in text
    urls = text.split("[project.urls]\n")[1].split("\n[")[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert re.search(rf'^{key} = "https://', urls, re.MULTILINE), key


def test_no_work_text() -> None:
    """Given the readme, when read, then it holds no text about the work on the repository."""
    document = README.read_text(encoding="utf-8")
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in document, word
