"""A float64 and float32 mirror (numpy scalars) of the methods of the crate and its stub docs.

The mirror follows the order of operations that the module docs state. The generator compares
it with the oracle to set the tolerance factor k of each fixture row. It also holds the plain
forms that the fixtures must reject. It is not code under test.
"""

from __future__ import annotations

import numpy as np

GRAVITY = 9.80665
PIVOT_ULPS = 1024


class SingularMirrorError(Exception):
    """A pivot of the mirror LDL^T failed the test of crate::linalg."""


class NoConvergenceMirrorError(Exception):
    """The mirror gradient method did not meet its stop rule."""


def area(f: type, d: object) -> object:
    """model::area: PI * d * d / 4."""
    return f(np.pi) * d * d / f(4)


def hazen_williams(f: type, q: object, length: object, d: object, c: object) -> list:
    """headloss::hazen_williams_loss."""
    b = f(0.849) * c * area(f, d) * np.power(d / f(4), f(0.63))
    n = f(1 / 0.54)
    x = abs(q) / b
    t = np.power(x, n - f(1))
    h = length * (t * x)
    g = n * (length * t) / b
    return [-h if q < 0 else h, g]


def hazen_williams_resistance(f: type, length: object, d: object, c: object) -> object:
    """headloss::hazen_williams_resistance."""
    b = f(0.849) * c * area(f, d) * np.power(d / f(4), f(0.63))
    return length / np.power(b, f(1 / 0.54))


def plain_hazen_williams(f: type, q: object, length: object, d: object, c: object) -> list:
    """Mirror the plain form r |q|^n (the resistance overflows f32 for a thin pipe)."""
    r = hazen_williams_resistance(f, length, d, c)
    h = r * np.power(abs(q), f(1 / 0.54))
    return [-h if q < 0 else h, f(1 / 0.54) * h / abs(q) if q != 0 else f(0)]


def reynolds(f: type, q: object, d: object, nu: object) -> object:
    """darcy::reynolds: v = |q| / area(d); re = v * d / nu."""
    v = abs(q) / area(f, d)
    return v * d / nu


def turbulent(f: type, re: object, rel: object) -> tuple:
    """Return the Swamee-Jain f and df/dRe of the darcy module doc."""
    y = rel / f(3.7) + f(5.74) / np.power(re, f(0.9))
    lg = np.log10(y)
    fr = f(0.25) / (lg * lg)
    slope = f(2.583) * np.power(re, f(-1.9)) / (lg * lg * lg * y * f(np.log(10.0)))
    return fr, slope


def friction(f: type, re: object, rel: object) -> tuple:
    """darcy: (f, df/dRe) of the laminar, transition and turbulent rule."""
    if re <= f(2000):
        fr = f(64) / re
        return fr, -(fr / re)
    if re >= f(4000):
        return turbulent(f, re, rel)
    x = (re - f(2000)) / f(2000)
    f0, m0 = f(0.032), f(-0.032)
    f1, s1 = turbulent(f, f(4000), rel)
    m1 = s1 * f(2000)
    x2 = x * x
    x3 = x2 * x
    fr = (
        (f(2) * x3 - f(3) * x2 + f(1)) * f0
        + (x3 - f(2) * x2 + x) * m0
        + (f(3) * x2 - f(2) * x3) * f1
        + (x3 - x2) * m1
    )
    d = (
        (f(6) * x2 - f(6) * x) * f0
        + (f(3) * x2 - f(4) * x + f(1)) * m0
        + (f(6) * x - f(6) * x2) * f1
        + (f(3) * x2 - f(2) * x) * m1
    )
    return fr, d / f(2000)


def darcy_friction_factor(f: type, re: object, rel: object) -> object:
    """darcy::darcy_friction_factor."""
    return friction(f, re, rel)[0]


def darcy_weisbach(f: type, *p: object) -> list:
    """darcy::darcy_weisbach_loss; p is (q, length, d, eps, nu)."""
    q, length, d, eps, nu = p
    a = area(f, d)
    re = reynolds(f, q, d, nu)
    w = length / d
    if re <= f(2000):
        g = f(32) * nu * w / (f(GRAVITY) * d * a)
        return [g * q, g]
    fr, slope = friction(f, re, eps / d)
    v = q / a
    h = fr * w * (v * abs(v)) / (f(2) * f(GRAVITY))
    g = w * abs(v) / (f(2) * f(GRAVITY) * a) * (f(2) * fr + re * slope)
    return [h, g]


