"""Write tests/fixtures/values.tsv, values_f32.tsv, the input files and MANIFEST.

Run from the repository root: nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date D.
Route O and route S come from formulas.py; the generator stops when they differ by more than
1e-40 of the scale. The tolerance factor k of each row comes from the float mirror (mirror.py).
Route X is a float64 evaluation with independent packages (fluids for the friction factor,
Manning velocity and minor loss; scipy.optimize.root for the networks; numpy for the closed
forms), kept where it is within 1e-9 of the scale of the oracle.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import sys

import fluids
import mpmath
import numpy as np
import scipy
from scipy import optimize

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo
import mirror as mi

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
TYPES = {"f64": (np.float64, 2.0**-52), "f32": (np.float32, 2.0**-23)}
K_MIN = 16
X_REL = 1e-9


class Fixture:
    """The rows of one fixture file."""

    def __init__(self, tname: str) -> None:
        """Start an empty file of the type tname."""
        self.tname = tname
        self.f, self.eps = TYPES[tname]
        self.tiny = float(np.finfo(self.f).tiny)
        self.big = float(np.finfo(self.f).max)
        self.rows: list[str] = []
        self.k_by_function: dict[str, int] = {}
        self.plain_rejects: dict[str, int] = {}

    def exact(self, v: float) -> float:
        """Return the value nearest to v in the type (as a Python float)."""
        return float(self.f(v))

    def args(self, values: list) -> list[float]:
        """Round every argument to the type."""
        return [self.exact(v) for v in values]

    def error(self, function: str, args: list[float], err: str) -> None:
        """Append an error row."""
        text = ",".join(repr(float(a)) for a in args) if args else "-"
        self.rows.append(f"{function}\t{text}\t{err}\t-\t-\t-\t-\t-\t-")

    def value(
        self, function: str, args: list[float], o: float, scale: float, k: int, **kw: object
    ) -> None:
        """Append a value row."""
        text = ",".join(repr(float(a)) for a in args) if args else "-"
        x = kw.get("x")
        xs = repr(float(x)) if x is not None else "-"
        o, scale = float(o), float(scale)
        mono, group = kw.get("mono", "-"), kw.get("group", "-")
        self.rows.append(f"{function}\t{text}\t-\t{o!r}\t{scale!r}\t{k}\t{xs}\t{mono}\t{group}")
        self.k_by_function[function] = max(self.k_by_function.get(function, 0), k)

    def units(self, got: object, o: float, scale: float) -> float:
        """|got - o| in units of eps * scale + tiny."""
        g = float(got)
        if not math.isfinite(g):
            return math.inf
        return abs(g - o) / (self.eps * scale + self.tiny)


def pow2_k(err_units: float) -> int:
    """Return the smallest power of two at least 4 times the error, at least 16."""
    k = K_MIN
    while k < 4 * err_units:
        k *= 2
    return k


def agree(o: list, s: list, scale: list, what: str) -> None:
    """Stop when routes O and S differ by more than 1e-40 of the scale."""
    for a, b, c in zip(o, s, scale, strict=True):
        if abs(a - b) > mpmath.mpf(10) ** -40 * c + mpmath.mpf(10) ** -200:
            msg = f"routes O and S differ: {what}: {a} {b}"
            raise SystemExit(msg)


def finite_in(fx: Fixture, v: object) -> bool:
    """Return true when |v| is finite and not larger than the largest value of the type."""
    return mpmath.isfinite(v) and abs(v) <= fx.big


# ---------------------------------------------------------------- closed forms


def case(fx: Fixture, function: str, raw: list, calls: tuple, **kw: object) -> None:
    """Rows of one call. calls = (oracle, route S, mirror, route X or None).

    The oracle returns a value or a list (a vector result: one row per entry, the entry is the
    first argument). kw: scale (a function of the args giving the scales), plain (a mirror of a
    plain form; the call counts as rejected when it misses the bound), mono, group.
    """
    oracle, route_s, mirror_fn, route_x = calls
    a = fx.args(raw)
    vector = kw.get("vector", True)
    head = [0.0, *a] if vector else a
    try:
        o = oracle(*a)
    except fo.InvalidError as err:
        fx.error(function, head, f"InvalidInput:{err.name}")
        return
    o = o if isinstance(o, list) else [o]
    m = mirror_fn(fx.f, *(fx.f(v) for v in a))
    m = m if isinstance(m, list) else [m]
    if not all(finite_in(fx, v) for v in o):
        if all(math.isfinite(float(v)) for v in m):
            msg = f"{function} {a}: the oracle overflows the type, the mirror does not"
            raise SystemExit(msg)
        fx.error(function, head, "NoValue")
        return
    scale_fn = kw.get("scale")
    sc = [abs(v) for v in o] if scale_fn is None else scale_fn(*a)
    s = route_s(*a)
    agree(o, s if isinstance(s, list) else [s], sc, f"{function} {a}")
    of = [float(v) for v in o]
    scf = [float(v) for v in sc]
    err = max(fx.units(mv, ov, sv) for mv, ov, sv in zip(m, of, scf, strict=True))
    if not math.isfinite(err):
        msg = f"{function} {a}: the mirror gives no finite value"
        raise SystemExit(msg)
    k = pow2_k(err)
    plain = kw.get("plain")
    if plain is not None:
        p = plain(fx.f, *(fx.f(v) for v in a))
        p = p if isinstance(p, list) else [p]
        if any(fx.units(pv, ov, sv) > k for pv, ov, sv in zip(p, of, scf, strict=True)):
            fx.plain_rejects[function] = fx.plain_rejects.get(function, 0) + 1
    xs = route_x(*a) if route_x is not None else None
    if xs is not None and not isinstance(xs, list):
        xs = [xs]
    for i, (ov, sv) in enumerate(zip(of, scf, strict=True)):
        x = route_x_value(fx, xs, i, ov, sv)
        args = [float(i), *a] if vector else a
        mono = kw.get("mono", "-")
        group = f"{kw.get('group', '-')}:{i}" if mono != "-" else "-"
        fx.value(function, args, ov, sv, k, x=x, mono=mono, group=group)


def route_x_value(fx: Fixture, xs: list | None, i: int, ov: float, sv: float) -> float | None:
    """Entry i of route X when it is finite and within X_REL of the oracle, else None."""
    if xs is None or i >= len(xs) or xs[i] is None:
        return None
    xv = float(xs[i])
    if math.isfinite(xv) and abs(xv - ov) <= X_REL * sv + fx.tiny:
        return xv
    return None


def x_hw(q: float, length: float, d: float, c: float) -> list:
    """Route X: numpy float64 of the velocity form solved for the slope."""
    v = abs(q) / (np.pi * d * d / 4)
    s = (v / (0.849 * c * (d / 4) ** 0.63)) ** (1 / 0.54)
    return [math.copysign(length * s, q) if q else 0.0]


def x_dw(q: float, length: float, d: float, eps: float, nu: float) -> list:
    """Route X: fluids (Reynolds, friction_laminar, Swamee_Jain_1976), outside the transition."""
    v = q / (np.pi * d * d / 4)
    re = fluids.Reynolds(V=abs(v), D=d, nu=nu)
    if re == 0:
        return [0.0]
    if re <= 2000:
        fr = fluids.friction.friction_laminar(re)
    elif re >= 4000:
        fr = fluids.friction.Swamee_Jain_1976(re, eps / d)
    else:
        return [None]
    return [fr * length / d * v * abs(v) / (2 * 9.80665)]


def x_friction(re: float, rel: float) -> object:
    """Route X: fluids friction factors outside the transition."""
    if re <= 2000:
        return fluids.friction.friction_laminar(re)
    if re >= 4000:
        return fluids.friction.Swamee_Jain_1976(re, rel)
    return None


def x_manning(q: float, length: float, d: float, n: float) -> list:
    """Route X: fluids.V_Manning at unit slope; S = (V / V1)^2."""
    v = q / (np.pi * d * d / 4)
    v1 = fluids.V_Manning(d / 4, 1.0, n)
    return [math.copysign(length * (v / v1) ** 2, q) if q else 0.0]


def x_minor(q: float, d: float, k: float) -> list:
    """Route X: fluids.head_from_K."""
    v = q / (np.pi * d * d / 4)
    return [math.copysign(fluids.head_from_K(k, abs(v)), q) if q else 0.0]


def closed_rows(fx: Fixture) -> None:
    """Add the rows of the closed-form functions."""
    pipes_hw = [
        (1000.0, 0.3, 130.0),
        (50.0, 0.05, 100.0),
        (5000.0, 1.2, 140.0),
        (2.0, 0.002, 90.0),
        (1.0e7, 2.5, 150.0),
    ]
    flows = [0.0, 1e-9, 1e-4, 0.01, 0.05, 0.3, 2.0, 40.0]
    for p in [*pipes_hw, (1.0, 2e-5, 100.0)]:
        for q in [*flows, -0.05, -2.0]:
            case(
                fx,
                "hazen_williams_loss",
                [q, *p],
                (fo.hazen_williams_loss, fo.hazen_williams_loss_s, mi.hazen_williams, x_hw),
                plain=mi.plain_hazen_williams,
                mono="up" if q >= 0 else "-",
                group=f"hw{p}",
            )
    for q in [1e-19, 1e-18, 5e-18]:
        case(
            fx,
            "hazen_williams_loss",
            [q, 1.0e6, 5e-8, 100.0],
            (fo.hazen_williams_loss, fo.hazen_williams_loss_s, mi.hazen_williams, None),
            plain=mi.plain_hazen_williams,
            mono="up",
            group="hw-thin",
        )
    for args in (
        [math.nan, 1.0, 0.1, 100.0],
        [0.1, 0.0, 0.1, 100.0],
        [0.1, 1.0, -0.1, 100.0],
        [0.1, 1.0, 0.1, math.inf],
    ):
        case(fx, "hazen_williams_loss", args, (fo.hazen_williams_loss, None, None, None))
    for p in [*pipes_hw, (1.0, 2e-5, 100.0), (1.0e30, 1e-6, 1.0), (1e-3, 50.0, 150.0)]:
        case(
            fx,
            "hazen_williams_resistance",
            list(p),
            (
                fo.hazen_williams_resistance,
                fo.hazen_williams_resistance_s,
                mi.hazen_williams_resistance,
                None,
            ),
            vector=False,
        )
    case(
        fx,
        "hazen_williams_resistance",
        [1.0, 0.0, 100.0],
        (fo.hazen_williams_resistance, None, None, None),
        vector=False,
    )
    darcy_rows(fx)
    manning_minor_rows(fx)
    pump_rows(fx)
    demand_rows(fx)
    tank_rows(fx)


def darcy_rows(fx: Fixture) -> None:
    """Add the rows of the Darcy-Weisbach functions."""
    for q in [0.0, 1e-7, 1e-3, 0.05, 2.0, -0.05]:
        for d in [0.05, 0.3, 1.5]:
            for nu in [1.0e-6, 1.3e-6, 5.0e-4]:
                case(
                    fx,
                    "reynolds",
                    [q, d, nu],
                    (
                        fo.reynolds,
                        fo.reynolds_s,
                        mi.reynolds,
                        lambda q, d, nu: fluids.Reynolds(
                            V=abs(q) / (np.pi * d * d / 4), D=d, nu=nu
                        ),
                    ),
                    vector=False,
                )
    case(fx, "reynolds", [0.1, 0.1, 0.0], (fo.reynolds, None, None, None), vector=False)
    case(fx, "reynolds", [math.inf, 0.1, 1e-6], (fo.reynolds, None, None, None), vector=False)
    res = [
        1.0,
        100.0,
        1000.0,
        1999.0,
        2000.0,
        2001.0,
        2500.0,
        3000.0,
        3999.0,
        4000.0,
        4001.0,
        1.0e4,
        1.0e5,
        1.0e6,
        1.0e8,
    ]
    for rel in [0.0, 1e-6, 1e-4, 1e-3, 0.01, 0.05]:
        for re in res:
            case(
                fx,
                "darcy_friction_factor",
                [re, rel],
                (
                    fo.darcy_friction_factor,
                    fo.darcy_friction_factor_s,
                    mi.darcy_friction_factor,
                    x_friction,
                ),
                vector=False,
                scale=friction_scale,
            )
    case(
        fx,
        "darcy_friction_factor",
        [0.0, 1e-4],
        (fo.darcy_friction_factor, None, None, None),
        vector=False,
    )
    case(
        fx,
        "darcy_friction_factor",
        [1e5, -1e-4],
        (fo.darcy_friction_factor, None, None, None),
        vector=False,
    )
    for p in [
        (100.0, 0.1, 4.5e-5, 1.0e-6),
        (1000.0, 0.5, 1.5e-6, 1.3e-6),
        (10.0, 0.02, 0.0, 5.0e-4),
    ]:
        for q in [0.0, 1e-8, 1e-5, 6e-5, 1e-4, 2e-4, 0.002, 0.05, 1.0, -0.05, -1e-5]:
            case(
                fx,
                "darcy_weisbach_loss",
                [q, *p],
                (fo.darcy_weisbach_loss, fo.darcy_weisbach_loss_s, mi.darcy_weisbach, x_dw),
                scale=dw_scale,
            )
    for args in (
        [math.nan, 1.0, 0.1, 0.0, 1e-6],
        [0.1, -1.0, 0.1, 0.0, 1e-6],
        [0.1, 1.0, 0.0, 0.0, 1e-6],
        [0.1, 1.0, 0.1, -1.0, 1e-6],
        [0.1, 1.0, 0.1, 0.0, 0.0],
    ):
        case(fx, "darcy_weisbach_loss", args, (fo.darcy_weisbach_loss, None, None, None))


def manning_minor_rows(fx: Fixture) -> None:
    """Add the rows of manning_loss and minor_loss."""
    for p in [(1000.0, 0.3, 0.013), (50.0, 0.05, 0.011), (5000.0, 1.5, 0.02), (1.0, 1e-4, 0.012)]:
        for q in [0.0, 1e-6, 0.01, 0.3, 5.0, -0.3]:
            case(
                fx,
                "manning_loss",
                [q, *p],
                (fo.manning_loss, fo.manning_loss_s, mi.manning, x_manning),
            )
    for args in (
        [math.inf, 1.0, 0.1, 0.01],
        [0.1, 0.0, 0.1, 0.01],
        [0.1, 1.0, math.nan, 0.01],
        [0.1, 1.0, 0.1, 0.0],
    ):
        case(fx, "manning_loss", args, (fo.manning_loss, None, None, None))
    for d in [0.02, 0.3, 2.0]:
        for k in [0.0, 0.25, 1.5, 10.0]:
            for q in [0.0, 1e-6, 0.01, 0.5, -0.5]:
                case(
                    fx, "minor_loss", [q, d, k], (fo.minor_loss, fo.minor_loss_s, mi.minor, x_minor)
                )
    for args in ([math.nan, 0.1, 1.0], [0.1, 0.0, 1.0], [0.1, 0.1, -1.0]):
        case(fx, "minor_loss", args, (fo.minor_loss, None, None, None))


def friction_scale(re: float, rel: float) -> list:
    """Return the scale of f: |f|, or the sum of |terms| of the Hermite form."""
    with mpmath.workdps(60):
        f = fo.darcy_friction_factor(re, rel)
        if not 2000 < re < 4000:
            return [abs(f)]
        x = (mpmath.mpf(re) - 2000) / 2000
        f1, s1 = fo.swamee_jain(mpmath.mpf(4000), rel), fo.swamee_jain_slope(mpmath.mpf(4000), rel)
        terms = [
            (2 * x**3 - 3 * x**2 + 1) * 0.032,
            (x**3 - 2 * x**2 + x) * 0.032,
            (3 * x**2 - 2 * x**3) * f1,
            (x**3 - x**2) * s1 * 2000,
        ]
        return [sum(abs(t) for t in terms)]


def dw_scale(q: float, length: float, d: float, eps: float, nu: float) -> list:
    """Return the scales of [h, dh/dq]: |h| (|terms| of f) and c |q| (2 f + |Re f'|)."""
    o = fo.darcy_weisbach_loss(q, length, d, eps, nu)
    with mpmath.workdps(60):
        re = 4 * abs(mpmath.mpf(q)) / (mpmath.pi * d * nu)
        if re <= fo.RE_LAM:
            return [abs(o[0]), abs(o[1])]
        f, slope = fo.friction_parts(re, mpmath.mpf(eps) / d)
        fs = friction_scale(float(re), eps / d)[0]
        c = 8 * length / (fo.GRAVITY * mpmath.pi**2 * mpmath.mpf(d) ** 5)
        return [fs / abs(f) * abs(o[0]), c * abs(q) * (2 * fs + abs(re * slope))]


def pump_rows(fx: Fixture) -> None:
    """Pump curve rows."""
    for flow in [1e-4, 0.01, 0.05, 2.0]:
        for head in [0.5, 30.0, 120.0]:
            case(
                fx,
                "pump_curve_one_point",
                [flow, head],
                (fo.pump_curve_one_point, fo.pump_curve_one_point_s, mi.pump_curve_one_point, None),
            )
    case(fx, "pump_curve_one_point", [0.0, 10.0], (fo.pump_curve_one_point, None, None, None))
    case(fx, "pump_curve_one_point", [0.1, math.nan], (fo.pump_curve_one_point, None, None, None))
    pts = [
        [0.0, 50.0, 0.05, 40.0, 0.1, 10.0],
        [0.0, 100.0, 0.02, 95.0, 0.04, 60.0],
        [0.0, 30.0, 0.1, 20.0, 0.10001, 19.999],
        [0.0, 8.0, 0.001, 7.5, 0.003, 0.0],
        [0.0, 60.0, 0.01, 30.0, 0.05, 20.0],
    ]
    for p in pts:
        case(
            fx,
            "pump_curve_three_points",
            p,
            (
                fo.pump_curve_three_points,
                fo.pump_curve_three_points_s,
                mi.pump_curve_three_points,
                None,
            ),
            plain=mi.plain_three_points,
        )
    for p in (
        [0.1, 50.0, 0.05, 40.0, 0.1, 10.0],
        [0.0, 50.0, 0.1, 40.0, 0.05, 10.0],
        [0.0, 50.0, 0.05, 60.0, 0.1, 10.0],
    ):
        case(fx, "pump_curve_three_points", p, (fo.pump_curve_three_points, None, None, None))
    for curve in [(40.0, 4000.0, 2.0), (60.0, 1500.0, 1.5), (30.0, 25.0, 1.0), (20.0, 12.0, 0.8)]:
        for s in [0.6, 1.0, 1.25]:
            for q in [0.0, 1e-5, 0.02, 0.08]:
                case(
                    fx,
                    "pump_gain",
                    [*curve, s, q],
                    (fo.pump_gain, fo.pump_gain_s, mi.pump_gain, x_pump),
                    scale=gain_scale,
                )
    for args in (
        [0.0, 1.0, 2.0, 1.0, 0.1],
        [10.0, 1.0, 2.0, 0.0, 0.1],
        [10.0, 1.0, 2.0, 1.0, -0.1],
        [10.0, -1.0, 2.0, 1.0, 0.1],
    ):
        case(fx, "pump_gain", args, (fo.pump_gain, None, None, None))


def gain_scale(h0: float, r: float, c: float, s: float, q: float) -> list:
    """Return the scales of [h, dh/dq]: the sum of |terms|."""
    o = fo.pump_gain(h0, r, c, s, q)
    with mpmath.workdps(60):
        t2 = abs(r * mpmath.mpf(s) ** (2 - mpmath.mpf(c)) * mpmath.mpf(q) ** c) if q > 0 else 0
        return [abs(s * s * h0) + t2, abs(o[1])]


def x_pump(h0: float, r: float, c: float, s: float, q: float) -> list:
    """Route X: numpy float64 of the affinity form."""
    return [s * s * (h0 - r * (q / s) ** c)]


def demand_rows(fx: Fixture) -> None:
    """Emitter and pressure-driven demand rows."""
    for coef in [0.0, 1e-3, 0.05]:
        for e in [0.5, 1.0, 1.18]:
            for p in [-5.0, 0.0, 1e-8, 0.3, 25.0, 400.0]:
                case(
                    fx,
                    "emitter_flow",
                    [coef, e, p],
                    (
                        fo.emitter_flow,
                        fo.emitter_flow_s,
                        mi.emitter,
                        lambda c, e, p: [c * max(p, 0.0) ** e],
                    ),
                )
    for args in ([-1.0, 0.5, 1.0], [1.0, 0.0, 1.0], [1.0, 0.5, math.nan]):
        case(fx, "emitter_flow", args, (fo.emitter_flow, None, None, None))
    for req, pmin, preq in [(0.01, 0.0, 20.0), (0.002, 5.0, 25.0), (1.5, -2.0, 10.0)]:
        for e in [0.5, 1.0, 2.0]:
            for p in [
                -10.0,
                pmin,
                pmin + 1e-9,
                pmin + 0.1,
                (pmin + preq) / 2,
                preq - 1e-6,
                preq,
                100.0,
            ]:
                case(
                    fx,
                    "pressure_demand",
                    [req, pmin, preq, p, e],
                    (fo.pressure_demand, fo.pressure_demand_s, mi.pressure_demand, x_pdd),
                )
    for args in (
        [-0.1, 0.0, 10.0, 5.0, 0.5],
        [0.1, 5.0, 5.0, 5.0, 0.5],
        [0.1, 0.0, 10.0, math.inf, 0.5],
        [0.1, 0.0, 10.0, 5.0, 0.0],
        [0.1, math.nan, 10.0, 5.0, 0.5],
    ):
        case(fx, "pressure_demand", args, (fo.pressure_demand, None, None, None))


def x_pdd(req: float, pmin: float, preq: float, p: float, e: float) -> list:
    """Route X: numpy float64 of the clipped power law."""
    x = min(max((p - pmin) / (preq - pmin), 0.0), 1.0)
    return [req * x**e]


TANKS = [[30.0, 2.0, 0.5, 5.0, 10.0], [100.0, 0.0, 0.0, 12.0, 25.0], [5.0, 1.0, 1.0, 1.0, 0.5]]


def tank_rows(fx: Fixture) -> None:
    """Tank and pattern rows."""
    for t in TANKS:
        case(
            fx,
            "tank_area",
            t,
            (
                fo.tank_area,
                fo.tank_area_s,
                lambda f, *a: mi.area(f, a[4]),
                lambda *a: np.pi * a[4] ** 2 / 4,
            ),
            vector=False,
        )
        for level in sorted({t[2], t[1], t[3], (t[2] + t[3]) / 2}):
            case(
                fx,
                "tank_volume",
                [*t, level],
                (fo.tank_volume, fo.tank_volume_s, lambda f, *a: mi.area(f, a[4]) * a[5], None),
                vector=False,
            )
            for inflow in [-0.5, -1e-6, 0.0, 0.02, 3.0]:
                for dt in [1.0, 600.0, 3600.0]:
                    case(
                        fx,
                        "tank_step",
                        [*t, level, inflow, dt],
                        (
                            fo.tank_step,
                            fo.tank_step_s,
                            lambda f, *a: mi.tank_step(f, a[2], a[3], a[4], a[5], a[6], a[7]),
                            None,
                        ),
                        vector=False,
                        scale=lambda *a: [
                            max(
                                abs(a[5]),
                                abs(a[6] * a[7] / (math.pi * a[4] ** 2 / 4)),
                                abs(a[2]),
                                abs(a[3]),
                            )
                        ],
                    )
    bad = [
        [math.nan, 1.0, 0.0, 2.0, 1.0],
        [0.0, 1.0, -1.0, 2.0, 1.0],
        [0.0, 0.5, 1.0, 2.0, 1.0],
        [0.0, 1.0, 0.0, 0.5, 1.0],
        [0.0, 1.0, 0.0, 2.0, 0.0],
    ]
    for t in bad:
        case(fx, "tank_area", t, (fo.tank_area, None, None, None), vector=False)
    case(fx, "tank_volume", [*TANKS[0], 6.0], (fo.tank_volume, None, None, None), vector=False)
    case(
        fx,
        "tank_step",
        [*TANKS[0], 2.0, math.nan, 1.0],
        (fo.tank_step, None, None, None),
        vector=False,
    )
    case(
        fx, "tank_step", [*TANKS[0], 2.0, 0.1, 0.0], (fo.tank_step, None, None, None), vector=False
    )
    pattern = [1.0, 1.4, 0.6, 0.25]
    for step in [3600.0, 7200.0, 0.5]:
        for time in [0.0, 1.0, 3599.0, 3600.0, 7200.0, 30000.0, 86400.0, 1.0e6]:
            pattern_case(fx, pattern, step, time)
    pattern_case(fx, [2.0], 60.0, 123.0)
    for f, step, time in [
        ([], 1.0, 0.0),
        ([1.0, -1.0], 1.0, 0.0),
        ([1.0], 0.0, 0.0),
        ([1.0], 1.0, -1.0),
    ]:
        a = [float(len(f)), *f, step, time]
        try:
            fo.pattern_factor(f, step, time)
        except fo.InvalidError as err:
            fx.error("pattern_factor", fx.args(a), f"InvalidInput:{err.name}")


def pattern_case(fx: Fixture, pattern: list, step: float, time: float) -> None:
    """One pattern_factor row: args n, factors, step, time."""
    a = fx.args([float(len(pattern)), *pattern, step, time])
    f, st, tm = a[1:-2], a[-2], a[-1]
    o = fo.pattern_factor(f, st, tm)
    if o != fo.pattern_factor_s(f, st, tm):
        msg = f"pattern routes differ {a}"
        raise SystemExit(msg)
    fx.value("pattern_factor", a, float(o), abs(float(o)), K_MIN)


# ---------------------------------------------------------------- networks


def pipe(s: int, e: int, *dims: float, is_open: bool = True) -> dict:
    """Return a pipe of the oracle; dims is (length, diameter, c) or (length, diameter, c, k)."""
    length, d, c, *rest = dims
    k = rest[0] if rest else 0.0
    return {"s": s, "e": e, "l": length, "d": d, "c": c, "k": k, "open": is_open}


NETWORKS = {
    "branch": {
        "junctions": [(10.0, 0.02)],
        "fixed": [60.0],
        "pipes": [pipe(1, 0, 800.0, 0.2, 120.0)],
    },
    "tree": {
        "junctions": [(20.0, 0.01), (18.0, 0.015), (25.0, 0.005), (15.0, 0.02)],
        "fixed": [80.0],
        "pipes": [
            pipe(4, 0, 1200.0, 0.35, 130.0),
            pipe(0, 1, 600.0, 0.25, 120.0),
            pipe(1, 2, 400.0, 0.1, 100.0),
            pipe(1, 3, 700.0, 0.2, 110.0),
        ],
    },
    "loops": {
        "junctions": [
            (5.0, 0.03),
            (6.0, 0.02),
            (4.0, 0.025),
            (7.0, 0.01),
            (5.5, 0.04),
            (6.5, 0.015),
        ],
        "fixed": [55.0],
        "pipes": [
            pipe(6, 0, 1000.0, 0.45, 130.0),
            pipe(0, 1, 800.0, 0.3, 120.0),
            pipe(1, 2, 700.0, 0.25, 110.0),
            pipe(0, 3, 900.0, 0.3, 120.0),
            pipe(3, 2, 600.0, 0.2, 100.0),
            pipe(3, 4, 750.0, 0.25, 125.0),
            pipe(2, 5, 500.0, 0.2, 100.0),
            pipe(4, 5, 650.0, 0.15, 95.0),
        ],
    },
    "two_reservoirs": {
        "junctions": [(0.0, 0.0), (2.0, 0.01)],
        "fixed": [50.0, 42.0],
        "pipes": [
            pipe(2, 0, 2000.0, 0.3, 130.0),
            pipe(0, 3, 1500.0, 0.25, 120.0),
            pipe(0, 1, 300.0, 0.15, 110.0),
        ],
    },
    "high_heads": {
        "junctions": [(990.0, 0.05), (985.0, 0.08), (980.0, 0.03)],
        "fixed": [1000.0],
        "pipes": [
            pipe(3, 0, 500.0, 0.5, 140.0),
            pipe(0, 1, 500.0, 0.4, 140.0),
            pipe(0, 2, 400.0, 0.4, 140.0),
            pipe(1, 2, 300.0, 0.3, 130.0),
        ],
    },
    "closed_pipe": {
        "junctions": [(10.0, 0.02), (12.0, 0.03), (11.0, 0.01)],
        "fixed": [70.0],
        "pipes": [
            pipe(3, 0, 900.0, 0.3, 120.0),
            pipe(0, 1, 500.0, 0.2, 110.0),
            pipe(1, 2, 400.0, 0.2, 110.0),
            pipe(0, 2, 600.0, 0.25, 120.0, is_open=False),
        ],
    },
    "fixed_link": {
        "junctions": [(0.0, 0.05)],
        "fixed": [40.0, 35.0],
        "pipes": [
            pipe(1, 2, 1000.0, 0.2, 120.0),
            pipe(1, 0, 500.0, 0.3, 130.0),
            pipe(0, 2, 500.0, 0.25, 125.0),
        ],
    },
    "minor_losses": {
        "junctions": [(3.0, 0.02), (2.0, 0.01)],
        "fixed": [30.0],
        "pipes": [pipe(2, 0, 300.0, 0.2, 120.0, 4.0), pipe(0, 1, 200.0, 0.15, 110.0, 10.0)],
    },
    "inflow": {
        "junctions": [(0.0, -0.01), (0.0, 0.03)],
        "fixed": [20.0],
        "pipes": [pipe(2, 0, 400.0, 0.2, 120.0), pipe(0, 1, 300.0, 0.15, 120.0)],
    },
}

BAD_NETWORKS = {
    "island": {
        "junctions": [(0.0, 0.01), (0.0, 0.01), (0.0, 0.02)],
        "fixed": [30.0],
        "pipes": [
            pipe(3, 0, 500.0, 0.2, 120.0),
            pipe(0, 1, 500.0, 0.2, 120.0, is_open=False),
            pipe(1, 2, 300.0, 0.15, 110.0),
        ],
    },
    "no_fixed": {
        "junctions": [(0.0, 0.01), (0.0, 0.0)],
        "fixed": [],
        "pipes": [pipe(0, 1, 100.0, 0.1, 100.0)],
    },
    "self_pipe": {
        "junctions": [(0.0, 0.01)],
        "fixed": [20.0],
        "pipes": [pipe(0, 0, 100.0, 0.1, 100.0)],
    },
    "bad_demand": {
        "junctions": [(0.0, math.nan)],
        "fixed": [20.0],
        "pipes": [pipe(1, 0, 100.0, 0.1, 100.0)],
    },
}


def encode_net(net: dict) -> list:
    """nj, nf, np, junctions (elev, demand), fixed heads, pipes (s, e, l, d, c, k, open)."""
    out = [float(len(net["junctions"])), float(len(net["fixed"])), float(len(net["pipes"]))]
    for e, d in net["junctions"]:
        out += [e, d]
    out += list(net["fixed"])
    for p in net["pipes"]:
        out += [
            float(p["s"]),
            float(p["e"]),
            p["l"],
            p["d"],
            p["c"],
            p["k"],
            1.0 if p["open"] else 0.0,
        ]
    return out


def rounded_net(fx: Fixture, net: dict) -> dict:
    """Return the network with every value rounded to the type."""
    return {
        "junctions": [(fx.exact(e), fx.exact(d)) for e, d in net["junctions"]],
        "fixed": [fx.exact(h) for h in net["fixed"]],
        "pipes": [
            {
                **p,
                "l": fx.exact(p["l"]),
                "d": fx.exact(p["d"]),
                "c": fx.exact(p["c"]),
                "k": fx.exact(p["k"]),
            }
            for p in net["pipes"]
        ],
    }


def x_network(net: dict, start: list) -> list | None:
    """Route X: scipy.optimize.root of the node-head continuity in float64 (no minor losses)."""
    nj = len(net["junctions"])
    if any(p["k"] > 0 for p in net["pipes"]) or nj == 0:
        return None
    n = 1 / 0.54

    def flows(h: np.ndarray) -> list:
        node = list(h) + list(net["fixed"])
        out = []
        for p in net["pipes"]:
            if not p["open"]:
                out.append(0.0)
                continue
            b = 0.849 * p["c"] * (np.pi * p["d"] ** 2 / 4) * (p["d"] / 4) ** 0.63
            r = p["l"] / b**n
            dh = node[p["s"]] - node[p["e"]]
            out.append(math.copysign((abs(dh) / r) ** (1 / n), dh))
        return out

    def residual(h: np.ndarray) -> list:
        q = flows(h)
        res = [-d for _, d in net["junctions"]]
        for k, p in enumerate(net["pipes"]):
            if p["s"] < nj:
                res[p["s"]] -= q[k]
            if p["e"] < nj:
                res[p["e"]] += q[k]
        return res

    sol = optimize.root(
        residual, np.array([float(v) * (1 - 1e-6) for v in start]), method="hybr", tol=1e-14
    )
    if not sol.success:
        return None
    return list(sol.x) + flows(sol.x)


def network_rows(fx: Fixture) -> None:
    """gga_solve rows: kind 0 heads, kind 1 flows."""
    for name, raw in NETWORKS.items():
        net = rounded_net(fx, raw)
        a = encode_net(net)
        heads, q = fo.gga_solve(net)
        sh, sq = fo.gga_solve_s(net, (heads, q))
        hmax = max([abs(v) for v in heads] + [abs(mpmath.mpf(v)) for v in net["fixed"]])
        qmax = max(abs(v) for v in q)
        agree(heads, sh, [hmax] * len(heads), name)
        agree(q, sq, [qmax] * len(q), name)
        mh, mq, _ = mi.gga(fx.f, net)
        err = max(
            [fx.units(m, float(o), float(hmax)) for m, o in zip(mh, heads, strict=True)]
            + [fx.units(m, float(o), float(qmax)) for m, o in zip(mq, q, strict=True)]
        )
        k = pow2_k(err)
        xs = x_network(net, [float(v) for v in heads])
        nj = len(heads)
        for kind, vals, sc in ((0, heads, hmax), (1, q, qmax)):
            for i, v in enumerate(vals):
                x = None
                if xs is not None:
                    xv = xs[i if kind == 0 else nj + i]
                    if abs(xv - float(v)) <= X_REL * float(sc):
                        x = xv
                fx.value("gga_solve", [float(kind), float(i), *a], float(v), float(sc), k, x=x)
    for name, raw in BAD_NETWORKS.items():
        net = rounded_net(fx, raw)
        a = encode_net(net)
        try:
            fo.gga_solve(net)
        except fo.InvalidError as err:
            fx.error("gga_solve", [0.0, 0.0, *a], f"InvalidInput:{err.name}")
        except fo.SingularError:
            fx.error("gga_solve", [0.0, 0.0, *a], "Singular")
        else:
            msg = f"bad network {name} gives a value"
            raise SystemExit(msg)


EPS_MODELS = {
    "fill_and_draw": {
        "junctions": [(20.0, 0.015), (22.0, 0.01), (25.0, 0.012)],
        "reservoirs": [70.0],
        "tanks": [[45.0, 3.0, 0.5, 6.0, 12.0]],
        "pipes": [
            pipe(3, 0, 1500.0, 0.35, 130.0),
            pipe(0, 1, 800.0, 0.25, 120.0, 2.0),
            pipe(1, 2, 600.0, 0.2, 110.0),
            pipe(2, 4, 900.0, 0.3, 120.0),
            pipe(0, 2, 1000.0, 0.2, 115.0),
        ],
        "pattern": [0.6, 1.0, 1.6, 1.2],
        "pattern_step": 7200.0,
        "dt": 3600.0,
        "steps": 8,
    },
    "tank_full": {
        "junctions": [(10.0, 0.002)],
        "reservoirs": [60.0],
        "tanks": [[40.0, 4.5, 1.0, 5.0, 4.0]],
        "pipes": [pipe(1, 0, 500.0, 0.3, 130.0), pipe(0, 2, 300.0, 0.25, 130.0)],
        "pattern": [1.0],
        "pattern_step": 3600.0,
        "dt": 1800.0,
        "steps": 5,
    },
}


def encode_eps(m: dict) -> list:
    """Encode nj, nr, nt, np, steps, dt, pattern_step, npat, then the parts and the pattern."""
    out = [
        float(len(m["junctions"])),
        float(len(m["reservoirs"])),
        float(len(m["tanks"])),
        float(len(m["pipes"])),
    ]
    out += [float(m["steps"]), m["dt"], m["pattern_step"], float(len(m["pattern"]))]
    for e, d in m["junctions"]:
        out += [e, d]
    out += list(m["reservoirs"])
    for t in m["tanks"]:
        out += list(t)
    for p in m["pipes"]:
        out += [
            float(p["s"]),
            float(p["e"]),
            p["l"],
            p["d"],
            p["c"],
            p["k"],
            1.0 if p["open"] else 0.0,
        ]
    out += list(m["pattern"])
    return out


def rounded_eps(fx: Fixture, m: dict) -> dict:
    """Return the model with every value rounded to the type."""
    net = rounded_net(fx, {"junctions": m["junctions"], "fixed": [], "pipes": m["pipes"]})
    return {
        **m,
        "junctions": net["junctions"],
        "pipes": net["pipes"],
        "reservoirs": [fx.exact(h) for h in m["reservoirs"]],
        "tanks": [[fx.exact(v) for v in t] for t in m["tanks"]],
        "pattern": [fx.exact(v) for v in m["pattern"]],
        "dt": fx.exact(m["dt"]),
        "pattern_step": fx.exact(m["pattern_step"]),
    }


def eps_rows(fx: Fixture) -> None:
    """eps_run rows: kind 0 heads, 1 flows, 2 levels."""
    for name, raw in EPS_MODELS.items():
        m = rounded_eps(fx, raw)
        a = encode_eps(m)
        oh, oq, ol = fo.eps_run(m)

        def solver_s(net: dict) -> tuple:
            with mpmath.workdps(60):
                start = fo.gga(net, mpmath.mpf(10) ** -50)
            return fo.gga_solve_s(net, start)

        sh, sq, sl = fo.eps_run(m, solver_s)
        hmax = max(
            [abs(v) for st in oh for v in st]
            + [abs(v) for v in m["reservoirs"]]
            + [abs(t[0]) + abs(t[3]) for t in m["tanks"]]
        )
        qmax = max(abs(v) for st in oq for v in st)
        lmax = max([abs(v) for st in ol for v in st] + [abs(t[3]) for t in m["tanks"]])
        scales = [hmax, qmax, lmax]
        for o_set, s_set, sc in ((oh, sh, scales[0]), (oq, sq, scales[1]), (ol, sl, scales[2])):
            for o_step, s_step in zip(o_set, s_set, strict=True):
                agree(o_step, s_step, [sc] * len(o_step), name)
        mh, mq, ml = mi.eps_run(fx.f, m)
        err = 0.0
        for o_set, m_set, sc in ((oh, mh, scales[0]), (oq, mq, scales[1]), (ol, ml, scales[2])):
            for o_step, m_step in zip(o_set, m_set, strict=True):
                err = max(
                    [err]
                    + [
                        fx.units(mv, float(ov), float(sc))
                        for mv, ov in zip(m_step, o_step, strict=True)
                    ]
                )
        k = pow2_k(err)
        for kind, o_set, sc in ((0, oh, scales[0]), (1, oq, scales[1]), (2, ol, scales[2])):
            flat = [v for s in o_set for v in s]
            for i, v in enumerate(flat):
                fx.value("eps_run", [float(kind), float(i), *a], float(v), float(sc), k)
    bad = rounded_eps(fx, EPS_MODELS["tank_full"])
    bad = {**bad, "pattern": []}
    fx.error("eps_run", [0.0, 0.0, *encode_eps(bad)], "InvalidInput:pattern")
    bad = {**rounded_eps(fx, EPS_MODELS["tank_full"]), "dt": 0.0}
    fx.error("eps_run", [0.0, 0.0, *encode_eps(bad)], "InvalidInput:hydraulic_step")


# ---------------------------------------------------------------- input files and laws


INP_FILES = {
    1: "net_1.inp",
    2: "net_2.inp",
    3: "bad_node.inp",
    4: "bad_number.inp",
    5: "bad_status.inp",
    6: "before_section.inp",
    7: "few_fields.inp",
    8: "bad_units.inp",
}


def inp_text(variant: int) -> tuple:
    """Return the text of an input file and the planted error line (0 for none)."""
    lines = [
        "[TITLE]",
        "generated test network (test numbers); ; a comment line",
        "",
        "[JUNCTIONS]",
        ";ID  Elev  Demand  Pattern",
        " J1\t710\t0.5\t P1",
        " J2  700  1.25",
        " j-3 695.5",
        "[RESERVOIRS]",
        " R1 800 ; source",
        "[tanks]",
        " T1 850 12 1.5 20 15.24 0",
        "[PIPES]",
        " P1 R1 J1 3000 300 120",
        " P2 J1 J2 1500 250 110 0.5 Open",
        " P3 J2 j-3 900 200 100 2 closed",
        " P4 j-3 T1 1200 250 120 0",
        "[COORDINATES]",
        " J1 1 2",
        "[OPTIONS]",
        " Units LPS",
        " Headloss D-W",
        " Trials 40",
        "[END]",
        "[JUNCTIONS]",
        " IGNORED 1 2",
    ]
    error = 0
    if variant == 2:
        lines = [
            "[PIPES]",
            "Z1 A B 10 0.1 130",
            "[JUNCTIONS]",
            "A 1.5e1 -2.5E-3",
            "[RESERVOIRS]",
            "B 2e2",
            "[OPTIONS]",
            "UNITS gpm",
            "headloss c-m",
        ]
    elif variant == 3:
        lines[14] = " P2 J1 JX 1500 250 110 0.5 Open"
        error = 15
    elif variant == 4:
        lines[6] = " J2  70o  1.25"
        error = 7
    elif variant == 5:
        lines[14] = " P2 J1 J2 1500 250 110 0.5 CV"
        error = 15
    elif variant == 6:
        lines.insert(0, "J0 1 2")
        error = 1
    elif variant == 7:
        lines[11] = " T1 850 12 1.5 20"
        error = 12
    elif variant == 8:
        lines[20] = " Units BARRELS"
        error = 21
    return "\n".join(lines) + "\n", error


def write_inp_files() -> dict:
    """Write the input files; return {file id: (text, error line)}."""
    out = {}
    for fid, name in INP_FILES.items():
        text, error = inp_text(fid)
        (FIX / name).write_text(text, encoding="utf-8")
        out[fid] = (text, error)
    return out


def inp_values(m: dict) -> list:
    """Return the (kind, value) pairs of a parsed model, in the layout of the inp_read rows."""
    values = []
    for j in m["junctions"]:
        values += [(0, j[1]), (1, j[2])]
    values += [(2, r[1]) for r in m["reservoirs"]]
    for t in m["tanks"]:
        values += [(3 + i, v) for i, v in enumerate(t[1:6])]
    for p in m["pipes"]:
        values += [
            (8, float(p[1])),
            (9, float(p[2])),
            (10, p[3]),
            (11, p[4]),
            (12, p[5]),
            (13, p[6]),
            (14, 1.0 if p[7] else 0.0),
        ]
    values += [(15, float(m["units"])), (16, float(m["headloss"]))]
    return values


def inp_rows(fx: Fixture, files: dict) -> None:
    """inp_counts, inp_read and flow_unit_factor rows (exact values; route S is the parser)."""
    for fid, (text, error) in files.items():
        try:
            counts = fo.inp_counts(text)
        except fo.ParseError as err:
            fx.error("inp_counts", [float(fid), 0.0], f"Parse:{err.line}")
            counts = None
        if counts is not None:
            for i, c in enumerate(counts):
                fx.value("inp_counts", [float(fid), float(i)], float(c), float(c), K_MIN)
        try:
            m = fo.parse_inp(text)
        except fo.ParseError as err:
            if err.line != error:
                msg = f"input file {fid}: parse error at line {err.line}, planted at {error}"
                raise SystemExit(msg) from None
            fx.error("inp_read", [float(fid), 0.0, 0.0], f"Parse:{err.line}")
            continue
        if error:
            msg = f"input file {fid}: the planted error at line {error} was not found"
            raise SystemExit(msg)
        seen: dict[int, int] = {}
        for kind, v in inp_values(m):
            entry = seen.get(kind, 0)
            seen[kind] = entry + 1
            o = fx.exact(v)
            fx.value("inp_read", [float(fid), float(kind), float(entry)], o, abs(o), K_MIN)
    for code in range(10):
        o = fo.flow_unit_factor(code)
        agree([o], [fo.flow_unit_factor_s(code)], [abs(o)], "flow_unit_factor")
        ov = float(fx.f(float(o)))
        fx.value("flow_unit_factor", [float(code)], ov, abs(ov), K_MIN)
    fx.error("flow_unit_factor", [10.0], "InvalidInput:code")


LAWS = {0: "hw", 1: "dw", 2: "cm"}


def law_oracle(*p: float) -> list:
    """Route O of pipe_loss: the checks (law, pipe, q), then the major plus the minor loss.

    p is (law, nu, q, length, d, rough, minor).
    """
    law, nu, q, length, d, rough, minor = p
    if law == 1 and not (math.isfinite(nu) and nu > 0):
        raise fo.InvalidError(name="law")
    pipe_ok = all(math.isfinite(v) and v > 0 for v in (length, d, rough))
    if not (pipe_ok and math.isfinite(minor) and minor >= 0):
        raise fo.InvalidError(name="pipe")
    fo.finite("q", q)
    if law == 0:
        h = fo.hazen_williams_loss(q, length, d, rough)
    elif law == 1:
        h = fo.darcy_weisbach_loss(q, length, d, rough, nu)
    else:
        h = fo.manning_loss(q, length, d, rough)
    m = fo.minor_loss(q, d, minor)
    return [h[0] + m[0], h[1] + m[1]]


def law_s(*p: float) -> list:
    """Route S of pipe_loss; p is (law, nu, q, length, d, rough, minor)."""
    law, nu, q, length, d, rough, minor = p
    if law == 0:
        h = fo.hazen_williams_loss_s(q, length, d, rough)
    elif law == 1:
        h = fo.darcy_weisbach_loss_s(q, length, d, rough, nu)
    else:
        h = fo.manning_loss_s(q, length, d, rough)
    m = fo.minor_loss_s(q, d, minor)
    return [h[0] + m[0], h[1] + m[1]]


def law_mirror(f: type, *p: object) -> list:
    """Mirror law::pipe_loss: the major loss, plus the minor loss when K > 0.

    p is (law, nu, q, length, d, rough, minor).
    """
    law, nu, q, length, d, rough, minor = p
    if law == 0:
        h = mi.hazen_williams(f, q, length, d, rough)
    elif law == 1:
        h = mi.darcy_weisbach(f, q, length, d, rough, nu)
    else:
        h = mi.manning(f, q, length, d, rough)
    if minor > 0:
        m = mi.minor(f, q, d, minor)
        h = [h[0] + m[0], h[1] + m[1]]
    return h


def law_scale(*p: float) -> list:
    """Return the scales: the sum of the scales of the parts; p as in law_oracle."""
    law, nu, q, length, d, rough, minor = p
    if law == 1:
        h = dw_scale(q, length, d, rough, nu)
    else:
        h = [
            abs(v)
            for v in (
                fo.hazen_williams_loss(q, length, d, rough)
                if law == 0
                else fo.manning_loss(q, length, d, rough)
            )
        ]
    m = fo.minor_loss(q, d, minor)
    return [h[0] + abs(m[0]), h[1] + abs(m[1])]


def law_rows(fx: Fixture) -> None:
    """pipe_loss rows: args entry, law, viscosity, q, length, diameter, roughness, minor."""
    for law, rough in ((0.0, 120.0), (1.0, 4.5e-5), (2.0, 0.012)):
        for minor in (0.0, 2.5):
            for q in (0.0, 1e-5, 0.02, 0.4, -0.02):
                case(
                    fx,
                    "pipe_loss",
                    [law, 1.0e-6, q, 600.0, 0.25, rough, minor],
                    (law_oracle, law_s, law_mirror, None),
                    scale=law_scale,
                )
    for args in (
        [0.0, 1e-6, 0.1, 100.0, 0.1, 120.0, -1.0],
        [1.0, 0.0, 0.1, 100.0, 0.1, 1e-4, 0.0],
        [0.0, 1e-6, math.nan, 100.0, 0.1, 120.0, 0.0],
    ):
        case(fx, "pipe_loss", args, (law_oracle, None, None, None))


# ---------------------------------------------------------------- files


def header(fx: Fixture, date: str) -> list[str]:
    """Return the comment lines of a fixture file."""
    py = sys.version.split()[0]
    ks = ", ".join(f"{n} {k}" for n, k in fx.k_by_function.items())
    rej = ", ".join(f"{n} {c}" for n, c in fx.plain_rejects.items()) or "none"
    tn = "float64" if fx.tname == "f64" else "float32"
    versions = (
        f"python {py}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; fluids {fluids.__version__}"
    )
    return [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions}",
        (
            f"# type: {tn}; args: the arguments as exact values of the type, comma-separated, in "
            "the layout of PLAN.md section 'Fixture layout' (the first argument of a vector "
            "function is the entry; of a network function the kind and the entry)"
        ),
        (
            "# route O: o = mpmath at 60 digits of the closed form, or the gradient method at 60 "
            "digits iterated to a relative change of 1e-50 (tools/oracle/formulas.py), rounded to "
            "f64; route S: an independent second calculation at 100 digits agrees within "
            "1e-40 * scale"
        ),
        (
            "# bound: |y - o| <= k * (eps * scale + tiny); eps = 2^-52 (f64) or 2^-23 (f32); "
            "tiny = the smallest normal value of the type; scale = |o|, or the sum of |terms| of "
            "the defining form, or the largest |value| of the same output class (heads, flows, "
            "levels) of one network"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of a float mirror "
            "of the stated method (tools/oracle/mirror.py) over the rows of one call, at least 16"
        ),
        (
            "# route X: x = an independent float64 value (fluids, scipy.optimize.root, numpy) "
            "where it is within 1e-9 * scale of o; check |y - x| <= bound + |x - o|"
        ),
        (
            "# route P: mono up/down over the rows of one group in file order: no step against "
            "the direction larger than 2 * bound"
        ),
        (
            "# error: NoValue (a result is not finite in the type), Singular (a junction without "
            "a path to a fixed head), Parse:<line>, or InvalidInput:<argument name>"
        ),
        f"# k by function: {ks}",
        f"# rows that reject the plain form: {rej}",
        "function\targs\terror\to\tscale\tk\tx\tmono\tgroup",
    ]


def build(tname: str, files: dict) -> Fixture:
    """All rows of one type."""
    fx = Fixture(tname)
    closed_rows(fx)
    law_rows(fx)
    network_rows(fx)
    eps_rows(fx)
    inp_rows(fx, files)
    return fx


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    """Write the fixture files and MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    FIX.mkdir(parents=True, exist_ok=True)
    files = write_inp_files()
    out = []
    for tname, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        fx = build(tname, files)
        (FIX / name).write_text("\n".join(header(fx, args.date) + fx.rows) + "\n", encoding="utf-8")
        out.append((name, len(fx.rows)))
        print(f"{name}: {len(fx.rows)} rows")
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    lines += [f"{sha(FIX / name)} {n} tests/fixtures/{name}" for name, n in out]
    lines += [f"{sha(FIX / name)} 0 tests/fixtures/{name}" for name in INP_FILES.values()]
    lines += [
        f"{sha(ROOT / 'tools' / 'oracle' / src)} 0 tools/oracle/{src}"
        for src in ("formulas.py", "mirror.py", "gen_fixtures.py")
    ]
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
