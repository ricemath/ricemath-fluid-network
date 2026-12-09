"""Gate check: the npm release workflow publishes only on purpose.

Usage: python3 -I tools/check_npm_workflow.py [FILE] [--self-test]
FILE defaults to .github/workflows/npm.yml. Standard library only.

Rules:
  1. Every tag trigger is exactly 'npm-v*'.
  2. Every `npm publish` line without --dry-run sits in a job that has
     `environment: npm` and an `if:` that requires a tag (github.ref_type == 'tag').
     Such a line therefore cannot run on workflow_dispatch.
  3. The workflow checks the tag against npm-v$version from wasm/js/package.json.
  4. Every `uses:` line is pinned by a 40-character commit sha with a version comment.
Exit 0 when the file passes; otherwise print each failure with file and line and exit 1.
"""

import re
import sys
from pathlib import Path

DEFAULT_PATH = ".github/workflows/npm.yml"
JOB_LINE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAG_LINE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
USES_OK = re.compile(r"@[0-9a-f]{40}\s+#\s+\S")


def strip_comment(line: str) -> str:
    """Return the line without a YAML comment that starts after whitespace."""
    return re.sub(r"\s+#.*$", "", line)


def split_jobs(lines: list[str]) -> dict[str, list[int]]:
    """Map each job name to the 0-based indexes of its lines."""
    jobs: dict[str, list[int]] = {}
    current = None
    in_jobs = False
    for index, line in enumerate(lines):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB_LINE.match(line)
        if match:
            current = match.group(1)
            jobs[current] = []
            continue
        if current is not None:
            jobs[current].append(index)
    return jobs


def check_tags(name: str, lines: list[str]) -> list[str]:
    """Require every tag trigger to be exactly 'npm-v*'."""
    failures: list[str] = []
    tag_seen = False
    for index, line in enumerate(lines):
        match = TAG_LINE.match(line)
        if match:
            tag_seen = True
            if match.group(1).strip() != "'npm-v*'":
                failures.append(
                    f"{name}:{index + 1}: tag pattern must be exactly 'npm-v*': {line.strip()}"
                )
    if not tag_seen:
        failures.append(f"{name}: tag pattern: no tags trigger; it must be ['npm-v*']")
    return failures


def check_publish_lines(name: str, lines: list[str]) -> list[str]:
    """Require each real publish to sit in a tag-only job with environment npm."""
    failures: list[str] = []
    for job, indexes in split_jobs(lines).items():
        body = [strip_comment(lines[i]) for i in indexes]
        for pos, line in enumerate(body):
            if re.match(r"^\s*(-\s+)?name:", line):
                continue  # a step name is text, not a command
            if "npm publish" not in line or "--dry-run" in line:
                continue
            line_no = indexes[pos] + 1
            if not any(re.match(r"^    environment:\s*npm\s*$", b) for b in body):
                failures.append(
                    f"{name}:{line_no}: publish job {job} has no environment: npm "
                    f"(a publish must use environment npm)"
                )
            condition = [b for b in body if re.match(r"^    if:", b)]
            if not condition or "github.ref_type == 'tag'" not in condition[0]:
                failures.append(
                    f"{name}:{line_no}: publish in job {job} can run on workflow_dispatch: "
                    f"its if: must require github.ref_type == 'tag'"
                )
    return failures


def check_uses(name: str, lines: list[str]) -> list[str]:
    """Require every action to be pinned by a 40-character commit sha."""
    failures: list[str] = []
    for index, line in enumerate(lines):
        if re.match(r"^\s*(-\s+)?uses:", line) and not USES_OK.search(line):
            failures.append(
                f"{name}:{index + 1}: action must be pinned by a 40-character commit sha "
                f"with a version comment: {line.strip()}"
            )
    return failures


def check_text(name: str, text: str) -> list[str]:
    """Return one message for each rule the workflow text breaks."""
    lines = text.splitlines()
    failures = check_tags(name, lines) + check_publish_lines(name, lines)
    if "npm-v$version" not in text or "wasm/js/package.json" not in text:
        failures.append(
            f"{name}: tag/version check missing: the tag must equal npm-v + the version "
            f"in wasm/js/package.json"
        )
    return failures + check_uses(name, lines)


GOOD = """\
name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Check the tag against the package version
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$TAG" = "npm-v$version"
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test() -> list[str]:
    """Check the check: the good sample passes and each broken variant fails."""
    problems: list[str] = []
    if check_text("good", GOOD):
        problems.append("self-test: the good sample failed")

    def expect(label: str, text: str, needle: str) -> None:
        messages = check_text(label, text)
        if not any(needle in m for m in messages):
            problems.append(f"self-test: {label} did not fail with {needle!r}: {messages}")

    expect(
        "dispatch-publish",
        GOOD.replace(
            "        working-directory: wasm/js\n  publish:",
            "        working-directory: wasm/js\n      - run: npm publish --access public\n"
            "        working-directory: wasm/js\n  publish:",
            1,
        ),
        "can run on workflow_dispatch",
    )
    expect("no-environment", GOOD.replace("    environment: npm\n", ""), "environment: npm")
    expect("tag-pattern", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern")
    expect(
        "no-version-check",
        GOOD.replace('          test "$TAG" = "npm-v$version"\n', ""),
        "tag/version check missing",
    )
    expect(
        "unpinned-action",
        GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "@v4"),
        "40-character commit sha",
    )
    return problems


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file; return the exit status."""
    paths = [a for a in argv if a != "--self-test"]
    if "--self-test" in argv:
        problems = self_test()
        for problem in problems:
            sys.stderr.write(problem + "\n")
        if problems:
            return 1
        print("check_npm_workflow self-test: ok")
        if not paths:
            return 0
    paths = paths or [DEFAULT_PATH]
    status = 0
    for path in paths:
        text = Path(path).read_text(encoding="utf-8")
        for message in check_text(path, text):
            sys.stderr.write(message + "\n")
            status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
