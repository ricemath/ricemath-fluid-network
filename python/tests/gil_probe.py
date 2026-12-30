# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import importlib
import json
import sys


def main() -> None:
    """Read sys._is_gil_enabled() before and after the import in this fresh process."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = check() if check else None
    package = importlib.import_module("pyrmathfluidnetwork")  # the import is measured

    after = check() if check else None
    assert package is not None
    sys.stdout.write(json.dumps([before, after]) + "\n")


if __name__ == "__main__":
    main()
