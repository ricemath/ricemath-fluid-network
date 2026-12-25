# Copyright (c) 2026 Kevin J. Rice
"""Replay in four threads (same bits as one thread) and keep the GIL state across the import."""

import multiprocessing
import multiprocessing.queues
import os
import sys
import sysconfig
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

from .test_replay import read_rows
from .test_threads import outcome


def probe(queue: "multiprocessing.queues.Queue[tuple[object, object]]") -> None:
    """Report the GIL state before and after the import, in a fresh interpreter."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = check() if check else None
    import pyrmathfluidnetwork  # noqa: F401  # keep the import: it is the thing under test

    after = check() if check else None
    queue.put((before, after))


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
        queue = context.Queue()
        child = context.Process(target=probe, args=(queue,))
        child.start()
        before, after = queue.get(timeout=60)
        child.join(timeout=60)
    finally:
        os.environ.pop("PYTHON_GIL", None)
        if previous is not None:
            os.environ["PYTHON_GIL"] = previous
    if before is False:
        assert after is False
