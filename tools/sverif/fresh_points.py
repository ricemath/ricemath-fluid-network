"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out PATH]
Imports the oracle of tools/oracle/formulas.py (not changed) and writes a tsv with the
columns function, first output index (0), arguments, comma-separated oracle values
(17 digits per output), upstream value for the first output or '-'.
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
from itertools import pairwise
from pathlib import Path
from types import ModuleType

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
    paths = sorted((ROOT / "tests" / "fixtures").glob("values*.tsv"))
    paths += sorted((ROOT / "tests" / "data").glob("*.tsv"))
    vectors = {"hazen_williams_loss", "darcy_weisbach_loss", "manning_loss", "minor_loss",
               "pump_curve_one_point", "pump_curve_three_points", "pump_gain",
               "pump_flow_at_head", "emitter_flow", "pressure_demand", "pipe_loss",
               "colebrook_friction_factor"}
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            cols = line.split("\t")
            if len(cols) < 3 or cols[1] == "-":
                continue
            args = tuple(float(a) for a in cols[1].split(","))
            if cols[0] in vectors:
                args = args[1:]
            seen.add((cols[0], args))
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


def remaining_draws(rng: Lcg) -> dict:
    """Draw six calls per remaining API, with endpoint and signed-flow cases."""
    out: dict = {}

    def add(name: str, args: tuple) -> None:
        out.setdefault(name, []).append(args)

    for i in range(6):
        re = log_uniform(rng, 4100, 2e7)
        rel = 0.0 if i == 0 else log_uniform(rng, 1e-6, 0.03)
        for name in ("colebrook", "churchill", "haaland"):
            add(name + "_friction_factor", (re, rel))
        h0 = rng.uniform(35, 75)
        q1 = rng.uniform(0.9, 1.1)
        q2 = q1 * (1.0001 if i % 2 else 1.8)
        add("pump_curve_three_points", (0, h0, q1, h0 - 10, q2,
                                       h0 - 10 * (q2 / q1) ** 2))
        c = (0.7, 1.0, 2.3)[i % 3]
        speed = rng.uniform(0.7, 1.4)
        add("pump_gain", (h0, 7.5, c, speed, 0 if i in (1, 2) else rng.uniform(0.1, 2)))
        add("pump_flow_at_head", (h0, 7.5, c, speed, h0 * speed**2 * (0.0, 0.6, 0.97)[i % 3]))
        add("pressure_demand", (rng.uniform(0.01, 0.2), 2, 23, (-1, 2, 9, 23, 30, 15)[i], 0.6))
        diameter = rng.uniform(2, 6)
        tank = (rng.uniform(0, 10), 3, 1, 8, diameter)
        level = (1, 8, 3, 5, 2, 6)[i]
        inflow = rng.uniform(0.1, 1) * (-1 if i % 2 else 1)
        add("tank_area", tank)
        add("tank_volume", (*tank, level))
        add("tank_step", (*tank, level, inflow, (10000, 10000, 3, 5, 1, 10)[i]))
        add("tank_fill_time", (*tank, level, inflow))
        add("pattern_factor", (3, rng.uniform(0.1, 2), 0.8, 1.7, 0.3,
                               (0, 0.3, 0.6, 1.2, 1e6, 7.1)[i]))
        curve = (3, 1, 0.5, 4, rng.uniform(10, 15), 8, rng.uniform(30, 40))
        query = (1, 8, 4, 2, 5, 6)[i]
        add("curve_tank_volume", (*curve, query))
        add("curve_tank_level", (*curve, (0.5, curve[-1], curve[4], 5, 20, 25)[i]))
        add("curve_tank_fill_time", (*curve, query, inflow))
        add("curve_tank_step", (*curve, query, inflow, (1e4, 1e4, 3, 5, 1, 10)[i]))
        law = i % 3
        rough = (rng.uniform(90, 140), 0.00013, 0.013)[law]
        add("pipe_loss", (law, 1.3e-6, rng.uniform(0.01, 0.08) * (-1 if i % 2 else 1),
                          rng.uniform(100, 500), 0.3, rough, rng.uniform(0.1, 4)))
        # Two demand nodes, a reservoir, and a loop: all heads and flows are replayed.
        junctions = (0, rng.uniform(0.01, 0.025), 0, rng.uniform(0.01, 0.025))
        pipes = (2, 0, rng.uniform(100, 200), 0.2, 117, 1.3, 1,
                 0, 1, rng.uniform(80, 130), 0.15, 123, 0.7, 1,
                 2, 1, rng.uniform(150, 250), 0.18, 131, 0.4, 1)
        add("gga_solve", (0, 0, 2, 1, 3, *junctions, 40, *pipes))
        # A reservoir and tank feed a junction; changing demands and tank head affect all steps.
        eps_pipes = (1, 0, 170, 0.15, 119, 0.3, 1,
                     2, 0, 110, 0.15, 127, 0.5, 1)
        add("eps_run", (0, 0, 1, 1, 1, 2, 3, 20, 20, 3,
                        0, rng.uniform(0.01, 0.02), 20, 15, 3, 1, 6, diameter,
                        *eps_pipes, 0.8, 1.4, 0.6))
        # Store fresh text as ASCII bytes, so no generated input file is hand-maintained.
        text = (f"[TITLE]\nfresh {i}\n[JUNCTIONS]\nJ{i} {rng.uniform(1, 9):.9f} 0.017\n"
                f"[RESERVOIRS]\nR{i} 41.23\n[TANKS]\nT{i} 2 3 1 8 {diameter:.9f}\n"
                f"[PIPES]\nP{i} T{i} J{i} 123.45 0.23 117 0.7 "
                f"{'CLOSED' if i % 2 else 'OPEN'}\n"
                f"[OPTIONS]\nUNITS {('LPS', 'GPM', 'CMD')[i % 3]}\n"
                f"HEADLOSS {('H-W', 'D-W', 'C-M')[i % 3]}\n[END]\n")
        for name in ("inp_counts", "inp_read"):
            add(name, tuple(text.encode("ascii")))
        # Strictly diagonally dominant SPD matrices; solve every component independently.
        a, b, d = rng.uniform(3, 8), rng.uniform(-0.5, 0.5), rng.uniform(3, 8)
        add("ldlt_solve", (2, a, b, b, d, rng.uniform(-3, 3), rng.uniform(-3, 3)))
    out["flow_unit_factor"] = [(i,) for i in range(10)]
    out["work_len"] = [(i, i + 3) for i in range(6)]
    return out


