"""Check that workflow files pin actions correctly, offline.

Fails when a workflow file pins pypa/gh-action-pypi-publish to the retired commit,
or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
It never calls the network.

Usage:
  check_action_pins.py [--self-test] [workflow files...]
  With no file arguments, every .github/workflows/*.yml file is checked.
"""

import re
import sys
import tempfile
from pathlib import Path

RETIRED_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
CURRENT_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error strings for the workflow text."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if RETIRED_PYPI_PIN in line and "pypa/gh-action-pypi-publish@" in line:
            errors.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish is pinned to the retired "
                f"commit {RETIRED_PYPI_PIN}; use {CURRENT_PYPI_PIN} (v1.14.3)"
            )
        match = USES_RE.match(line)
        if match and "@" in match.group(1):
            ref = match.group(1).rsplit("@", 1)[1]
            if not SHA_RE.match(ref):
                errors.append(
                    f"{name}:{number}: uses ref is not 40 lowercase hex characters: {ref}"
                )
    return errors


def self_test() -> None:
    """Run the bad pin, short sha and correct file cases on real files."""
    good = (
        "steps:\n"
        f"  - uses: pypa/gh-action-pypi-publish@{CURRENT_PYPI_PIN} # v1.14.3\n"
    )
    bad_pin = good.replace(CURRENT_PYPI_PIN, RETIRED_PYPI_PIN)
    short_sha = "steps:\n  - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d\n"
    cases = (
        ("bad pin", bad_pin, True),
        ("short sha", short_sha, True),
        ("correct file", good, False),
    )
    with tempfile.TemporaryDirectory() as folder:
        for label, text, expect_error in cases:
            # Each case is a separate file in a fresh folder, so the check reads real files.
            path = Path(folder) / f"{label.replace(' ', '_')}.yml"
            path.write_text(text, encoding="utf-8")
            errors = check_text(str(path), path.read_text(encoding="utf-8"))
            if bool(errors) != expect_error:
                sys.exit(
                    f"check_action_pins self-test: {label}: "
                    f"expected error={expect_error}, got {errors}"
                )
    print("check_action_pins self-test: ok")


def main(argv: list[str]) -> int:
    """Check the given workflow files, or every workflow file by default."""
    if argv[:1] == ["--self-test"]:
        self_test()
        return 0
    paths = argv or sorted(str(p) for p in Path(".github/workflows").glob("*.yml"))
    errors = []
    for path in paths:
        errors.extend(check_text(str(path), Path(path).read_text(encoding="utf-8")))
    for error in errors:
        sys.stderr.write(f"gate: ERROR: {error}\n")
    if errors:
        return 1
    print(f"action pins: ok, {len(paths)} workflow files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
