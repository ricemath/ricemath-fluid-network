# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathfluidnetwork

ROOT = Path(__file__).resolve().parents[2]


def compare(pair: list[object], *, free_threaded: bool) -> bool:
    """Return True when the pair (before, after) is right for this kind of Python."""
    before, after = pair
    if free_threaded:
        return before is False and after is False
    return before == after


def test_compare_rejects_wrong_pairs() -> None:
    """Given a wrong pair, when compared, then it is refused."""
    assert compare([True, True], free_threaded=False)
    assert not compare([True, False], free_threaded=False)
    assert not compare([False, True], free_threaded=True)
    assert not compare([True, True], free_threaded=True)
    assert compare([False, False], free_threaded=True)


def test_import_does_not_change_the_gil() -> None:
    """Given a fresh process, when the package loads, then the GIL state is right."""
    folder = str(Path(pyrmathfluidnetwork.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": folder}
    done = subprocess.run(  # Execute the probe with the current Python in a fresh process.
        args=["/python", "python/tests/gil_probe.py"],
        cwd=ROOT,
        executable=sys.executable,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    pair = json.loads(done.stdout)
    assert compare(pair, free_threaded=bool(sysconfig.get_config_var("Py_GIL_DISABLED"))), pair