def interpolate(pairs: list, query: object) -> object:
    """Evaluate a piecewise linear curve at high precision."""
    for (x, y), (xx, yy) in pairwise(pairs):
        if query <= xx:
            return y + (query - x) * (yy - y) / (xx - x)
    return pairs[-1][1]


def fresh_oracle(name: str, args: tuple, oracle: ModuleType, mp: ModuleType) -> object:
    """Evaluate independent mathematics or reuse the existing high precision oracle."""
    a = [mp.mpf(v) for v in args]
    if name == "colebrook_friction_factor":
        re, rel = a
        def factor(r: object) -> object:
            y = mp.findroot(lambda y: y + 2 * mp.log10(rel / mp.mpf("3.7") +
                                                     mp.mpf("2.51") * y / r), 7)
            return 1 / y**2
        return [factor(re), mp.diff(factor, re)]
    if name == "churchill_friction_factor":
        re, rel = a
        aa = (mp.mpf("2.457") * mp.log(1 / ((7 / re) ** mp.mpf("0.9") +
                                          mp.mpf("0.27") * rel))) ** 16
        bb = (37530 / re) ** 16
        return 8 * ((8 / re) ** 12 + (aa + bb) ** -mp.mpf("1.5")) ** (mp.mpf(1) / 12)
    if name == "haaland_friction_factor":
        re, rel = a
        return 1 / (-mp.mpf("1.8") * mp.log10((rel / mp.mpf("3.7")) **
                                               mp.mpf("1.11") + mp.mpf("6.9") / re)) ** 2
    if name == "pump_flow_at_head":
        h0, r, c, speed, head = a
        gap = speed**2 * h0 - head
        q = (gap / (r * speed ** (2 - c))) ** (1 / c)
        return [q, -q / (c * gap)]
    if name.startswith("curve_tank_") or name == "tank_fill_time":
        return tank_oracle(name, a, mp)
    if name == "pump_curve_three_points":
        result = oracle.pump_curve_three_points(*args)
        independent = oracle.pump_curve_three_points_s(*args)
        if any(abs(x - y) > mp.mpf("1e-40") * max(1, abs(x))
               for x, y in zip(result, independent, strict=True)):
            msg = "fresh pump fit O/S disagreement"
            raise ValueError(msg)
    else:
        result = model_oracle(name, args, oracle, mp)
    return result


def tank_oracle(name: str, a: list, mp: ModuleType) -> object:
    """Evaluate interpolation and directional volume gaps at high precision."""
    if name.startswith("curve_tank_"):
        pairs = list(zip(a[1:7:2], a[2:7:2], strict=True))
        if name == "curve_tank_level":
            return interpolate([(v, h) for h, v in pairs], a[7])
        volume = interpolate(pairs, a[7])
        if name == "curve_tank_volume":
            return volume
        inflow = a[8]
        if name == "curve_tank_fill_time":
            return abs((pairs[-1][1] if inflow > 0 else pairs[0][1]) - volume) / abs(inflow)
        volume = min(pairs[-1][1], max(pairs[0][1], volume + inflow * a[9]))
        return interpolate([(v, h) for h, v in pairs], volume)
    gap = (a[3] - a[5]) if a[6] > 0 else (a[5] - a[2])
    return mp.pi * a[4]**2 / 4 * gap / abs(a[6])


