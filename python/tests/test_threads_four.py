# Copyright (c) 2026 Kevin J. Rice
"""Replay in four threads (same bits as one thread) and keep the GIL state across the import."""

import os
import subprocess
import sys
import sysconfig
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

from .test_replay import read_rows
from .test_threads import outcome

PROBE = (
    "import sys\n"
    "check = getattr(sys, '_is_gil_enabled', None)\n"
    "before = check() if check else None\n"
    "import pyrmathfluidnetwork\n"
    "after = check() if check else None\n"
    "print(before, after)\n"
)


def test_four_threads_equal_one_thread() -> None:
    """Given four threads, when each replay row runs, then every result has the serial bits."""
    started = monotonic()
    rows = read_rows()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(outcome, rows))
    assert results == serial
    assert monotonic() - started < 30


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it stays off."""
    env = {k: v for k, v in os.environ.items() if k != "PYTHON_GIL"}
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        env["PYTHON_GIL"] = "0"  # Only a free-threaded build accepts this setting.
    done = subprocess.run(
        # argv[0] is a label; executable selects the current interpreter; stdin holds the code.
        args=["/python", "-"],
        input=PROBE,
        executable=sys.executable,
        env=env,
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    before, after = done.stdout.split()
    if before == "False":
        assert after == "False"
