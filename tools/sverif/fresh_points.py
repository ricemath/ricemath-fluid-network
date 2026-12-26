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
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
NEW_OUTPUTS = (
    "bulk_decay",
    "wall_rate_first_order",
    "pipe_travel_time",
    "pipe_step_outlet_lag",
    "tank_cmix_step",
    "tank_event_time_lin",
    "hazen_williams_loss_rhw",
    "darcy_weisbach_loss_cw",
)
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
    # tests/uncertain.rs replays tests/data/uncertain_reference.tsv: it holds no plain results.
    paths += sorted(
        p
        for p in (ROOT / "tests" / "data").glob("*.tsv")
        if p.name != "uncertain_reference.tsv"
    )
    vectors = {
        "hazen_williams_loss",
        "darcy_weisbach_loss",
        "manning_loss",
        "minor_loss",
        "pump_curve_one_point",
        "pump_curve_three_points",
        "pump_gain",
        "pump_flow_at_head",
        "emitter_flow",
        "pressure_demand",
        "pipe_loss",
        "colebrook_friction_factor",
    }
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            cols = line.split("\t")
            if len(cols) < 3 or cols[1] == "-":
                continue
            try:
                args = tuple(float(a) for a in cols[1].split(","))
            except ValueError:
                continue  # a header or a text row of a data file added later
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
        out["pump_curve_one_point"].append(
            (log_uniform(rng, 1e-3, 1.0), log_uniform(rng, 5, 80))
        )
        pressure = rng.choice([-1.0, 1.0]) * log_uniform(rng, 1e-3, 80)
        out["emitter_flow"].append(
            (log_uniform(rng, 1e-4, 1e-2), rng.uniform(0.4, 1.6), pressure)
        )
        # Regime changes: Re just below and above 2000 and 4000, and main-range points.
        knot = rng.choice([2000.0, 4000.0, 3000.0, 1.0e5])
        if knot < 5000:
            re = knot * (1 + rng.choice([-1, 1]) * rng.uniform(1e-4, 5e-2))
        else:
            re = knot * rng.uniform(0.5, 3)
        out["darcy_friction_factor"].append((re, rough * rng.uniform(0, 30)))
        qd = re * math.pi * d * nu / 4
        out["darcy_weisbach_loss"].append(
            (qd * rng.choice([1, -1]), length, d, rough, nu)
        )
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
        add(
            "pump_curve_three_points",
            (0, h0, q1, h0 - 10, q2, h0 - 10 * (q2 / q1) ** 2),
        )
        c = (0.7, 1.0, 2.3)[i % 3]
        speed = rng.uniform(0.7, 1.4)
        add("pump_gain", (h0, 7.5, c, speed, 0 if i in (1, 2) else rng.uniform(0.1, 2)))
        add(
            "pump_flow_at_head",
            (h0, 7.5, c, speed, h0 * speed**2 * (0.0, 0.6, 0.97)[i % 3]),
        )
        add(
            "pressure_demand",
            (rng.uniform(0.01, 0.2), 2, 23, (-1, 2, 9, 23, 30, 15)[i], 0.6),
        )
        diameter = rng.uniform(2, 6)
        tank = (rng.uniform(0, 10), 3, 1, 8, diameter)
        level = (1, 8, 3, 5, 2, 6)[i]
        inflow = rng.uniform(0.1, 1) * (-1 if i % 2 else 1)
        add("tank_area", tank)
        add("tank_volume", (*tank, level))
        add("tank_step", (*tank, level, inflow, (10000, 10000, 3, 5, 1, 10)[i]))
        add("tank_fill_time", (*tank, level, inflow))
        add(
            "pattern_factor",
            (3, rng.uniform(0.1, 2), 0.8, 1.7, 0.3, (0, 0.3, 0.6, 1.2, 1e6, 7.1)[i]),
        )
        curve = (3, 1, 0.5, 4, rng.uniform(10, 15), 8, rng.uniform(30, 40))
        query = (1, 8, 4, 2, 5, 6)[i]
        add("curve_tank_volume", (*curve, query))
        add("curve_tank_level", (*curve, (0.5, curve[-1], curve[4], 5, 20, 25)[i]))
        add("curve_tank_fill_time", (*curve, query, inflow))
        add("curve_tank_step", (*curve, query, inflow, (1e4, 1e4, 3, 5, 1, 10)[i]))
        law = i % 3
        rough = (rng.uniform(90, 140), 0.00013, 0.013)[law]
        add(
            "pipe_loss",
            (
                law,
                1.3e-6,
                rng.uniform(0.01, 0.08) * (-1 if i % 2 else 1),
                rng.uniform(100, 500),
                0.3,
                rough,
                rng.uniform(0.1, 4),
            ),
        )
        # Two demand nodes, a reservoir, and a loop: all heads and flows are replayed.
        junctions = (0, rng.uniform(0.01, 0.025), 0, rng.uniform(0.01, 0.025))
        pipes = (
            2,
            0,
            rng.uniform(100, 200),
            0.2,
            117,
            1.3,
            1,
            0,
            1,
            rng.uniform(80, 130),
            0.15,
            123,
            0.7,
            1,
            2,
            1,
            rng.uniform(150, 250),
            0.18,
            131,
            0.4,
            1,
        )
        add("gga_solve", (0, 0, 2, 1, 3, *junctions, 40, *pipes))
        # A reservoir and tank feed a junction; changing demands and tank head affect all steps.
        eps_pipes = (1, 0, 170, 0.15, 119, 0.3, 1, 2, 0, 110, 0.15, 127, 0.5, 1)
        add(
            "eps_run",
            (
                0,
                0,
                1,
                1,
                1,
                2,
                3,
                20,
                20,
                3,
                0,
                rng.uniform(0.01, 0.02),
                20,
                15,
                3,
                1,
                6,
                diameter,
                *eps_pipes,
                0.8,
                1.4,
                0.6,
            ),
        )
        # Store fresh text as ASCII bytes, so no generated input file is hand-maintained.
        text = (
            f"[TITLE]\nfresh {i}\n[JUNCTIONS]\nJ{i} {rng.uniform(1, 9):.9f} 0.017\n"
            f"[RESERVOIRS]\nR{i} 41.23\n[TANKS]\nT{i} 2 3 1 8 {diameter:.9f}\n"
            f"[PIPES]\nP{i} T{i} J{i} 123.45 0.23 117 0.7 "
            f"{'CLOSED' if i % 2 else 'OPEN'}\n"
            f"[OPTIONS]\nUNITS {('LPS', 'GPM', 'CMD')[i % 3]}\n"
            f"HEADLOSS {('H-W', 'D-W', 'C-M')[i % 3]}\n[END]\n"
        )
        for name in ("inp_counts", "inp_read"):
            add(name, tuple(text.encode("ascii")))
        # Strictly diagonally dominant SPD matrices; solve every component independently.
        a, b, d = rng.uniform(3, 8), rng.uniform(-0.5, 0.5), rng.uniform(3, 8)
        add("ldlt_solve", (2, a, b, b, d, rng.uniform(-3, 3), rng.uniform(-3, 3)))
    return out


