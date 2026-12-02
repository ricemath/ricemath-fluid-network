"""Generate tank time/step data with Fraction arithmetic and independent numpy values."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
from fractions import Fraction as F
from importlib.metadata import version
from itertools import chain

import mpmath
import numpy as np

CURVES = [((0.5, 1.3), (2.1, 6.8), (4.0, 10.2)),
          ((0.5, 0.4), (1.0, 3.7), (2.3, 7.1), (3.6, 16.2), (4.0, 23.8))]
Dtype = type[np.float32] | type[np.float64]


def interp(points: list, query: F) -> F:
    """Interpolate exactly in rational arithmetic, independently of numpy."""
    for (a, b), (c, d) in zip(points, points[1:], strict=False):
        if query <= c:
            return b + (query-a)*(d-b)/(c-a)
    return points[-1][1]


def evaluate(function: str, args: list[float], dtype: Dtype) -> tuple:
    """Return rational O, prescribed typed mirror, and independent float64 X."""
    if function == "tank_fill_time":
        _, _, lo, hi, diameter, level, q = args
        gap = F(hi)-F(level) if q > 0 else F(level)-F(lo)
        with mpmath.workdps(60):
            pi = F(str(mpmath.pi))
        exact = gap*pi*F(diameter)**2/4/abs(F(q))
        area = dtype(math.pi)*dtype(diameter)*dtype(diameter)/dtype(4)
        mirror = (dtype(hi)-dtype(level) if q > 0 else dtype(level)-dtype(lo))*area/abs(dtype(q))
        return exact, mirror, float(gap)*np.pi*diameter**2/4/abs(q)
    n = int(args[0])
    points = list(zip(args[1:2*n+1:2], args[2:2*n+1:2], strict=True))
    level, q = args[2*n+1:2*n+3]
    rational = [(F(h), F(v)) for h, v in points]
    volume = interp(rational, F(level))
    h, v = zip(*points, strict=True)
    x_volume = np.interp(level, h, v)
    pair = next((pair for pair in zip(points, points[1:], strict=False) if level < pair[1][0]), None)
    mirrored = dtype(v[-1])
    if pair is not None:
        (a, b), (c, d) = pair
        mirrored = dtype(b)+(dtype(level)-dtype(a))*((dtype(d)-dtype(b))/(dtype(c)-dtype(a)))
    if function == "curve_tank_fill_time":
        gap = F(v[-1])-volume if q > 0 else volume-F(v[0])
        mirror = (dtype(v[-1])-mirrored if q > 0 else mirrored-dtype(v[0]))/abs(dtype(q))
        return gap/abs(F(q)), mirror, (v[-1]-x_volume if q > 0 else x_volume-v[0])/abs(q)
    dt = args[-1]
    target = min(F(v[-1]), max(F(v[0]), volume+F(q)*F(dt)))
    target_m = min(dtype(v[-1]), max(dtype(v[0]), mirrored+dtype(q)*dtype(dt)))
    inverse = [(v, h) for h, v in points]
    pair = next((p for p in zip(inverse, inverse[1:], strict=False) if target_m < p[1][0]), None)
    mirror = dtype(h[-1])
    if pair is not None:
        (a, b), (c, d) = pair
        mirror = dtype(b)+(target_m-dtype(a))*((dtype(d)-dtype(b))/(dtype(c)-dtype(a)))
    return interp([(v, h) for h, v in rational], target), mirror, np.interp(x_volume+q*dt, v, h)


def generate(dtype: Dtype, date: str) -> str:
    """Encode value rows and the six requested input errors."""
    lines = [(f"# generator: tools/oracle/gen_tank_time.py 1.0; date {date}; python "
              f"{platform.python_version()}; mpmath {version('mpmath')}; numpy {np.__version__}; "
              f"scipy {version('scipy')}; fluids {version('fluids')}"),
             "# O: exact Fractions (pi at 60 digits), rounded to type; X: numpy float64/interp",
             "# args: tank (elevation,init,min,max,diameter),level,inflow; or n,n pairs,level,inflow[,dt]",
             "# bound: k (eps scale + tiny); scale=|o|; k=least 2^n >=4 mirror error units and >=16",
             "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"]
    cases = [("tank_fill_time", [0, 2, 0.5, 4, 2, h, q], "-")
             for h in (0.5, 2, 4) for q in (-0.3, 0.02, 1)]
    for curve in CURVES:
        prefix = [len(curve), *chain.from_iterable(curve), 2]
        for i, q in enumerate((-0.3, 0.02, 1)):
            cases.extend([("curve_tank_fill_time", [*prefix, q], "-"),
                          ("curve_tank_step", [*prefix, q, (60, 3600, 60)[i]], "-")])
    base = [3, *chain.from_iterable(CURVES[0]), 2]
    cases.extend([("tank_fill_time", [0, 2, 0.5, 4, 2, 2, math.nan], "InvalidInput:inflow"),
                  ("curve_tank_step", [*base, 1, 0], "InvalidInput:dt"),
                  ("tank_fill_time", [0, 2, 0.5, 4, 2, 5, 1], "InvalidInput:level"),
                  ("curve_tank_fill_time", [2, 0, 2, 1, 1, 0.5, 1], "InvalidInput:curve"),
                  ("tank_fill_time", [0, 2, 0.5, 4, 2, 2, 0], "NoValue"),
                  ("curve_tank_fill_time", [*base, 0], "NoValue")])
    info = np.finfo(dtype)
    for function, raw, error in cases:
        args = [float(dtype(a)) for a in raw]
        encoded = [str(int(args[0])), *map(repr, args[1:])] if function != "tank_fill_time" else map(repr, args)
        tail = f"{error}\t-\t-\t-\t-\t-\t-"
        if error == "-":
            exact, mirror, x = evaluate(function, args, dtype)
            o = float(dtype(float(exact)))
            units = abs(float(mirror)-o)/(float(info.eps)*abs(o)+float(info.tiny))
            k = 2**math.ceil(math.log2(max(16, 4*units)))
            tail = f"-\t{o!r}\t{abs(o)!r}\t{k}\t{float(x)!r}\t-\t-"
        lines.append(f"{function}\t{','.join(encoded)}\t{tail}")
    return "\n".join(lines)+"\n"


def main() -> None:
    """Write both generated files with an explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dest = pathlib.Path(__file__).resolve().parents[2]/"tests"/"data"
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        (dest/f"tank_time{suffix}.tsv").write_text(generate(dtype, args.date), encoding="utf-8")


if __name__ == "__main__":
    main()