def model_oracle(name: str, args: tuple, oracle: ModuleType, mp: ModuleType) -> object:
    """Dispatch composite models and caller workspace calculations."""
    a = [mp.mpf(v) for v in args]
    if name == "pipe_loss":
        law, nu, q, length, diameter, rough, k = args
        major = (oracle.hazen_williams_loss(q, length, diameter, rough) if law == 0 else
                 oracle.darcy_weisbach_loss(q, length, diameter, rough, nu) if law == 1 else
                 oracle.manning_loss(q, length, diameter, rough))
        minor = oracle.minor_loss(q, diameter, k)
        return [x + y for x, y in zip(major, minor, strict=True)]
    if name in {"gga_solve", "eps_run"}:
        return network_oracle(name, args, oracle)
    if name == "pattern_factor":
        return oracle.pattern_factor(args[1:4], args[4], args[5])
    if name.startswith("inp_"):
        return input_oracle(name, args, oracle)
    if name == "ldlt_solve":
        return list(mp.lu_solve(mp.matrix([a[1:3], a[3:5]]), mp.matrix(a[5:7])))
    if name == "work_len":
        nj, np = args
        result = nj * (nj + 1) + 2 * np
    else:
        result = (oracle.flow_unit_factor(int(args[0])) if name == "flow_unit_factor"
                  else getattr(oracle, name)(*args))
    return result


def input_oracle(name: str, args: tuple, oracle: ModuleType) -> list:
    """Parse fresh ASCII inputs with the independent Python parser."""
    text = bytes(int(v) for v in args).decode("ascii")
    if name == "inp_counts":
        return oracle.inp_counts(text)
    model = oracle.parse_inp(text)
    return [*model["junctions"][0][1:], *model["reservoirs"][0][1:],
            *model["tanks"][0][1:], *model["pipes"][0][1:], model["units"], model["headloss"]]


def network_oracle(name: str, args: tuple, oracle: ModuleType) -> list:
    """Decode fresh networks without calling the crate under test."""
    if name == "gga_solve":
        junctions = list(zip(args[5:9:2], args[6:9:2], strict=True))
        offset = 10
    else:
        junctions = [args[10:12]]
        offset = 18
    pipes = [dict(zip(("s", "e", "l", "d", "c", "k", "open"), args[j:j+7], strict=True))
             for j in range(offset, len(args) - (3 if name == "eps_run" else 0), 7)]
    for p in pipes:
        p["s"], p["e"] = int(p["s"]), int(p["e"])
    if name == "gga_solve":
        heads, flows = oracle.gga_solve(
            {"junctions": junctions, "fixed": [args[9]], "pipes": pipes})
        independent = oracle.gga_solve_s(
            {"junctions": junctions, "fixed": [args[9]], "pipes": pipes}, (heads, flows))
        for x, y in zip([*heads, *flows], [*independent[0], *independent[1]], strict=True):
            if abs(x - y) > oracle.mpf("1e-40"):
                msg = "fresh network O/S disagreement"
                raise ValueError(msg)
        return [*heads, *flows]
    result = oracle.eps_run({"junctions": junctions, "reservoirs": [args[12]],
                             "tanks": [args[13:18]], "pipes": pipes, "steps": int(args[6]),
                             "dt": args[7], "pattern_step": args[8], "pattern": args[-3:]})
    return [v for group in result for step in group for v in step]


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
    lines = [f"{head} upstream {version}",
             ("# scalar bound: 256*(eps*abs(o)+tiny); network bound: "
             "16384*(eps*max(abs(output class))+tiny), following PLAN.md"),
             "# flow_unit_factor enumerates all ten codes; codes are not fresh numerical inputs"]
    for name, cands in (draws(rng) | remaining_draws(rng)).items():
        kept = 0
        for raw in cands:
            args = tuple(f32(a) for a in raw)
            if ((name, args) in taken and name != "flow_unit_factor") or kept == (
                10 if name == "flow_unit_factor" else 6
            ):
                continue
            try:
                with mpmath.workdps(60):
                    result = fresh_oracle(name, args, oracle, mpmath)
            except oracle.InvalidError:
                continue
            vals = result if isinstance(result, list) else [result]
            taken.add((name, args))
            kept += 1
            up = upstream(name, args, ns.upstream_src)
            shown = ",".join(repr(a) for a in args)
            cells = [mpmath.nstr(mpmath.mpf(int(v) if isinstance(v, bool) else v),
                                 17, strip_zeros=False) for v in vals]
            lines.append("\t".join([name, "0", shown, ",".join(cells), up]))
        required = 10 if name == "flow_unit_factor" else 6
        if kept != required:
            msg = f"{name}: expected {required} fresh calls, got {kept}"
            raise ValueError(msg)
    Path(ns.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
