# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme: the example output, absolute links and no work text."""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python/README.md"
PYPROJECT = ROOT / "python/pyproject.toml"


def example_and_output(document: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    code, separator, rest = document.partition("```python\n")
    assert separator
    code, separator, rest = rest.partition("```\n")
    assert separator
    output, separator, rest = rest.partition("```text\n")
    assert separator
    output, separator, _ = rest.partition("```")
    assert separator
    assert output.strip()
    return code, output


def test_readme_example_output() -> None:
    """Given the readme, when its example runs, then it prints the output block after it."""
    code, expected = example_and_output(README.read_text(encoding="utf-8"))
    path = [str(ROOT / "python"), os.environ.get("PYTHONPATH", "")]
    env = dict(os.environ, PYTHONPATH=os.pathsep.join(p for p in path if p))
    result = subprocess.run(  # Run the readme example with the current Python.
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
    assert not result.stderr, result.stderr.splitlines()[-1:]
    assert result.returncode == 0
    assert result.stdout == expected, result.stdout.splitlines()


def test_readme_sections_and_links() -> None:
    """Given the readme, when read, then the sections are present and every link is absolute."""
    document = README.read_text(encoding="utf-8")
    assert document.splitlines()[0] == "# pyrmathfluidnetwork"
    assert "pip install pyrmathfluidnetwork" in document.split("## Install\n")[1].split("\n## ")[0]
    for section in ("Install", "Example", "Rust core", "Licence"):
        assert f"\n## {section}\n" in document
    links = re.findall(r"\]\(([^)]*)\)", document)
    assert links
    for link in links:
        assert link.startswith("https://"), link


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
