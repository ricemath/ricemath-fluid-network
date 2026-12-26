"""Check the vendored number core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails the check and the message names the file.
"""

import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def listed(folder):
    """The (hash, path) pairs of the file lines of SNAPSHOT."""
    out = {}
    with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                out[parts[2]] = parts[1]
    return out


def actual(folder):
    """The relative paths of every entry below the folder, except SNAPSHOT."""
    found = []
    for base, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.isdir(full) or os.path.islink(full):
                found.append(rel)
    return found


def check(folder):
    """The list of problems found in the folder."""
    problems = []
    want = listed(folder)
    have = actual(folder)
    for rel in sorted(have):
        full = os.path.join(folder, rel)
        if os.path.islink(full) or not os.path.isfile(full):
            problems.append(f"linked or special file: {rel}")
        elif rel not in want:
            problems.append(f"extra file: {rel}")
    for rel, digest in sorted(want.items()):
        full = os.path.join(folder, rel)
        if os.path.islink(full):
            continue
        if not os.path.isfile(full):
            problems.append(f"missing file: {rel}")
            continue
        with open(full, "rb") as fh:
            if hashlib.sha256(fh.read()).hexdigest() != digest:
                problems.append(f"changed file: {rel}")
    return problems


def self_test():
    """Runs the check on copies below target/."""
    work = os.path.join(ROOT, "target", "core-snapshot-selftest")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    try:

        def fresh(name):
            dest = os.path.join(work, name)
            shutil.copytree(DEFAULT, dest)
            return dest

        ok = fresh("ok")
        assert check(ok) == [], check(ok)
        changed = fresh("changed")
        with open(os.path.join(changed, "src", "lib.rs"), "ab") as fh:
            fh.write(b" ")
        assert check(changed) == ["changed file: src/lib.rs"], check(changed)
        extra = fresh("extra")
        with open(os.path.join(extra, "src", "new.rs"), "wb") as fh:
            fh.write(b"")
        assert check(extra) == ["extra file: src/new.rs"], check(extra)
        missing = fresh("missing")
        os.remove(os.path.join(missing, "src", "dual.rs"))
        assert check(missing) == ["missing file: src/dual.rs"], check(missing)
        linked = fresh("linked")
        os.remove(os.path.join(linked, "src", "dual.rs"))
        os.symlink(
            os.path.join(linked, "src", "lib.rs"),
            os.path.join(linked, "src", "dual.rs"),
        )
        assert check(linked) == ["linked or special file: src/dual.rs"], check(linked)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print("check_core_snapshot self-test: ok")


def main(argv):
    if argv == ["--self-test"]:
        self_test()
        return 0
    folder = argv[0] if argv else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