def manning(f: type, q: object, length: object, d: object, n: object) -> list:
    """manning::manning_loss."""
    s = area(f, d) * np.power(d / f(4), f(2 / 3))
    v = n * q / s
    return [length * (v * abs(v)), f(2) * length * abs(v) * n / s]


def minor(f: type, q: object, d: object, k: object) -> list:
    """minor::minor_loss."""
    a = area(f, d)
    v = q / a
    return [k * (v * abs(v)) / (f(2) * f(GRAVITY)), k * abs(v) / (f(GRAVITY) * a)]


def pump_curve_one_point(f: type, flow: object, head: object) -> list:
    """pump::pump_curve_one_point."""
    return [f(4) * head / f(3), head / flow / flow / f(3), f(2)]


def pump_curve_three_points(_f: type, *p: object) -> list:
    """pump::pump_curve_three_points (log1p of the small ratios)."""
    _, h0, q1, h1, q2, h2 = p
    c = np.log1p((h1 - h2) / (h0 - h1)) / np.log1p((q2 - q1) / q1)
    return [h0, (h0 - h1) / np.power(q1, c), c]


def plain_three_points(_f: type, *p: object) -> list:
    """Mirror the plain form ln((h0-h2)/(h0-h1)) / ln(q2/q1) (it loses digits)."""
    _, h0, q1, h1, q2, h2 = p
    c = np.log((h0 - h2) / (h0 - h1)) / np.log(q2 / q1)
    return [h0, (h0 - h1) / np.power(q1, c), c]


def pump_gain(f: type, *p: object) -> list:
    """pump::pump_gain; p is (h0, r, c, s, q)."""
    h0, r, c, s, q = p
    s2 = s * s
    u = np.power(s, f(2) - c)
    t = np.power(q, c - f(1))
    return [s2 * h0 - r * u * (t * q), -(c * r * u * t)]


def emitter(f: type, coefficient: object, e: object, p: object) -> list:
    """demand::emitter_flow."""
    if p <= f(0):
        return [f(0), f(0)]
    t = np.power(p, e - f(1))
    return [coefficient * (t * p), e * coefficient * t]


def pressure_demand(f: type, *args: object) -> list:
    """demand::pressure_demand; args is (req, pmin, preq, p, e)."""
    req, pmin, preq, p, e = args
    if p <= pmin:
        return [f(0), f(0)]
    if p >= preq:
        return [req, f(0)]
    w = preq - pmin
    x = (p - pmin) / w
    t = np.power(x, e - f(1))
    return [req * (t * x), e * req * t / w]


def tank_step(f: type, *p: object) -> object:
    """tank::tank_step; p is (lo, hi, d, level, inflow, dt)."""
    lo, hi, d, level, inflow, dt = p
    new = level + inflow * dt / area(f, d)
    return min(max(new, lo), hi)


# ---------------------------------------------------------------- the gradient method


def ldlt_solve(f: type, a: list, b: list) -> list:
    """Mirror the LDL^T solve of crate::linalg (lower triangle, pivot test PIVOT_ULPS eps)."""
    n = len(b)
    eps = np.finfo(f).eps
    lo = [row[:] for row in a]
    d = [f(0)] * n
    for j in range(n):
        v = [lo[j][k] * d[k] for k in range(j)]
        dj = lo[j][j]
        for k in range(j):
            dj = dj - lo[j][k] * v[k]
        if not dj > f(PIVOT_ULPS) * f(eps) * a[j][j]:
            raise SingularMirrorError(j)
        d[j] = dj
        for i in range(j + 1, n):
            s = lo[i][j]
            for k in range(j):
                s = s - lo[i][k] * v[k]
            lo[i][j] = s / dj
    y = [f(0)] * n
    for i in range(n):
        s = f(b[i])
        for k in range(i):
            s = s - lo[i][k] * y[k]
        y[i] = s
    x = [f(0)] * n
    for i in reversed(range(n)):
        s = y[i] / d[i]
        for k in range(i + 1, n):
            s = s - lo[k][i] * x[k]
        x[i] = s
    return x


def pipe_loss(f: type, q: object, p: dict) -> list:
    """law::pipe_loss with the Hazen-Williams law: major plus minor loss."""
    h, g = hazen_williams(f, q, f(p["l"]), f(p["d"]), f(p["c"]))
    if p["k"] > 0:
        hm, gm = minor(f, q, f(p["d"]), f(p["k"]))
        h, g = h + hm, g + gm
    return [h, g]


