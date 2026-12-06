"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out PATH]
Imports the oracle of tools/oracle/formulas.py (not changed) and writes a tsv with the
columns function, output index, arguments, oracle value (17 digits), upstream value or '-'.
Inputs are drawn with a fixed seed, rounded to f32 so that both types see the same exact
arguments, and dropped when an input row of a fixture file equals them.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUTS = {
    "hazen_williams_resistance": 1,
    "hazen_williams_loss": 2,
    "reynolds": 1,
    "darcy_friction_factor": 1,
    "darcy_weisbach_loss": 2,
    "manning_loss": 2,
    "minor_loss": 2,
    "pump_curve_one_point": 3,
    "emitter_flow": 2,
}


class Lcg:
    """A small seeded generator, so that the points are the same on every run."""

    def __init__(self, seed: int) -> None:
        """Keep the seed."""
        self.state = seed

    def unit(self) -> float:
        """Return the next number in [0, 1)."""
        self.state = (6364136223846793005 * self.state + 1442695040888963407) % 2**64
        return (self.state >> 11) / 2**53

    def uniform(self, lo: float, hi: float) -> float:
        """Return a number in [lo, hi)."""
        return lo + (hi - lo) * self.unit()

    def choice(self, items: list) -> float:
        """Return one of the items."""
        return items[int(self.unit() * len(items))]


def load_oracle() -> tuple:
    """Return the oracle module and mpmath, loaded from tools/oracle/."""
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    return importlib.import_module("formulas"), importlib.import_module("mpmath")


def f32(v: float) -> float:
    """Round to the nearest f32, as a Python float."""
    return struct.unpack("f", struct.pack("f", v))[0]


def fixture_inputs() -> set:
    """Return all (function, args) pairs of the fixture files."""
    seen = set()
    for path in sorted((ROOT / "tests" / "fixtures").glob("values*.tsv")):
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            cols = line.split("\t")
            seen.add((cols[0], tuple(float(a) for a in cols[1].split(","))))
    return seen


def log_uniform(rng: Lcg, lo: float, hi: float) -> float:
    """Draw uniformly in the logarithm."""
    return math.exp(rng.uniform(math.log(lo), math.log(hi)))


def draws(rng: Lcg) -> dict:
    """Return candidate inputs for each function (the first 6 fresh ones stay)."""
    out: dict = {k: [] for k in OUTPUTS}
    for _ in range(14):
        length = log_uniform(rng, 10, 5000)
        d = log_uniform(rng, 0.05, 1.5)
        c = rng.uniform(80, 150)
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
        pressure = rng.choice([-1.0, 1.0]) * log_uniform(rng, 1e-3, 80)
        out["emitter_flow"].append((log_uniform(rng, 1e-4, 1e-2), rng.uniform(0.4, 1.6), pressure))
        # Regime changes: Re just below and above 2000 and 4000, and main-range points.
        knot = rng.choice([2000.0, 4000.0, 3000.0, 1.0e5])
        if knot < 5000:
            re = knot * (1 + rng.choice([-1, 1]) * rng.uniform(1e-4, 5e-2))
        else:
            re = knot * rng.uniform(0.5, 3)
        out["darcy_friction_factor"].append((re, rough * rng.uniform(0, 30)))
        qd = re * math.pi * d * nu / 4
        out["darcy_weisbach_loss"].append((qd * rng.choice([1, -1]), length, d, rough, nu))
    return out


def upstream(name: str, args: tuple, src: str | None) -> str:
    """Return the upstream value (route X) where fluids has a direct counterpart."""
    if src is None or name != "reynolds":
        return "-"
    core = importlib.import_module("fluids.core")
    q, d, nu = args
    return repr(core.Reynolds(V=abs(q) / (math.pi * d * d / 4), D=d, nu=nu))


def main() -> None:
    """Write the tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ns = ap.parse_args()
    oracle, mpmath = load_oracle()
    rng = Lcg(20261206)
    taken = fixture_inputs()
    version = "none"
    if ns.upstream_src:
        sys.path.insert(0, ns.upstream_src)
        version = importlib.import_module("fluids").__version__
    today = dt.datetime.now(tz=dt.UTC).date()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {mpmath.__version__}"
    lines = [f"{head} upstream {version}"]
    for name, cands in draws(rng).items():
        kept = 0
        for raw in cands:
            args = tuple(f32(a) for a in raw)
            if (name, args) in taken or kept == 6:
                continue
            try:
                result = getattr(oracle, name)(*args)
            except oracle.InvalidError:
                continue
            vals = result if isinstance(result, list) else [result]
            kept += 1
            up = upstream(name, args, ns.upstream_src)
            shown = ",".join(repr(a) for a in args)
            for i, v in enumerate(vals):
                cell = mpmath.nstr(v, 17, strip_zeros=False)
                lines.append("\t".join([name, str(i), shown, cell, up if i == 0 else "-"]))
    Path(ns.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
