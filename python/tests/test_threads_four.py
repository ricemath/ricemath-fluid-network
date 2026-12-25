# Copyright (c) 2026 Kevin J. Rice
"""Replay in four threads (same bits as one thread) and keep the GIL state across the import."""

import multiprocessing
import os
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
    "pipe.send((before, after))\n"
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
    previous = os.environ.pop("PYTHON_GIL", None)
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        os.environ["PYTHON_GIL"] = "0"  # Only a free-threaded build accepts this setting.
    try:
        context = multiprocessing.get_context("spawn")
        receiver, sender = context.Pipe(duplex=False)
        child = context.Process(target=exec, args=(PROBE, {"pipe": sender}))
        child.start()
        sender.close()  # With the parent copy closed, a dead child ends recv with EOFError.
        assert receiver.poll(60), "probe child sent no result in 60 s"
        before, after = receiver.recv()
        child.join(timeout=60)
    finally:
        os.environ.pop("PYTHON_GIL", None)
        if previous is not None:
            os.environ["PYTHON_GIL"] = previous
    if before is False:
        assert after is False
