"""Gate check: no file under .github/workflows/ names a retired GitHub macOS runner.

Usage: python3 -I tools/check_workflow_runners.py [--self-test]
GitHub retired the runners macos-13 and macos-14. Use macos-15-intel (x86_64) and macos-15 (arm64).
Exit 0 when no workflow file names a retired runner; otherwise print each line and exit 1.
"""

import re
import sys
from pathlib import Path

RETIRED = re.compile(r"\bmacos-1[34]\b")


def find_retired(name: str, text: str) -> list[str]:
    """Return one message for each line of text that names a retired macOS runner."""
    return [
        f"{name}:{number}: retired macOS runner (use macos-15-intel or macos-15): {line.strip()}"
        for number, line in enumerate(text.splitlines(), 1)
        if RETIRED.search(line)
    ]


def self_test() -> list[str]:
    """Check the check itself; return one message for each failed case."""
    cases = [
        ("runs-on: macos-13\n", 1),
        ("- os: macos-14\n", 1),
        ("- os: macos-13\n- os: macos-14\n", 2),
        ("- os: macos-15-intel\n- os: macos-15\n- os: macos-latest\n", 0),
        ("- os: macos-130\n", 0),
        ("", 0),
    ]
    return [
        f"self-test: {text!r} gave {len(find_retired('a.yml', text))}, want {want}"
        for text, want in cases
        if len(find_retired("a.yml", text)) != want
    ]


def main() -> int:
    """Run the self-test (--self-test) or check every workflow file; return the exit code."""
    if "--self-test" in sys.argv[1:]:
        errors = self_test()
        if not errors:
            sys.stdout.write("check_workflow_runners: self-test ok\n")
    else:
        errors = []
        for path in sorted(Path(".github/workflows").glob("*.y*ml")):
            errors += find_retired(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        sys.stderr.write(f"gate: ERROR: {error}\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