def fresh_oracle(name: str, args: tuple, oracle: ModuleType, mp: ModuleType) -> object:
    """Evaluate independent mathematics or reuse the existing high precision oracle."""
    a = [mp.mpf(v) for v in args]
    if name == "colebrook_friction_factor":
        re, rel = a

        def factor(r: object) -> object:
            y = mp.findroot(
                lambda y: (
                    y + 2 * mp.log10(rel / mp.mpf("3.7") + mp.mpf("2.51") * y / r)
                ),
                7,
            )
            return 1 / y**2

        return [factor(re), mp.diff(factor, re)]
    if name == "churchill_friction_factor":
        re, rel = a
        aa = (
            mp.mpf("2.457")
            * mp.log(1 / ((7 / re) ** mp.mpf("0.9") + mp.mpf("0.27") * rel))
        ) ** 16
        bb = (37530 / re) ** 16
        return 8 * ((8 / re) ** 12 + (aa + bb) ** -mp.mpf("1.5")) ** (mp.mpf(1) / 12)
    if name == "haaland_friction_factor":
        re, rel = a
        return (
            1
            / (
                -mp.mpf("1.8")
                * mp.log10((rel / mp.mpf("3.7")) ** mp.mpf("1.11") + mp.mpf("6.9") / re)
            )
            ** 2
        )
    if name == "pump_flow_at_head":
        h0, r, c, speed, head = a
        gap = speed**2 * h0 - head
        q = (gap / (r * speed ** (2 - c))) ** (1 / c)
        return [q, -q / (c * gap)]
    if name.startswith("curve_tank_") or name == "tank_fill_time":
        return tank_oracle(name, a, mp)
    return model_oracle(name, args, oracle, mp)


