"""Check the vendored number core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails the check and the message names the file.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def listed(folder: Path) -> dict[str, str]:
    """Return the path-to-hash map of the file lines of SNAPSHOT."""
    out = {}
    for line in (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            out[parts[2]] = parts[1]
    return out


def actual(folder: Path) -> list[str]:
    """Return the relative paths of every non-folder entry below the folder, except SNAPSHOT."""
    found = []
    for full in folder.rglob("*"):
        rel = full.relative_to(folder).as_posix()
        if rel != "SNAPSHOT" and (full.is_symlink() or not full.is_dir()):
            found.append(rel)
    return found


def check(folder: Path) -> list[str]:
    """Return the problems found in the folder."""
    problems = []
    want = listed(folder)
    for rel in sorted(actual(folder)):
        full = folder / rel
        if full.is_symlink() or not full.is_file():
            problems.append(f"linked or special file: {rel}")
        elif rel not in want:
            problems.append(f"extra file: {rel}")
    for rel, digest in sorted(want.items()):
        full = folder / rel
        if full.is_symlink():
            continue
        if not full.is_file():
            problems.append(f"missing file: {rel}")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            problems.append(f"changed file: {rel}")
    return problems


def expect(folder: Path, wanted: list[str]) -> None:
    """Fail when the problems of the folder are not the wanted list."""
    got = check(folder)
    if got != wanted:
        message = f"{folder.name}: wanted {wanted}, got {got}"
        raise SystemExit(message)


def self_test() -> None:
    """Run the check on copies below target/."""
    work = ROOT / "target" / "core-snapshot-selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        cases = ["ok", "changed", "extra", "missing", "linked"]
        for name in cases:
            shutil.copytree(DEFAULT, work / name)
        expect(work / "ok", [])
        with (work / "changed" / "src" / "lib.rs").open("ab") as fh:
            fh.write(b" ")
        expect(work / "changed", ["changed file: src/lib.rs"])
        (work / "extra" / "src" / "new.rs").write_bytes(b"")
        expect(work / "extra", ["extra file: src/new.rs"])
        (work / "missing" / "src" / "dual.rs").unlink()
        expect(work / "missing", ["missing file: src/dual.rs"])
        link = work / "linked" / "src" / "dual.rs"
        link.unlink()
        link.symlink_to(work / "linked" / "src" / "lib.rs")
        expect(work / "linked", ["linked or special file: src/dual.rs"])
    finally:
        shutil.rmtree(work, ignore_errors=True)
    sys.stdout.write("check_core_snapshot self-test: ok\n")


def main(argv: list[str]) -> int:
    """Run the self-test or the check of one folder."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    problems = check(Path(argv[0]) if argv else DEFAULT)
    for problem in problems:
        sys.stderr.write(f"check_core_snapshot: {problem}\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
