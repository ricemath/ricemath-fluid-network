"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out PATH]
Imports the oracle of tools/oracle/formulas.py (not changed) and writes a tsv with the
columns function, output index, arguments, oracle value (17 digits), upstream value or '-'.
Inputs are drawn with a fixed seed, rounded to f32 so that both types see the same exact
arguments, and dropped when an input row of a fixture file equals them.
"""

from __future__ import annotations

import argparse
import datetime
import math
import random
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

import mpmath  # noqa: E402  (the oracle module needs it first)
import formulas as fo  # noqa: E402


def f32(v: float) -> float:
    """Round to the nearest f32, as a Python float."""
    return struct.unpack("f", struct.pack("f", v))[0]


def fixture_inputs() -> set:
    """All (function, args) pairs of the fixture files."""
    seen = set()
    for path in sorted((ROOT / "tests" / "fixtures").glob("values*.tsv")):
        for line in path.read_text().splitlines():
            if line.startswith("#") or line.startswith("function"):
                continue
            cols = line.split("\t")
            seen.add((cols[0], tuple(float(a) for a in cols[1].split(","))))
    return seen


def log_uniform(rng: random.Random, lo: float, hi: float) -> float:
    """A draw, uniform in the logarithm."""
    return math.exp(rng.uniform(math.log(lo), math.log(hi)))


def draws(rng: random.Random) -> dict:
    """Candidate inputs for each function (more than needed; the first 6 fresh ones stay)."""
    out: dict = {k: [] for k in OUTPUTS}
    for _ in range(14):
        length, d, c = log_uniform(rng, 10, 5000), log_uniform(rng, 0.05, 1.5), rng.uniform(80, 150)
        q = log_uniform(rng, 1e-4, 2.0) * rng.choice([1, -1])
        n = rng.uniform(0.008, 0.03)
        nu = log_uniform(rng, 5e-7, 5e-6)
        rough = log_uniform(rng, 1e-6, 1e-3)
        out["hazen_williams_resistance"].append((length, d, c))
        out["hazen_williams_loss"].append((q, length, d, c))
        out["manning_loss"].append((q, length, d, n))
        out["minor_loss"].append((q, d, rng.uniform(0.0, 10.0)))
        out["reynolds"].append((q, d, nu))
        out["pump_curve_one_point"].append((log_uniform(rng, 1e-3, 1.0), log_uniform(rng, 5, 80)))
        out["emitter_flow"].append((log_uniform(rng, 1e-4, 1e-2), rng.uniform(0.4, 1.6),
                                    rng.choice([-1.0, 1.0]) * log_uniform(rng, 1e-3, 80)))
        # regime changes: Re just below and above 2000 and 4000, and one main-range point
        knot = rng.choice([2000.0, 4000.0, 3000.0, 1.0e5])
        re = knot * (1 + rng.choice([-1, 1]) * rng.uniform(1e-4, 5e-2)) if knot < 5000 else knot * rng.uniform(0.5, 3)
        out["darcy_friction_factor"].append((re, rough * rng.uniform(0, 30)))
        qd = re * math.pi * d * nu / 4
        out["darcy_weisbach_loss"].append((qd * rng.choice([1, -1]), length, d, rough, nu))
    return out


def run(name: str, args: tuple) -> list:
    """The oracle values of one function."""
    r = getattr(fo, name)(*args)
    return r if isinstance(r, list) else [r]


OUTPUTS = {
    "hazen_williams_resistance": 1, "hazen_williams_loss": 2, "reynolds": 1,
    "darcy_friction_factor": 1, "darcy_weisbach_loss": 2, "manning_loss": 2,
    "minor_loss": 2, "pump_curve_one_point": 3, "emitter_flow": 2,
}


def upstream(name: str, args: tuple, src: str | None) -> str:
    """The upstream value (fluids, route X) for the functions with a direct counterpart."""
    if src is None or name != "reynolds":
        return "-"
    sys.path.insert(0, src)
    from fluids.core import Reynolds  # noqa: PLC0415

    q, d, nu = args
    return repr(Reynolds(V=abs(q) / (math.pi * d * d / 4), D=d, nu=nu))


def main() -> None:
    """Write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ns = ap.parse_args()
    rng = random.Random(20261206)
    taken = fixture_inputs()
    version = "none"
    if ns.upstream_src:
        sys.path.insert(0, ns.upstream_src)
        import fluids  # noqa: PLC0415

        version = fluids.__version__
    lines = [f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} "
             f"mpmath {mpmath.__version__} upstream {version}"]
    for name, cands in draws(rng).items():
        kept = 0
        for args in cands:
            args = tuple(f32(a) for a in args)
            if (name, args) in taken or kept == 6:
                continue
            try:
                vals = run(name, args)
            except fo.InvalidError:
                continue
            kept += 1
            up = upstream(name, args, ns.upstream_src)
            for i, v in enumerate(vals):
                cell = mpmath.nstr(v, 17, strip_zeros=False)
                lines.append("\t".join([name, str(i), ",".join(repr(a) for a in args), cell, up if i == 0 else "-"]))
    Path(ns.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