def tank_oracle(name: str, a: list, mp: ModuleType) -> object:
    """Reuse the independent exact-rational tank oracle and its interpolation."""
    tank = importlib.import_module("gen_tank_time")
    if name in {"curve_tank_volume", "curve_tank_level"}:
        pairs = list(zip(a[1:7:2], a[2:7:2], strict=True))
        return tank.interp(
            [(v, h) for h, v in pairs] if name.endswith("level") else pairs, a[7]
        )
    dtype = importlib.import_module("numpy").float64
    exact, _, _ = tank.evaluate(name, [float(v) for v in a], dtype)
    return mp.mpf(exact.numerator) / mp.mpf(exact.denominator)


def model_oracle(name: str, args: tuple, oracle: ModuleType, mp: ModuleType) -> object:
    """Dispatch composite models and caller workspace calculations."""
    a = [mp.mpf(v) for v in args]
    if name == "pipe_loss":
        law, nu, q, length, diameter, rough, k = args
        major = (
            oracle.hazen_williams_loss(q, length, diameter, rough)
            if law == 0
            else oracle.darcy_weisbach_loss(q, length, diameter, rough, nu)
            if law == 1
            else oracle.manning_loss(q, length, diameter, rough)
        )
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
    return getattr(oracle, name)(*args)


def input_oracle(name: str, args: tuple, oracle: ModuleType) -> list:
    """Parse fresh ASCII inputs with the independent Python parser."""
    text = bytes(int(v) for v in args).decode("ascii")
    if name == "inp_counts":
        return oracle.inp_counts(text)
    model = oracle.parse_inp(text)
    return [
        *model["junctions"][0][1:],
        *model["reservoirs"][0][1:],
        *model["tanks"][0][1:],
        *model["pipes"][0][1:],
        model["units"],
        model["headloss"],
    ]


def network_oracle(name: str, args: tuple, oracle: ModuleType) -> list:
    """Decode fresh networks without calling the crate under test."""
    if name == "gga_solve":
        junctions = list(zip(args[5:9:2], args[6:9:2], strict=True))
        offset = 10
    else:
        junctions = [args[10:12]]
        offset = 18
    pipes = [
        dict(zip(("s", "e", "l", "d", "c", "k", "open"), args[j : j + 7], strict=True))
        for j in range(offset, len(args) - (3 if name == "eps_run" else 0), 7)
    ]
    for p in pipes:
        p["s"], p["e"] = int(p["s"]), int(p["e"])
    if name == "gga_solve":
        heads, flows = oracle.gga_solve(
            {"junctions": junctions, "fixed": [args[9]], "pipes": pipes}
        )
        return [*heads, *flows]
    result = oracle.eps_run(
        {
            "junctions": junctions,
            "reservoirs": [args[12]],
            "tanks": [args[13:18]],
            "pipes": pipes,
            "steps": int(args[6]),
            "dt": args[7],
            "pattern_step": args[8],
            "pattern": args[-3:],
        }
    )
    return [v for group in result for step in group for v in step]


HW_K, HW_R, HW_N, GRAV = 0.849, 0.63, 1 / 0.54, 9.80665


def np_pipe_loss(q: float, pipe: dict) -> float:
    """Hazen-Williams plus minor loss of one pipe in float64, written fresh for route X."""
    np = importlib.import_module("numpy")
    area = math.pi * pipe["d"] ** 2 / 4
    b = HW_K * pipe["c"] * area * (pipe["d"] / 4) ** HW_R
    h = np.sign(q) * pipe["l"] * (abs(q) / b) ** HW_N
    v = q / area
    return float(h + pipe["k"] * v * abs(v) / (2 * GRAV))


