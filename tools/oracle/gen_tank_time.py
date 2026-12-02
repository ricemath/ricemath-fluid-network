"""Generate tank time/step data with Fraction arithmetic and independent numpy values."""

import argparse
import math
import pathlib
import platform
import sys
from collections.abc import Sequence
from decimal import Decimal, localcontext
from fractions import Fraction
from importlib.metadata import version
from itertools import chain, pairwise
from typing import TypeVar

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from formulas import area

CURVES = [((0.5, 1.3), (2.1, 6.8), (4.0, 10.2)),
          ((0.5, 0.4), (1.0, 3.7), (2.3, 7.1), (3.6, 16.2), (4.0, 23.8))]
Dtype = type[np.float32] | type[np.float64]
Scalar = TypeVar("Scalar", Fraction, np.floating)
Floating = TypeVar("Floating", bound=np.floating)


def interp(points: Sequence[tuple[Scalar, Scalar]], query: Scalar) -> Scalar:
    """Interpolate exactly in rational arithmetic, independently of numpy."""
    for (a, b), (c, d) in pairwise(points):
        if query < c:
            return b + (query-a)*((d-b)/(c-a))
    return points[-1][1]


def evaluate(function: str, args: list[float], dtype: type[Floating]) -> tuple:
    """Return rational O, prescribed typed mirror, and independent float64 X."""
    if function == "tank_fill_time":
        _, _, lo, hi, diameter, level, q = args
        gap = Fraction(hi)-Fraction(level) if q > 0 else Fraction(level)-Fraction(lo)
        with localcontext() as context:
            context.prec = 60
            pi = Fraction(+Decimal(str(area(1)*4)))
        exact = gap*pi*Fraction(diameter)**2/4/abs(Fraction(q))
        mirrored_area = dtype(math.pi)*dtype(diameter)*dtype(diameter)/dtype(4)
        mirror_gap = dtype(hi)-dtype(level) if q > 0 else dtype(level)-dtype(lo)
        mirror = mirror_gap*mirrored_area/abs(dtype(q))
        return exact, mirror, float(gap)*np.pi*diameter**2/4/abs(q)
    n = int(args[0])
    points = list(zip(args[1:2*n+1:2], args[2:2*n+1:2], strict=True))
    level, q = args[2*n+1:2*n+3]
    rational = [(Fraction(h), Fraction(v)) for h, v in points]
    volume = interp(rational, Fraction(level))
    h, v = zip(*points, strict=True)
    x_volume = np.interp(level, h, v)
    typed = [(dtype(h), dtype(v)) for h, v in points]
    mirrored = interp(typed, dtype(level))
    if function == "curve_tank_fill_time":
        gap = Fraction(v[-1])-volume if q > 0 else volume-Fraction(v[0])
        mirror = (dtype(v[-1])-mirrored if q > 0 else mirrored-dtype(v[0]))/abs(dtype(q))
        return gap/abs(Fraction(q)), mirror, (v[-1]-x_volume if q > 0 else x_volume-v[0])/abs(q)
    dt = args[-1]
    target = min(Fraction(v[-1]), max(Fraction(v[0]), volume+Fraction(q)*Fraction(dt)))
    target_m = min(dtype(v[-1]), max(dtype(v[0]), mirrored+dtype(q)*dtype(dt)))
    mirror = interp([(v, h) for h, v in typed], target_m)
    return interp([(v, h) for h, v in rational], target), mirror, np.interp(x_volume+q*dt, v, h)


def generate(dtype: Dtype, date: str) -> str:
    """Encode value rows and the six requested input errors."""
    lines = [(f"# generator: tools/oracle/gen_tank_time.py 1.0; date {date}; python "
              f"{platform.python_version()}; mpmath {version('mpmath')}; numpy {np.__version__}; "
              f"scipy {version('scipy')}; fluids {version('fluids')}"),
             f"# {dtype.__name__}; O: exact Fractions, pi 60 digits; X: numpy float64/interp",
             ("# args: tank (elevation,init,min,max,diameter),level,inflow; "
             "or n,n pairs,level,inflow[,dt]"),
             ("# bound: k (eps scale + tiny); scale=|o|; "
             "k=least 2^n >=4 mirror error units and >=16"),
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
    info = np.finfo("float32" if dtype is np.float32 else "float64")
    for function, raw, error in cases:
        args = [float(dtype(a)) for a in raw]
        encoded = list(map(repr, args))
        if function != "tank_fill_time":
            encoded[0] = str(int(args[0]))
        tail = f"{error}\t-\t-\t-\t-\t-\t-"
        if error == "-":
            exact, mirror, x = evaluate(function, args, dtype)
            o = float(dtype(float(exact)))
            units = abs(float(mirror)-o)/(float(info.eps)*abs(o)+float(info.tiny))
            k = 2**math.ceil(math.log2(max(16, 4*units)))
            tail = f"-\t{o!r}\t{abs(o)!r}\t{k}\t{float(x)!r}\t-\t-"
        lines.append(f"{function}\t{','.join(encoded)}\t{tail}")
    return "\n".join(lines)+"\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dest = pathlib.Path(__file__).resolve().parents[2]/"tests"/"data"
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        (dest/f"tank_time{suffix}.tsv").write_text(generate(dtype, args.date), encoding="utf-8")

