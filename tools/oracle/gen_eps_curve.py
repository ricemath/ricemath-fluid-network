"""Generate one-step levels of a curve tank fed by two equal Hazen-Williams pipes.

The junction between the pipes has no demand, so the inflow is closed form. No crate code is used.
"""

import pathlib
import platform
import sys
from importlib.metadata import version
from itertools import pairwise
from typing import Any

from formulas import HW_N, hazen_williams_resistance
from mpmath import mp, mpf

type Number = Any
CURVE = ((0, 0), (2, 10), (3, 30), (6, 45))
HEAD, LENGTH, DIAMETER, ROUGHNESS = 20, 400, "0.3", 120


def interp(points: tuple, x: Number) -> Number:
    """Interpolate linearly on the segment that holds `x`."""
    for (a, b), (c, d) in pairwise(points):
        if x <= c:
            return b + (x - a) * mpf(d - b) / (c - a)
    message = "outside the curve"
    raise ValueError(message)


def inflow(level: Number) -> Number:
    """Return the flow into the tank; `HEAD` is the reservoir head above the tank base."""
    total = 2 * hazen_williams_resistance(mpf(LENGTH), mpf(DIAMETER), mpf(ROUGHNESS))
    return mp.sign(HEAD - level) * (abs(HEAD - level) / total) ** (1 / HW_N)


def step(level: Number, q: Number, dt: Number) -> Number:
    """Add `q * dt` to the stored volume and return the level."""
    inverse = tuple((v, h) for h, v in CURVE)
    return interp(inverse, interp(CURVE, level) + q * dt)


def main() -> None:
    """Write the reference rows; the one argument is the date."""
    head = (f"# generator: tools/oracle/gen_eps_curve.py 1.0; date {sys.argv[1]}; "
            f"python {platform.python_version()}; mpmath {version('mpmath')} at 60 digits")
    lines = [head, "# args: initial level (m), step (s)", "level\tdt\teuler\ttrapezoidal"]
    with mp.workdps(60):
        for start, dt in (("1.5", 100), ("2.5", 100), ("1.9", 60), ("4", 50)):
            level = mpf(start)
            first = inflow(level)
            euler = step(level, first, dt)
            trap = step(level, (first + inflow(euler)) / 2, dt)
            lines.append(f"{float(level)!r}\t{float(dt)!r}\t{float(euler)!r}\t{float(trap)!r}")
    dest = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    (dest / "eps_curve.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