def scipy_heads(junctions: list, fixed: list, pipes: list) -> tuple:
    """Solve node-head continuity with scipy.optimize.root; return (heads, flows)."""
    opt = importlib.import_module("scipy.optimize")
    nj = len(junctions)

    def flow(p: dict, node: list) -> float:
        dh = node[p["s"]] - node[p["e"]]
        if not p["open"] or dh == 0:
            return 0.0
        area = math.pi * p["d"] ** 2 / 4
        hi = max(1.0, 10 * abs(dh) ** 0.54 * area) * 100
        return opt.brentq(
            lambda q: np_pipe_loss(q, p) - dh, -hi, hi, xtol=1e-15, rtol=1e-15
        )

    def resid(h: list) -> list:
        node = [*h, *fixed]
        res = [-d for _, d in junctions]
        for p in pipes:
            q = flow(p, node)
            if p["s"] < nj:
                res[p["s"]] -= q
            if p["e"] < nj:
                res[p["e"]] += q
        return res

    start = [fixed[0]] * nj
    sol = opt.root(resid, start, method="hybr", tol=1e-13).x.tolist()
    return sol, [flow(p, [*sol, *fixed]) for p in pipes]


def scipy_eps(model: dict) -> list:
    """Route S for EPS: node-head roots per step by scipy, then explicit Euler of the tank."""
    nj, nr = len(model["junctions"]), len(model["reservoirs"])
    levels = [t[1] for t in model["tanks"]]
    hs, qs, ls = [], [], [list(levels)]
    for s in range(model["steps"]):
        idx = math.floor(model["dt"] * s / model["pattern_step"]) % len(
            model["pattern"]
        )
        junctions = [(e, d * model["pattern"][idx]) for e, d in model["junctions"]]
        heads = zip(model["tanks"], levels, strict=True)
        fixed = [*model["reservoirs"], *(t[0] + lv for t, lv in heads)]
        h, q = scipy_heads(junctions, fixed, model["pipes"])
        hs.append(h)
        qs.append(q)
        new = []
        for i, t in enumerate(model["tanks"]):
            node = nj + nr + i
            inflow = sum(q[k] for k, p in enumerate(model["pipes"]) if p["e"] == node)
            inflow -= sum(q[k] for k, p in enumerate(model["pipes"]) if p["s"] == node)
            lv = levels[i] + inflow * model["dt"] / (math.pi * t[4] ** 2 / 4)
            new.append(min(max(lv, t[2]), t[3]))
        levels = new
        ls.append(list(levels))
    return [v for group in (hs, qs, ls) for step in group for v in step]


def scipy_pump_flow(h0: float, r: float, c: float, speed: float, head: float) -> float:
    """Route X: solve the inverse pump curve for the flow with scipy brentq."""
    opt = importlib.import_module("scipy.optimize")
    gap = speed**2 * h0 - head

    def curve(q: float) -> float:
        return speed**2 * h0 - r * speed ** (2 - c) * q**c - head

    return opt.brentq(
        curve,
        0,
        (gap / (r * speed ** (2 - c))) ** (1 / c) * 4 + 1,
        xtol=1e-15,
        rtol=1e-15,
    )


def route_rows(kept: dict) -> list:
    """Return comment rows for the independent numpy/scipy routes (X and S) and the sizes."""
    rows = []
    try:
        importlib.import_module("fluids")
        rows.append(
            "#ROUTE\tfluids\tAVAILABLE\tno fluids counterpart of these functions is called"
        )
    except ImportError as err:
        rows.append(f"#ROUTE\tfluids\tUNAVAILABLE\t{type(err).__name__}: {err}")
    for a in kept["pump_flow_at_head"]:
        q = scipy_pump_flow(*a)
        rows.append(
            f"#ROUTE\tX_numpy_scipy\tpump_flow_at_head\t{','.join(map(repr, a))}\t{q!r}"
        )
    for fn in ("gga_solve", "eps_run"):
        for a in kept[fn]:
            if fn == "gga_solve":
                junctions = list(zip(a[5:9:2], a[6:9:2], strict=True))
                offset, tail = 10, 0
            else:
                junctions, offset, tail = [a[10:12]], 18, 3
            pipes = [
                dict(
                    zip(
                        ("s", "e", "l", "d", "c", "k", "open"),
                        a[j : j + 7],
                        strict=True,
                    )
                )
                for j in range(offset, len(a) - tail, 7)
            ]
            for p in pipes:
                p["s"], p["e"] = int(p["s"]), int(p["e"])
            if fn == "gga_solve":
                h, q = scipy_heads(junctions, [a[9]], pipes)
                vals = [*h, *q]
            else:
                vals = scipy_eps(
                    {
                        "junctions": junctions,
                        "reservoirs": [a[12]],
                        "tanks": [a[13:18]],
                        "pipes": pipes,
                        "steps": int(a[6]),
                        "dt": a[7],
                        "pattern_step": a[8],
                        "pattern": a[-3:],
                    }
                )
            rows.append(
                f"#ROUTE\tS_scipy_roots\t{fn}\t{','.join(map(repr, a))}\t"
                f"{','.join(repr(v) for v in vals)}"
            )
    rng = Lcg(77)
    sizes = [(0, 0), (1, 1), (2, 3), (4096, 10000), (2**31 - 1, 5)]
    sizes += [(int(rng.uniform(0, 5000)), int(rng.uniform(0, 20000))) for _ in range(6)]
    top = 2**64 - 1
    edge = math.isqrt(top)
    sizes += [
        (edge - 1, 0),
        (edge, 0),
        (edge, 1),
        (edge + 1, 0),
        (2**32, 0),
        (0, 2**63),
    ]
    for j, n in sizes:
        rows.append(f"#SIZE\t{j}\t{n}\t{j * (j + 1) + 2 * n}")
    return rows


