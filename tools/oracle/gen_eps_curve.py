"""Generate one-step reference levels of a variable-area tank in a network with mpmath.

A reservoir feeds the tank through two equal Hazen-Williams pipes joined at a junction with
no demand, so the tank inflow is closed form. No crate code is used.
"""

import argparse
import pathlib
import platform
from importlib.metadata import version
from itertools import pairwise

from formulas import HW_N, hazen_williams_resistance
from mpmath import mp, mpf

CURVE = ((0.0, 0.0), (2.0, 10.0), (3.0, 30.0), (6.0, 45.0))
RESERVOIR, ELEVATION, LENGTH, DIAMETER, ROUGHNESS = 60.0, 40.0, 400.0, 0.3, 120.0


def interp(points: list, x: mpf) -> mpf:
    """Interpolate linearly on the segment that holds `x`."""
    for (a, b), (c, d) in pairwise(points):
        if x <= c:
            return b + (x - a) * (d - b) / (c - a)
    message = "outside the curve"
    raise ValueError(message)


def inflow(level: mpf) -> mpf:
    """Return the flow into the tank through the two pipes in series."""
    total = 2 * hazen_williams_resistance(mpf(LENGTH), mpf(DIAMETER), mpf(ROUGHNESS))
    drop = mpf(RESERVOIR) - mpf(ELEVATION) - level
    return mp.sign(drop) * (abs(drop) / total) ** (1 / HW_N)


def step(level: mpf, q: mpf, dt: mpf) -> mpf:
    """Add `q * dt` to the stored volume and return the level."""
    points = [(mpf(h), mpf(v)) for h, v in CURVE]
    volume = interp(points, level) + q * dt
    return interp([(v, h) for h, v in points], volume)


def main() -> None:
    """Write the reference rows with the caller's explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = [(f"# generator: tools/oracle/gen_eps_curve.py 1.0; date {date}; "
              f"python {platform.python_version()}; mpmath {version('mpmath')} at 60 digits"),
             "# args: initial level (m), step (s)",
             "level\tdt\teuler\ttrapezoidal"]
    with mp.workdps(60):
        for start, dt in ((1.5, 100.0), (2.5, 100.0), (1.9, 60.0), (4.0, 50.0)):
            level, span = mpf(start), mpf(dt)
            first = inflow(level)
            euler = step(level, first, span)
            trapezoidal = step(level, (first + inflow(euler)) / 2, span)
            lines.append(f"{start!r}\t{dt!r}\t{float(euler)!r}\t{float(trapezoidal)!r}")
    dest = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    (dest / "eps_curve.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