def assemble(f: type, net: dict, q: list, fixed: list) -> tuple:
    """Mirror steps a to b of the gga module doc: the coefficients, the matrix and the rhs."""
    nj = len(net["junctions"])
    pipes = net["pipes"]
    hg = [pipe_loss(f, q[k], p) if p["open"] else None for k, p in enumerate(pipes)]
    gmax = f(0)
    for v in hg:
        if v is not None and v[1] > gmax:
            gmax = v[1]
    floor = max(gmax * f(np.sqrt(np.finfo(f).eps)), f(np.finfo(f).tiny))
    coef = []
    for v in hg:
        if v is None:
            coef.append(None)
            continue
        pk = f(1) / max(v[1], floor)
        coef.append((pk, pk * v[0]))
    a = [[f(0)] * nj for _ in range(nj)]
    rhs = [-f(d) for _, d in net["junctions"]]
    for k, p in enumerate(pipes):
        if coef[k] is not None:
            _stamp_pipe(nj, (a, rhs), p, (coef[k], q[k], fixed))
    return coef, a, rhs


def _stamp_pipe(nj: int, system: tuple, p: dict, flow: tuple) -> None:
    """Add one open pipe to the matrix and the rhs, in the order of the gga module doc."""
    a, rhs = system
    (pk, yk), qk, fixed = flow
    c = qk - yk
    s, e = p["s"], p["e"]
    if s < nj:
        a[s][s] = a[s][s] + pk
        rhs[s] = rhs[s] - c
    if e < nj:
        a[e][e] = a[e][e] + pk
        rhs[e] = rhs[e] + c
    if s < nj and e < nj:
        a[s][e] = a[s][e] - pk
        a[e][s] = a[e][s] - pk
    elif s >= nj and e < nj:
        rhs[e] = rhs[e] + pk * fixed[s - nj]
    elif e >= nj and s < nj:
        rhs[s] = rhs[s] + pk * fixed[e - nj]


def gga(f: type, net: dict, tol: float | None = None, max_iterations: int = 100) -> tuple:
    """gga::gga_solve: (heads, flows, iterations)."""
    tol = f(np.sqrt(np.finfo(f).eps)) if tol is None else f(tol)
    pipes = net["pipes"]
    fixed = [f(h) for h in net["fixed"]]
    q = [area(f, f(p["d"])) if p["open"] else f(0) for p in pipes]
    last = f(np.inf)
    for it in range(1, max_iterations + 1):
        coef, a, rhs = assemble(f, net, q, fixed)
        heads = ldlt_solve(f, a, rhs)
        node = heads + fixed
        dsum, qsum = f(0), f(0)
        new = []
        for k, p in enumerate(pipes):
            if coef[k] is None:
                new.append(f(0))
                continue
            pk, yk = coef[k]
            qn = (q[k] - yk) + pk * (node[p["s"]] - node[p["e"]])
            dsum = dsum + abs(qn - q[k])
            qsum = qsum + abs(qn)
            new.append(qn)
        q = new
        change = dsum / max(qsum, f(np.finfo(f).tiny))
        if change <= tol and last <= tol:
            return heads, q, it
        last = change
    raise NoConvergenceMirrorError


def eps_run(f: type, model: dict) -> tuple:
    """eps::eps_run: per step solve, then tank::tank_step of each tank."""
    nj, nr = len(model["junctions"]), len(model["reservoirs"])
    levels = [f(t[1]) for t in model["tanks"]]
    out_h, out_q, out_l = [], [], [list(levels)]
    dt = f(model["dt"])
    for s in range(model["steps"]):
        time = dt * f(s)
        idx = int(np.floor(time / f(model["pattern_step"]))) % len(model["pattern"])
        factor = f(model["pattern"][idx])
        net = {
            "junctions": [(e, f(d) * factor) for e, d in model["junctions"]],
            "fixed": [f(h) for h in model["reservoirs"]]
            + [f(t[0]) + lv for t, lv in zip(model["tanks"], levels, strict=True)],
            "pipes": model["pipes"],
        }
        heads, q, _ = gga(f, net)
        out_h.append(heads)
        out_q.append(q)
        new = []
        for i, t in enumerate(model["tanks"]):
            node = nj + nr + i
            inflow = f(0)
            for k, p in enumerate(model["pipes"]):
                if p["e"] == node:
                    inflow = inflow + q[k]
                if p["s"] == node:
                    inflow = inflow - q[k]
            new.append(tank_step(f, f(t[2]), f(t[3]), f(t[4]), levels[i], inflow, dt))
        levels = new
        out_l.append(list(levels))
    return out_h, out_q, out_l