SCALAR_S = (
    "hazen_williams_resistance",
    "hazen_williams_loss",
    "reynolds",
    "darcy_friction_factor",
    "darcy_weisbach_loss",
    "manning_loss",
    "minor_loss",
    "pump_curve_one_point",
    "pump_curve_three_points",
    "pump_gain",
    "emitter_flow",
    "pressure_demand",
    "tank_area",
    "tank_volume",
    "tank_step",
    "pattern_factor",
)


def s_rows(kept: dict, oracle: ModuleType, mp: ModuleType) -> list:
    """Return '#S' rows: fresh O and route S of the scalar functions, 50 digits each.

    Route S is the '<name>_s' function of tools/oracle/formulas.py (an independent formula,
    quadrature, mpmath.diff or exact rationals at 100 digits); it calls neither the crate nor
    route O.
    """
    rows = []
    for name in SCALAR_S:
        route = getattr(oracle, name + "_s")
        for a in kept[name]:
            with mp.workdps(100):
                o = fresh_oracle(name, a, oracle, mp)
                s = (
                    route(list(a[1 : int(a[0]) + 1]), a[-2], a[-1])
                    if name == "pattern_factor"
                    else route(*a)
                )
                oo, ss = [v if isinstance(v, list) else [v] for v in (o, s)]
                if len(oo) != len(ss):
                    msg = f"{name}: route O has {len(oo)} outputs, route S {len(ss)}"
                    raise ValueError(msg)
                cells = [
                    ",".join(mp.nstr(mp.mpf(v), 50, strip_zeros=False) for v in vals)
                    for vals in (oo, ss)
                ]
            rows.append("\t".join(["#S", name, ",".join(map(repr, a)), *cells]))
    return rows


