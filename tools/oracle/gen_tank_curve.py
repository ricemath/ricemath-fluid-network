"""Generate tank curve data using exact fractions and independent numpy interpolation."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
from fractions import Fraction

import fluids
import mpmath
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
CURVES = [((0.7, 1.3), (2.1, 6.8), (5.9, 10.2)),
          ((1.2, 0.4), (1.8, 3.7), (4.3, 7.1), (5.6, 16.2), (9.1, 23.8))]
FUNCTIONS = ("curve_tank_volume", "curve_tank_level")
Dtype = type[np.float32] | type[np.float64]


def row(curve: list[tuple[float, float]], query: float, function: str) -> str:
    """Encode the count, coordinate pairs and query as exact float arguments."""
    args = [float(len(curve)), *(v for pair in curve for v in pair), query]
    return function + "\t" + ",".join(repr(v) for v in args)


def value_row(points: list[tuple[float, float]], x: float, dtype: Dtype) -> str:
    """Compute exact route O, the prescribed float mirror and independent route X."""
    left = max(i for i, pair in enumerate(points) if pair[0] <= x)
    a, b = points[left]
    exact = Fraction(b)
    mirrored = dtype(b)
    if left + 1 < len(points):
        c, d = points[left + 1]
        exact += (Fraction(x) - Fraction(a)) * ((Fraction(d) - Fraction(b)) /
                                               (Fraction(c) - Fraction(a)))
        mirrored += (dtype(x) - dtype(a)) * ((dtype(d) - dtype(b)) / (dtype(c) - dtype(a)))
    oracle = float(dtype(float(exact)))
    scale = abs(oracle)
    bound = float(np.finfo(dtype).eps) * scale + float(np.finfo(dtype).tiny)
    ratio = abs(float(mirrored) - oracle) / bound
    k = 2 ** math.ceil(math.log2(max(16.0, 4 * ratio)))
    xs, ys = zip(*points, strict=True)
    independent = float(np.interp(x, xs, ys))
    return f"-\t{oracle!r}\t{scale!r}\t{k}\t{independent!r}\tup"


def generate(dtype: Dtype, date: str) -> str:
    """Build ordered value groups and six named error rows for each function."""
    lines = [
        f"# generator: tools/oracle/gen_tank_curve.py 1.0; date {date}; "
        f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}; fluids {fluids.__version__}",
        f"# type: {dtype.__name__}; args: n, n (level m, volume m^3) pairs, query",
        "# O: exact Fractions of the prescribed interpolation, rounded to the type",
        "# bound: k (eps scale + tiny); scale = |o|; tiny = smallest normal value",
        "# k: least power of two >= four times float mirror error units, at least 16",
        "# X: numpy.interp float64; |y-x| <= bound + |x-o|",
        "# P: mono up within each curve/function group; exact knots and inverse in Rust",
        "# error: InvalidInput:curve, InvalidInput:level or InvalidInput:volume",
        "function\targs\terror\to\tscale\tk\tx\tmono\tgroup",
    ]
    for group, raw in enumerate(CURVES):
        curve = [(float(dtype(h)), float(dtype(v))) for h, v in raw]
        for function in FUNCTIONS:
            points = curve if function == FUNCTIONS[0] else [(v, h) for h, v in curve]
            queries = [p[0] for p in points]
            queries += [float(dtype(points[0][0] + f * (points[-1][0] - points[0][0])))
                        for f in (0.23, 0.67)]
            for x in sorted(queries):
                lines.append(row(curve, x, function) + "\t" + value_row(points, x, dtype) +
                             f"\t{group}-{function}")
    for function in FUNCTIONS:
        name = "level" if function == FUNCTIONS[0] else "volume"
        for curve, query, error in [
            ([(1.0, 2.0)], 1.0, "curve"),
            ([(2.0, 2.0), (1.0, 3.0)], 2.0, "curve"),
            ([(1.0, 2.0), (2.0, math.nan)], 1.0, "curve"),
            ([(1.0, 2.0), (2.0, 3.0)], 0.0, name),
            ([(1.0, 2.0), (2.0, 3.0)], 4.0, name),
            ([(1.0, 2.0), (2.0, 3.0)], math.nan, name),
        ]:
            lines.append(row(curve, query, function) + f"\tInvalidInput:{error}\t-\t-\t-\t-\t-\t-")
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write both type-specific data files with the caller's explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dest = ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for suffix, dtype in [("", np.float64), ("_f32", np.float32)]:
        (dest / f"tank_curve{suffix}.tsv").write_text(generate(dtype, args.date), encoding="utf-8")


if __name__ == "__main__":
    main()