def new_family_draws(rng: Lcg) -> dict:
    """Return candidate inputs for the families added since 2026-12-07 (SVERIF recheck 5)."""
    out: dict = {k: [] for k in NEW_OUTPUTS}
    for i in range(10):
        edge = i >= 7
        c0 = rng.uniform(0.05, 6.0)
        k = log_uniform(rng, 1e-7, 1e-3) * rng.choice([1, 1, 1, -1])
        t = log_uniform(rng, 1.0, 1e5)
        if edge:
            k, t = log_uniform(rng, 1e-13, 1e-11), log_uniform(rng, 1e5, 1e6)
        out["bulk_decay"].append((c0, k, t))
        kw = log_uniform(rng, 1e-8, 1e-3)
        kf = (
            log_uniform(rng, 1e-7, 1e-3)
            if not edge
            else kw * rng.uniform(0.9999, 1.0001)
        )
        out["wall_rate_first_order"].append((kw, kf, log_uniform(rng, 0.01, 1.0)))
        out["pipe_travel_time"].append(
            (
                log_uniform(rng, 5, 8000),
                log_uniform(rng, 0.03, 2.0),
                log_uniform(rng, 1e-5, 3.0),
            )
        )
        big = log_uniform(rng, 10, 5000)
        side = (
            rng.choice([-1, 1]) * rng.uniform(1e-6, 1e-2)
            if edge
            else rng.uniform(0.1, 3.0) - 1
        )
        out["pipe_step_outlet_lag"].append(
            (
                rng.uniform(0.0, 4.0),
                rng.uniform(0.0, 4.0),
                log_uniform(rng, 1e-6, 1e-3),
                big,
                big * (1 + side),
            )
        )
        vol = log_uniform(rng, 10, 5000)
        inflow = log_uniform(rng, 1e-3, 5.0)
        net = rng.uniform(-0.4, 0.4) * inflow
        if edge:
            net = rng.choice([-1, 1]) * inflow * rng.uniform(1e-7, 1e-5)
        outflow = inflow - net
        dt = min(log_uniform(rng, 10, 3600), 0.5 * vol / max(abs(net), 1e-9))
        out["tank_cmix_step"].append(
            (vol, rng.uniform(0.0, 3.0), rng.uniform(0.0, 3.0), inflow, outflow, dt)
        )
        lo, hi = rng.uniform(0.0, 1.0), rng.uniform(2.0, 20.0)
        a, b = sorted((rng.uniform(lo, hi), rng.uniform(lo, hi)))
        if edge:
            a, b = lo * 1.000001 + 1e-6, hi * 0.999999
        up = rng.choice([True, False])
        lvl, tgt = (a, b) if up else (b, a)
        out["tank_event_time_lin"].append(
            (
                lo,
                hi,
                log_uniform(rng, 0.5, 30.0),
                lvl,
                tgt,
                log_uniform(rng, 1e-3, 2.0) * (1 if up else -1),
            )
        )
        length, d = log_uniform(rng, 10, 5000), log_uniform(rng, 0.05, 1.5)
        cc = rng.uniform(70, 150)
        q = log_uniform(rng, 1e-4, 2.0) * rng.choice([1, -1])
        out["hazen_williams_loss_rhw"].append((q, length, d, cc))
        knot = rng.choice([2000.0, 4000.0, 1500.0, 3000.0, 1.0e5, 1.0e6])
        re = (
            knot * (1 + rng.choice([-1, 1]) * rng.uniform(1e-4, 5e-2))
            if knot < 5000
            else knot
        )
        nu = log_uniform(rng, 5e-7, 5e-6)
        qd = re * math.pi * d * nu / 4
        out["darcy_weisbach_loss_cw"].append(
            (qd * rng.choice([1, -1]), length, d, log_uniform(rng, 1e-6, 1e-3), nu)
        )
    return out


def _cw_loss(mp: ModuleType, a: tuple) -> list:
    """Darcy-Weisbach loss with the Colebrook-White factor: laminar, blend, turbulent."""
    m = mp.mpf
    q, length, d, rough, nu = map(m, a)
    v = q / (mp.pi * d * d / 4)
    re = abs(v) * d / nu

    def turbulent(r: object) -> object:
        rel = rough / (3.7 * d)
        root = mp.findroot(
            lambda x: x + 2 * mp.log10(rel + m("2.51") / r * x), 1 / mp.sqrt(m("0.02"))
        )
        return 1 / root**2

    f_lam = m(64) / 2000
    if re <= 2000:
        f = 64 / re
    elif re >= 4000:
        f = turbulent(re)
    else:
        f = f_lam + (turbulent(m(4000)) - f_lam) * (re - 2000) / 2000
    return [f * length / d * v * abs(v) / (2 * m("9.80665"))]


def _rhw_loss(mp: ModuleType, a: tuple) -> list:
    """Hazen-Williams loss in the rounded form, with its slope."""
    m = mp.mpf
    q, length, d, c = map(m, a)
    h = mp.sign(q) * m("10.67") * length * abs(q) ** m("1.852")
    h /= c ** m("1.852") * d ** m("4.87")
    return [h, m("1.852") * abs(h) / abs(q)]


def _cmix(mp: ModuleType, a: tuple) -> list:
    """Complete-mix tank concentration at constant flows."""
    v, c, cin, qin, qout, dt = map(mp.mpf, a)
    net = qin - qout
    ratio = mp.exp(-qin * dt / v) if net == 0 else (v / (v + net * dt)) ** (qin / net)
    return [cin + (c - cin) * ratio]


def _lag(mp: ModuleType, a: tuple) -> list:
    """Outlet concentration of a pipe after a step at the inlet."""
    c_old, c_new, k, big, t = map(mp.mpf, a)
    return [c_old * mp.exp(-k * t) if t < big else c_new * mp.exp(-k * big)]


def new_oracle(name: str, a: tuple, mp: ModuleType) -> list:
    """Return the expected values of a new family from mpmath (50 digits), not from the crate."""
    x = [mp.mpf(v) for v in a]
    simple = {
        "bulk_decay": lambda: [x[0] * mp.exp(-x[1] * x[2])],
        "wall_rate_first_order": lambda: [2 * x[0] * x[1] / (x[2] * (x[0] + x[1]))],
        "pipe_travel_time": lambda: [mp.pi * x[1] * x[1] * x[0] / (4 * x[2])],
        "tank_event_time_lin": lambda: [mp.pi * x[2] * x[2] / 4 * (x[4] - x[3]) / x[5]],
        "pipe_step_outlet_lag": lambda: _lag(mp, a),
        "tank_cmix_step": lambda: _cmix(mp, a),
        "hazen_williams_loss_rhw": lambda: _rhw_loss(mp, a),
        "darcy_weisbach_loss_cw": lambda: _cw_loss(mp, a),
    }
    if name not in simple:
        msg = f"unknown family {name}"
        raise ValueError(msg)
    return simple[name]()


def new_rows(rng: Lcg, taken: set, mp: ModuleType) -> list:
    """Return the "#N" rows: 10 fresh points for each new family, rounded to f32."""
    rows = []
    for name, cands in new_family_draws(rng).items():
        for raw in cands:
            args = tuple(f32(x) for x in raw)
            if (name, args) in taken:
                continue
            taken.add((name, args))
            with mp.workdps(50):
                vals = new_oracle(name, args, mp)
            rows.append(
                "\t".join(
                    [
                        "#N",
                        name,
                        ",".join(repr(x) for x in args),
                        ",".join(mp.nstr(v, 17, strip_zeros=False) for v in vals),
                    ]
                )
            )
    return rows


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
    ap.add_argument(
        "--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv")
    )
    ns = ap.parse_args()
    oracle, mpmath = load_oracle()
    rng = Lcg(20261206)
    taken = fixture_inputs()
    version = "none"
    if ns.upstream_src:
        sys.path.insert(0, ns.upstream_src)
        version = importlib.import_module("fluids").__version__
    today = dt.datetime.now(tz=dt.UTC).date()
    head = (
        f"# generator: tools/sverif/fresh_points.py {today} mpmath {mpmath.__version__}"
    )
    lines = [
        f"{head} upstream {version}",
        (
            "# scalar bound: 256*(eps*abs(o)+tiny); network bound: "
            "16384*(eps*max(abs(output class))+tiny), following PLAN.md"
        ),
        "# inputs rounded to f32; fixture/data duplicates excluded",
    ]
    kept_args: dict = {}
    for name, cands in (draws(rng) | remaining_draws(rng)).items():
        kept = 0
        for raw in cands:
            args = tuple(f32(a) for a in raw)
            if (name, args) in taken or kept == 6:
                continue
            try:
                with mpmath.workdps(60):
                    result = fresh_oracle(name, args, oracle, mpmath)
            except oracle.InvalidError:
                continue
            vals = result if isinstance(result, list) else [result]
            taken.add((name, args))
            kept_args.setdefault(name, []).append(args)
            kept += 1
            up = upstream(name, args, ns.upstream_src)
            shown = ",".join(repr(a) for a in args)
            cells = [
                mpmath.nstr(
                    mpmath.mpf(int(v) if isinstance(v, bool) else v),
                    17,
                    strip_zeros=False,
                )
                for v in vals
            ]
            lines.append("\t".join([name, "0", shown, ",".join(cells), up]))
        required = 6
        if kept != required:
            msg = f"{name}: expected {required} fresh calls, got {kept}"
            raise ValueError(msg)
    try:
        versions = " ".join(
            f"{m} {importlib.import_module(m).__version__}" for m in ("numpy", "scipy")
        )
    except ImportError as err:
        versions = f"unavailable ({err})"
    lines.insert(3, f"# routes: {versions}; python {sys.version.split()[0]}")
    lines += route_rows(kept_args)
    lines += s_rows(kept_args, oracle, mpmath)
    lines += new_rows(Lcg(20261226), taken, mpmath)
    Path(ns.out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
