"""The oracle of ricemath-fluid-network: route O (60 digits) and route S (100 digits).

Each function takes the arguments of the crate function (as Python floats, exact values of the
type) and returns mpmath values. Route O evaluates the defining closed form or iterates the
stated equations to convergence at 60 digits. Route S is an independent calculation at 100
digits: another form of the same law, numerical derivatives (mpmath.diff), a root of the
equations in another formulation (mpmath.findroot) or a second parser. The input rules raise
InvalidError with the argument name, in the order of the signature.
"""

from __future__ import annotations

import math
from fractions import Fraction

import mpmath
from mpmath import mpf

# The constants are made at 110 digits; each route sets its own precision with workdps.
mpmath.mp.dps = 110
GRAVITY = mpf("9.80665")
HW_K = mpf("0.849")
HW_R = mpf("0.63")
HW_N = 1 / mpf("0.54")
RE_LAM = 2000
RE_TURB = 4000


class InvalidError(Exception):
    """An argument breaks the input rules; name is the argument."""

    def __init__(self, name: str) -> None:
        """Keep the name."""
        super().__init__(name)
        self.name = name


class SingularError(Exception):
    """A junction has no path to a fixed-head node."""


class ParseError(Exception):
    """A line of an input text breaks the format; line is the line number (from 1)."""

    def __init__(self, line: int) -> None:
        """Keep the line number."""
        super().__init__(line)
        self.line = line


def finite(name: str, v: float) -> None:
    """Raise when v is not finite."""
    if not math.isfinite(v):
        raise InvalidError(name)


def positive(name: str, v: float) -> None:
    """Raise when v is not finite and greater than 0."""
    if not (math.isfinite(v) and v > 0):
        raise InvalidError(name)


def non_negative(name: str, v: float) -> None:
    """Raise when v is not finite and not less than 0."""
    if not (math.isfinite(v) and v >= 0):
        raise InvalidError(name)


def sign(q: mpf) -> int:
    """Return -1 for a negative value, else 1."""
    return -1 if q < 0 else 1


def area(d: mpf) -> mpf:
    """Return pi d^2 / 4."""
    return mpmath.pi * d * d / 4


def deriv(fn: object, x: float) -> mpf:
    """Return the derivative of fn at x by mpmath.diff (at the working precision)."""
    return mpmath.diff(fn, mpf(x))


# ---------------------------------------------------------------- the Hazen-Williams law


def hw_base(length: float, diameter: float, c: float) -> mpf:
    """Check the pipe arguments and return B = K C A (d/4)^0.63."""
    positive("length", length)
    positive("diameter", diameter)
    positive("c", c)
    d = mpf(diameter)
    return HW_K * c * area(d) * (d / 4) ** HW_R


def hazen_williams_resistance(length: float, diameter: float, c: float) -> mpf:
    """Route O: r = L / B^n."""
    with mpmath.workdps(60):
        return +(length / hw_base(length, diameter, c) ** HW_N)


def hazen_williams_resistance_s(length: float, diameter: float, c: float) -> mpf:
    """Route S: r = L S(1) with the slope of a unit flow from the velocity form, by logs."""
    with mpmath.workdps(100):
        d = mpf(diameter)
        rr = d / 4
        v = 1 / area(d)
        slope = mpmath.exp(
            (mpmath.log(v) - mpmath.log(HW_K * c) - HW_R * mpmath.log(rr)) / mpf("0.54")
        )
        return +(length * slope)


def hazen_williams_loss(q: float, length: float, diameter: float, c: float) -> list:
    """Route O: [h, dh/dq]."""
    finite("q", q)
    with mpmath.workdps(60):
        b = hw_base(length, diameter, c)
        x = abs(mpf(q)) / b
        h = length * x**HW_N
        g = HW_N * length * x ** (HW_N - 1) / b
        return [sign(q) * h if q != 0 else mpf(0), g]


def hazen_williams_loss_s(q: float, length: float, diameter: float, c: float) -> list:
    """Route S: h = r |q|^n with r of route S, dh/dq by mpmath.diff (0 at q = 0)."""
    with mpmath.workdps(100):
        r = hazen_williams_resistance_s(length, diameter, c)

        def h(x: mpf) -> mpf:
            return sign(x) * r * abs(x) ** HW_N

        g = deriv(h, q) if q != 0 else mpf(0)
        return [h(mpf(q)), g]


# ---------------------------------------------------------------- Darcy-Weisbach


def reynolds(q: float, diameter: float, viscosity: float) -> mpf:
    """Route O: Re = 4 |q| / (pi d nu)."""
    finite("q", q)
    positive("diameter", diameter)
    positive("viscosity", viscosity)
    with mpmath.workdps(60):
        return 4 * abs(mpf(q)) / (mpmath.pi * diameter * viscosity)


def reynolds_s(q: float, diameter: float, viscosity: float) -> mpf:
    """Route S: Re = V d / nu with V = |q| / A."""
    with mpmath.workdps(100):
        return abs(mpf(q)) / area(mpf(diameter)) * diameter / viscosity


def swamee_jain(re: mpf, rel: mpf) -> mpf:
    """Return the Swamee-Jain friction factor."""
    return mpf("0.25") / mpmath.log10(rel / mpf("3.7") + mpf("5.74") / re ** mpf("0.9")) ** 2


def swamee_jain_slope(re: mpf, rel: mpf) -> mpf:
    """Return df/dRe of the Swamee-Jain form (closed form)."""
    y = rel / mpf("3.7") + mpf("5.74") / re ** mpf("0.9")
    lg = mpmath.log10(y)
    return mpf("0.5") * mpf("0.9") * mpf("5.74") * re ** mpf("-1.9") / (lg**3 * y * mpmath.log(10))


def friction_parts(re: mpf, rel: mpf) -> tuple:
    """Return (f, df/dRe) of the crate rule: laminar, cubic Hermite transition, turbulent."""
    if re <= RE_LAM:
        return 64 / re, -64 / re**2
    if re >= RE_TURB:
        return swamee_jain(re, rel), swamee_jain_slope(re, rel)
    w = mpf(RE_TURB - RE_LAM)
    x = (re - RE_LAM) / w
    f0, m0 = mpf(64) / RE_LAM, -mpf(64) / RE_LAM**2 * w
    f1, m1 = swamee_jain(mpf(RE_TURB), rel), swamee_jain_slope(mpf(RE_TURB), rel) * w
    h00, h10 = 2 * x**3 - 3 * x**2 + 1, x**3 - 2 * x**2 + x
    h01, h11 = -2 * x**3 + 3 * x**2, x**3 - x**2
    d00, d10 = 6 * x**2 - 6 * x, 3 * x**2 - 4 * x + 1
    d01, d11 = -6 * x**2 + 6 * x, 3 * x**2 - 2 * x
    f = h00 * f0 + h10 * m0 + h01 * f1 + h11 * m1
    slope = (d00 * f0 + d10 * m0 + d01 * f1 + d11 * m1) / w
    return f, slope


def darcy_friction_factor(re: float, rel: float) -> mpf:
    """Route O: the friction factor of the crate rule."""
    positive("re", re)
    non_negative("rel_roughness", rel)
    with mpmath.workdps(60):
        return friction_parts(mpf(re), mpf(rel))[0]


def friction_s(re: mpf, rel: mpf) -> mpf:
    """Route S of the friction factor: other forms; the cubic from a 4 x 4 linear system."""
    if re <= RE_LAM:
        return mpf(64) / re

    def sj(r: mpf) -> mpf:
        return (1 / (-2 * mpmath.log10(rel / mpf("3.7") + mpf("5.74") / r ** mpf("0.9")))) ** 2

    if re >= RE_TURB:
        return sj(re)
    a = mpmath.matrix(
        [
            [1, RE_LAM, RE_LAM**2, RE_LAM**3],
            [0, 1, 2 * RE_LAM, 3 * RE_LAM**2],
            [1, RE_TURB, RE_TURB**2, RE_TURB**3],
            [0, 1, 2 * RE_TURB, 3 * RE_TURB**2],
        ]
    )
    rhs = mpmath.matrix(
        [mpf(64) / RE_LAM, -mpf(64) / RE_LAM**2, sj(mpf(RE_TURB)), mpmath.diff(sj, RE_TURB)]
    )
    co = mpmath.lu_solve(a, rhs)
    return co[0] + co[1] * re + co[2] * re**2 + co[3] * re**3


def darcy_friction_factor_s(re: float, rel: float) -> mpf:
    """Route S of darcy_friction_factor."""
    with mpmath.workdps(100):
        return friction_s(mpf(re), mpf(rel))


def dw_check(q: float, length: float, diameter: float, roughness: float, viscosity: float) -> None:
    """Check the input rules of darcy_weisbach_loss."""
    finite("q", q)
    positive("length", length)
    positive("diameter", diameter)
    non_negative("roughness", roughness)
    positive("viscosity", viscosity)


def darcy_weisbach_loss(*args: float) -> list:
    """Route O: [h, dh/dq]: Hagen-Poiseuille for Re <= 2000, else f c q |q|."""
    dw_check(*args)
    q, length, d, eps, nu = (mpf(v) for v in args)
    with mpmath.workdps(60):
        re = 4 * abs(q) / (mpmath.pi * d * nu)
        if re <= RE_LAM:
            g = 128 * nu * length / (GRAVITY * mpmath.pi * d**4)
            return [g * q, g]
        f, slope = friction_parts(re, eps / d)
        c = 8 * length / (GRAVITY * mpmath.pi**2 * d**5)
        return [f * c * q * abs(q), c * abs(q) * (2 * f + re * slope)]


def darcy_weisbach_loss_s(*args: float) -> list:
    """Route S: h = f L/d V^2/(2g) with the route S friction factor; dh/dq by mpmath.diff."""
    q0, length, d, eps, nu = (mpf(v) for v in args)
    with mpmath.workdps(100):

        def h(q: mpf) -> mpf:
            v = q / area(d)
            re = abs(v) * d / nu
            if re == 0:
                return mpf(0)
            return friction_s(re, eps / d) * length / d * v * abs(v) / (2 * GRAVITY)

        return [h(q0), mpmath.diff(h, q0)]


# ---------------------------------------------------------------- Manning and minor losses


def manning_loss(q: float, length: float, diameter: float, n: float) -> list:
    """Route O: h = L n^2 q |q| / (A^2 R^(4/3)), dh/dq = 2 L n^2 |q| / (A^2 R^(4/3))."""
    finite("q", q)
    positive("length", length)
    positive("diameter", diameter)
    positive("n", n)
    with mpmath.workdps(60):
        d, ln2, qq = mpf(diameter), mpf(length) * mpf(n) ** 2, mpf(q)
        den = area(d) ** 2 * (d / 4) ** (mpf(4) / 3)
        return [ln2 * qq * abs(qq) / den, 2 * ln2 * abs(qq) / den]


def manning_loss_s(q: float, length: float, diameter: float, n: float) -> list:
    """Route S: the slope from the velocity form V = R^(2/3) S^(1/2) / n; mpmath.diff."""
    with mpmath.workdps(100):
        d = mpf(diameter)

        def h(x: mpf) -> mpf:
            v = x / area(d)
            s = (v * n / (d / 4) ** (mpf(2) / 3)) ** 2
            return sign(x) * length * s

        return [h(mpf(q)), mpmath.diff(h, mpf(q)) if q != 0 else mpf(0)]


def minor_loss(q: float, diameter: float, k: float) -> list:
    """Route O: h = K v |v| / (2 g), dh/dq = K |v| / (g A)."""
    finite("q", q)
    positive("diameter", diameter)
    non_negative("k", k)
    with mpmath.workdps(60):
        a = area(mpf(diameter))
        v = q / a
        return [k * v * abs(v) / (2 * GRAVITY), k * abs(v) / (GRAVITY * a)]


def minor_loss_s(q: float, diameter: float, k: float) -> list:
    """Route S: h = 8 K q |q| / (g pi^2 d^4); mpmath.diff."""
    with mpmath.workdps(100):

        def h(x: mpf) -> mpf:
            return 8 * k * x * abs(x) / (GRAVITY * mpmath.pi**2 * mpf(diameter) ** 4)

        return [h(mpf(q)), mpmath.diff(h, mpf(q)) if q != 0 else mpf(0)]


# ---------------------------------------------------------------- pumps


def pump_curve_one_point(flow: float, head: float) -> list:
    """Route O: [4/3 head, head / (3 flow^2), 2]."""
    positive("flow", flow)
    positive("head", head)
    with mpmath.workdps(60):
        return [mpf(4) / 3 * head, mpf(head) / (3 * mpf(flow) ** 2), mpf(2)]


def pump_curve_one_point_s(flow: float, head: float) -> list:
    """Route S: the quadratic a + b q + c q^2 through (0, 4h/3), (q, h), (2q, 0)."""
    with mpmath.workdps(100):
        q = mpf(flow)
        a = mpmath.matrix([[1, 0, 0], [1, q, q**2], [1, 2 * q, 4 * q**2]])
        co = mpmath.lu_solve(a, mpmath.matrix([mpf(4) * head / 3, head, 0]))
        return [co[0], -co[2], mpf(2)]


def check_points(p: list) -> None:
    """Check the input rules of pump_curve_three_points (flattened points)."""
    q0, h0, q1, h1, q2, h2 = p
    if not all(math.isfinite(v) for v in p):
        raise InvalidError(name="points")
    if not (q0 == 0 and 0 < q1 < q2 and h0 > h1 > h2 >= 0):
        raise InvalidError(name="points")


def pump_curve_three_points(*p: float) -> list:
    """Route O: c = ln((h0-h2)/(h0-h1)) / ln(q2/q1), r = (h0-h1) / q1^c."""
    check_points(list(p))
    _, h0, q1, h1, q2, h2 = (mpf(v) for v in p)
    with mpmath.workdps(60):
        c = mpmath.log((h0 - h2) / (h0 - h1)) / mpmath.log(q2 / q1)
        return [h0, (h0 - h1) / q1**c, c]


def pump_curve_three_points_s(*p: float) -> list:
    """Route S: c as the root of (h0-h1) q2^c = (h0-h2) q1^c (findroot); r from point 3."""
    _, h0, q1, h1, q2, h2 = (mpf(v) for v in p)
    with mpmath.workdps(100):
        c0 = float(mpmath.log((h0 - h2) / (h0 - h1)) / mpmath.log(q2 / q1))

        def fn(c: mpf) -> mpf:
            return c * mpmath.log(q2 / q1) - mpmath.log((h0 - h2) / (h0 - h1))

        c = mpmath.findroot(fn, mpf(c0) * (1 + mpf(10) ** -6), tol=mpf(10) ** -95)
        return [h0, (h0 - h2) / q2**c, c]


def check_curve(curve: list) -> None:
    """Check the input rules of a pump curve [h0, r, c]."""
    h0, r, c = curve
    if not (all(math.isfinite(v) for v in curve) and h0 > 0 and r >= 0 and c > 0):
        raise InvalidError(name="curve")


def pump_gain(h0: float, r: float, c: float, speed: float, q: float) -> list:
    """Route O: h = s^2 h0 - r s^(2-c) q^c, dh/dq = -c r s^(2-c) q^(c-1)."""
    check_curve([h0, r, c])
    positive("speed", speed)
    non_negative("q", q)
    with mpmath.workdps(60):
        s, qq, cc = mpf(speed), mpf(q), mpf(c)
        u = s ** (2 - cc)
        t = (
            qq ** (cc - 1)
            if qq > 0
            else (mpf(1) if cc == 1 else (mpf(0) if cc > 1 else mpmath.inf))
        )
        return [s * s * h0 - r * u * qq**cc, -cc * r * u * t]


def pump_gain_s(h0: float, r: float, c: float, speed: float, q: float) -> list:
    """Route S: the affinity form s^2 H(q/s); the slope by mpmath.diff (q > 0)."""
    with mpmath.workdps(100):
        s, cc = mpf(speed), mpf(c)

        def h(x: mpf) -> mpf:
            return s * s * (h0 - r * (x / s) ** cc)

        if q > 0:
            g = mpmath.diff(h, mpf(q))
        else:
            g = (
                -cc
                * r
                * s ** (2 - cc)
                * (mpf(1) if cc == 1 else (mpf(0) if cc > 1 else mpmath.inf))
            )
        return [h(mpf(q)), g]


# ---------------------------------------------------------------- demand


def emitter_flow(coefficient: float, exponent: float, pressure: float) -> list:
    """Route O: [C p^g, g C p^(g-1)] for p > 0, else [0, 0]."""
    non_negative("coefficient", coefficient)
    positive("exponent", exponent)
    finite("pressure", pressure)
    with mpmath.workdps(60):
        if pressure <= 0:
            return [mpf(0), mpf(0)]
        p, e = mpf(pressure), mpf(exponent)
        return [coefficient * p**e, e * coefficient * p ** (e - 1)]


def emitter_flow_s(coefficient: float, exponent: float, pressure: float) -> list:
    """Route S: exp(g ln p) and mpmath.diff."""
    with mpmath.workdps(100):
        if pressure <= 0:
            return [mpf(0), mpf(0)]

        def fn(p: mpf) -> mpf:
            return coefficient * mpmath.exp(exponent * mpmath.log(p))

        return [fn(mpf(pressure)), mpmath.diff(fn, mpf(pressure))]


def pressure_demand(required: float, p_min: float, p_req: float, p: float, e: float) -> list:
    """Route O: the pressure-driven demand d_req x^e, x = (p - p_min) / (p_req - p_min)."""
    non_negative("required", required)
    finite("p_min", p_min)
    finite("p_required", p_req)
    if not p_req > p_min:
        raise InvalidError(name="p_required")
    finite("pressure", p)
    positive("exponent", e)
    with mpmath.workdps(60):
        if p <= p_min:
            return [mpf(0), mpf(0)]
        if p >= p_req:
            return [mpf(required), mpf(0)]
        w = mpf(p_req) - p_min
        x = (mpf(p) - p_min) / w
        return [required * x**e, e * required * x ** (e - 1) / w]


def pressure_demand_s(required: float, p_min: float, p_req: float, p: float, e: float) -> list:
    """Route S: exp and log forms, mpmath.diff inside the range."""
    with mpmath.workdps(100):
        if p <= p_min:
            return [mpf(0), mpf(0)]
        if p >= p_req:
            return [mpf(required), mpf(0)]

        def fn(x: mpf) -> mpf:
            return required * mpmath.exp(
                e * (mpmath.log(x - p_min) - mpmath.log(mpf(p_req) - p_min))
            )

        return [fn(mpf(p)), mpmath.diff(fn, mpf(p))]


# ---------------------------------------------------------------- tanks and patterns


def check_tank(t: list) -> None:
    """Check a tank [elevation, init, min, max, diameter] as Tank::check does."""
    elev, init, lo, hi, d = t
    finite("elevation", elev)
    non_negative("min_level", lo)
    finite("init_level", init)
    if init < lo:
        raise InvalidError(name="init_level")
    finite("max_level", hi)
    if hi < init:
        raise InvalidError(name="max_level")
    positive("diameter", d)


def tank_area(*t: float) -> mpf:
    """Route O: pi d^2 / 4."""
    check_tank(list(t))
    with mpmath.workdps(60):
        return area(mpf(t[4]))


def tank_area_s(*t: float) -> mpf:
    """Route S: the integral of the chord width over the diameter (mpmath.quad)."""
    with mpmath.workdps(100):
        rad = mpf(t[4]) / 2
        return mpmath.quad(lambda y: 2 * mpmath.sqrt(rad * rad - y * y), [-rad, 0, rad])


def tank_volume(*a: float) -> mpf:
    """Route O: A level; level in [min_level, max_level]."""
    check_tank(list(a[:5]))
    level = a[5]
    if not (math.isfinite(level) and a[2] <= level <= a[3]):
        raise InvalidError(name="level")
    with mpmath.workdps(60):
        return area(mpf(a[4])) * level


def tank_volume_s(*a: float) -> mpf:
    """Route S: the integral of the area over the level (mpmath.quad)."""
    with mpmath.workdps(100):
        return mpmath.quad(lambda _y: area(mpf(a[4])), [0, a[5]]) if a[5] > 0 else mpf(0)


def tank_step(*a: float) -> mpf:
    """Route O: level + inflow dt / A, clamped to [min_level, max_level]."""
    check_tank(list(a[:5]))
    level, inflow, dt = a[5:]
    if not (math.isfinite(level) and a[2] <= level <= a[3]):
        raise InvalidError(name="level")
    finite("inflow", inflow)
    positive("dt", dt)
    with mpmath.workdps(60):
        new = level + mpf(inflow) * dt / area(mpf(a[4]))
        return min(max(new, mpf(a[2])), mpf(a[3]))


def tank_step_s(*a: float) -> mpf:
    """Route S: by volumes: V' = A level + inflow dt, clamped in volume, then level."""
    with mpmath.workdps(100):
        ar = area(mpf(a[4]))
        v = ar * a[5] + mpf(a[6]) * a[7]
        v = min(max(v, ar * a[2]), ar * a[3])
        return v / ar


def pattern_factor(factors: list, step: float, time: float) -> mpf:
    """Route O: factors[floor(time / step) mod len]."""
    if not factors or not all(math.isfinite(f) and f >= 0 for f in factors):
        raise InvalidError(name="factors")
    positive("step", step)
    non_negative("time", time)
    with mpmath.workdps(60):
        i = int(mpmath.floor(mpf(time) / step))
        return mpf(factors[i % len(factors)])


def pattern_factor_s(factors: list, step: float, time: float) -> mpf:
    """Route S: walk the periods one at a time (exact rationals)."""
    t, s = Fraction(time), Fraction(step)
    period = s * len(factors)
    t -= period * (t // period)
    i = 0
    while t >= s:
        t -= s
        i += 1
    return mpf(factors[i])


# ---------------------------------------------------------------- the gradient method


def hw_loss_mp(q: mpf, pipe: dict) -> tuple:
    """Hazen-Williams [h, dh/dq] at the working precision."""
    d = mpf(pipe["d"])
    b = HW_K * pipe["c"] * area(d) * (d / 4) ** HW_R
    x = abs(q) / b
    h = pipe["l"] * x**HW_N
    return (sign(q) * h if q != 0 else mpf(0)), HW_N * pipe["l"] * x ** (HW_N - 1) / b


def pipe_loss_mp(q: mpf, pipe: dict) -> tuple:
    """Return the loss of a pipe: Hazen-Williams plus its minor loss."""
    h, g = hw_loss_mp(q, pipe)
    if pipe["k"] > 0:
        a = area(mpf(pipe["d"]))
        v = q / a
        h += pipe["k"] * v * abs(v) / (2 * GRAVITY)
        g += pipe["k"] * abs(v) / (GRAVITY * a)
    return h, g


def check_network(net: dict) -> None:
    """Check the input rules of Network::check (names junctions, fixed, pipes)."""
    if not all(math.isfinite(e) and math.isfinite(d) for e, d in net["junctions"]):
        raise InvalidError(name="junctions")
    if not net["fixed"] or not all(math.isfinite(h) for h in net["fixed"]):
        raise InvalidError(name="fixed")
    n = len(net["junctions"]) + len(net["fixed"])
    ok = bool(net["pipes"])
    for p in net["pipes"]:
        ok = ok and p["s"] < n and p["e"] < n and p["s"] != p["e"]
        ok = ok and all(math.isfinite(p[k]) and p[k] > 0 for k in ("l", "d", "c"))
        ok = ok and math.isfinite(p["k"]) and p["k"] >= 0
    if not ok:
        raise InvalidError(name="pipes")


def connected(net: dict) -> None:
    """Raise SingularError when a junction has no path through open pipes to a fixed node."""
    nj = len(net["junctions"])
    reach = set(range(nj, nj + len(net["fixed"])))
    grow = True
    while grow:
        grow = False
        for p in net["pipes"]:
            if p["open"] and (p["s"] in reach) != (p["e"] in reach):
                reach |= {p["s"], p["e"]}
                grow = True
    if any(j not in reach for j in range(nj)):
        raise SingularError


def gga(net: dict, tol: mpf) -> tuple:
    """Run the gradient method at the working precision; return (heads, flows)."""
    nj = len(net["junctions"])
    pipes = net["pipes"]
    fixed = [mpf(h) for h in net["fixed"]]
    q = [area(mpf(p["d"])) if p["open"] else mpf(0) for p in pipes]
    heads = [mpf(0)] * nj
    for _ in range(200):
        a = mpmath.zeros(nj, nj)
        f = mpmath.matrix([-mpf(d) for _, d in net["junctions"]])
        coef = []
        for k, p in enumerate(pipes):
            if not p["open"]:
                coef.append(None)
                continue
            h, g = pipe_loss_mp(q[k], p)
            pk = 1 / g
            c = q[k] - pk * h
            coef.append((pk, c))
            s, e = p["s"], p["e"]
            if s < nj:
                a[s, s] += pk
                f[s] -= c
            if e < nj:
                a[e, e] += pk
                f[e] += c
            if s < nj and e < nj:
                a[s, e] -= pk
                a[e, s] -= pk
            elif s >= nj and e < nj:
                f[e] += pk * fixed[s - nj]
            elif e >= nj and s < nj:
                f[s] += pk * fixed[e - nj]
        x = mpmath.lu_solve(a, f) if nj else []
        heads = [x[i] for i in range(nj)]
        node = heads + fixed
        new = [
            (coef[k][1] + coef[k][0] * (node[p["s"]] - node[p["e"]])) if p["open"] else mpf(0)
            for k, p in enumerate(pipes)
        ]
        change = sum(abs(a1 - b1) for a1, b1 in zip(new, q, strict=True))
        q = new
        if change <= tol * max(sum(abs(v) for v in q), mpf(10) ** -200):
            return heads, q
    msg = "oracle GGA did not converge"
    raise SystemExit(msg)


def gga_solve(net: dict) -> tuple:
    """Route O: the gradient method at 60 digits to a change of 1e-50."""
    check_network(net)
    connected(net)
    with mpmath.workdps(60):
        return gga(net, mpf(10) ** -50)


def flows_of_heads(net: dict, node: list) -> list:
    """Return the pipe flows of the head differences (the inverse loss, by findroot)."""
    out = []
    for p in net["pipes"]:
        if not p["open"]:
            out.append(mpf(0))
            continue
        dh = node[p["s"]] - node[p["e"]]
        if dh == 0:
            out.append(mpf(0))
            continue
        q0 = sign(dh) * (abs(dh) / hazen_williams_resistance_s(p["l"], p["d"], p["c"])) ** (
            1 / HW_N
        )
        out.append(mpmath.findroot(lambda x, p=p, dh=dh: pipe_loss_mp(x, p)[0] - dh, q0))
    return out


def gga_solve_s(net: dict, start: tuple) -> tuple:
    """Route S: node-head formulation, continuity solved by mpmath.findroot at 100 digits."""
    nj = len(net["junctions"])
    with mpmath.workdps(100):
        fixed = [mpf(h) for h in net["fixed"]]

        def residual(*h: mpf) -> list:
            node = list(h) + fixed
            q = flows_of_heads(net, node)
            res = [-mpf(d) for _, d in net["junctions"]]
            for k, p in enumerate(net["pipes"]):
                if p["s"] < nj:
                    res[p["s"]] -= q[k]
                if p["e"] < nj:
                    res[p["e"]] += q[k]
            return res

        x0 = [mpf(v) * (1 + mpf(10) ** -12) for v in start[0]]
        if nj == 1:
            sol = [mpmath.findroot(lambda h: residual(h)[0], x0[0], tol=mpf(10) ** -90)]
        elif nj:
            sol = mpmath.findroot(residual, x0, tol=mpf(10) ** -90)
            sol = [sol[i] for i in range(nj)]
        else:
            sol = []
        return sol, flows_of_heads(net, sol + fixed)


# ---------------------------------------------------------------- extended period


def eps_run(model: dict, solver: object = None) -> tuple:
    """Route O (solver gga_solve) or S: per step solve, then explicit Euler of the tanks.

    Returns (heads per step, flows per step, levels per step with the final level).
    """
    nj, nr = len(model["junctions"]), len(model["reservoirs"])
    levels = [mpf(t[1]) for t in model["tanks"]]
    out_h, out_q, out_l = [], [], [list(levels)]
    for s in range(model["steps"]):
        time = mpf(model["dt"]) * s
        idx = int(mpmath.floor(time / model["pattern_step"])) % len(model["pattern"])
        factor = model["pattern"][idx]
        net = {
            "junctions": [(e, mpf(d) * factor) for e, d in model["junctions"]],
            "fixed": list(model["reservoirs"])
            + [t[0] + lv for t, lv in zip(model["tanks"], levels, strict=True)],
            "pipes": model["pipes"],
        }
        if solver is None:
            with mpmath.workdps(60):
                heads, q = gga(net, mpf(10) ** -50)
        else:
            heads, q = solver(net)
        out_h.append(heads)
        out_q.append(q)
        new = []
        for i, t in enumerate(model["tanks"]):
            node = nj + nr + i
            inflow = sum(q[k] for k, p in enumerate(model["pipes"]) if p["e"] == node)
            inflow -= sum(q[k] for k, p in enumerate(model["pipes"]) if p["s"] == node)
            lv = levels[i] + inflow * model["dt"] / area(mpf(t[4]))
            new.append(min(max(lv, mpf(t[2])), mpf(t[3])))
        levels = new
        out_l.append(list(levels))
    return out_h, out_q, out_l


# ---------------------------------------------------------------- the input file reader

UNITS = ["CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD"]
HEADLOSS = ["H-W", "D-W", "C-M"]
KNOWN = {"TITLE", "JUNCTIONS", "RESERVOIRS", "TANKS", "PIPES", "OPTIONS", "END"}
MIN_FIELDS = {"JUNCTIONS": 2, "RESERVOIRS": 2, "TANKS": 6, "PIPES": 6}


def number(tok: str, line: int) -> float:
    """Return the finite decimal number of a field, else raise ParseError."""
    try:
        v = float(tok)
    except ValueError:
        raise ParseError(line) from None
    if not math.isfinite(v):
        raise ParseError(line)
    return v


def inp_lines(text: str) -> list:
    """(line number, section, tokens) of each data line; header and order errors raise."""
    out = []
    section = None
    for i, raw in enumerate(text.split("\n"), start=1):
        body = raw.removesuffix("\r").split(";", 1)[0].strip()
        if not body:
            continue
        if body.startswith("["):
            if "]" not in body:
                raise ParseError(i)
            section = body[1 : body.index("]")].strip().upper()
            if section == "END":
                break
            continue
        if section is None:
            raise ParseError(i)
        out.append((i, section, body.split()))
    return out


def inp_counts(text: str) -> list:
    """Route S of inp_counts: [junctions, reservoirs, tanks, pipes]."""
    lines = inp_lines(text)
    return [
        sum(1 for _, s, _ in lines if s == name)
        for name in ("JUNCTIONS", "RESERVOIRS", "TANKS", "PIPES")
    ]


def options(i: int, tok: list, model: dict) -> None:
    """One [OPTIONS] line."""
    key = tok[0].upper()
    if key not in {"UNITS", "HEADLOSS"}:
        return
    table = UNITS if key == "UNITS" else HEADLOSS
    if len(tok) < 2 or tok[1].upper() not in table:
        raise ParseError(i)
    model["units" if key == "UNITS" else "headloss"] = table.index(tok[1].upper())


def parse_inp(text: str) -> dict:
    """Route S of inp_read: an independent parser of the format subset of the inp module doc."""
    lines = inp_lines(text)
    model = {"junctions": [], "reservoirs": [], "tanks": [], "pipes": [], "units": 1, "headloss": 0}
    for i, sec, tok in lines:
        if sec in MIN_FIELDS and len(tok) < MIN_FIELDS[sec]:
            raise ParseError(i)
        if sec == "JUNCTIONS":
            demand = number(tok[2], i) if len(tok) > 2 else 0.0
            model["junctions"].append((tok[0], number(tok[1], i), demand))
        elif sec == "RESERVOIRS":
            model["reservoirs"].append((tok[0], number(tok[1], i)))
        elif sec == "TANKS":
            model["tanks"].append((tok[0], *(number(t, i) for t in tok[1:6])))
        elif sec == "OPTIONS":
            options(i, tok, model)
    ids = [j[0] for j in model["junctions"]] + [r[0] for r in model["reservoirs"]]
    ids += [t[0] for t in model["tanks"]]
    for i, sec, tok in lines:
        if sec == "PIPES":
            model["pipes"].append(pipe_row(i, tok, ids))
    return model


def pipe_row(i: int, tok: list, ids: list) -> tuple:
    """One [PIPES] line as a model tuple."""
    if tok[1] not in ids or tok[2] not in ids:
        raise ParseError(i)
    vals = [number(t, i) for t in tok[3:6]]
    minor = number(tok[6], i) if len(tok) > 6 else 0.0
    status = tok[7].upper() if len(tok) > 7 else "OPEN"
    if status not in {"OPEN", "CLOSED"}:
        raise ParseError(i)
    return (tok[0], ids.index(tok[1]), ids.index(tok[2]), *vals, minor, status == "OPEN")


def flow_unit_factor(code: int) -> mpf:
    """Route O: m^3/s per flow unit, from the exact definitions."""
    ft3 = Fraction(3048, 10000) ** 3
    usgal = Fraction(3785411784, 10**12)
    impgal = Fraction(454609, 10**8)
    day = 86400
    table = [
        ft3,
        usgal / 60,
        usgal * 10**6 / day,
        impgal * 10**6 / day,
        43560 * ft3 / day,
        Fraction(1, 1000),
        Fraction(1, 60000),
        Fraction(1000, day),
        Fraction(1, 3600),
        Fraction(1, day),
    ]
    with mpmath.workdps(60):
        v = table[code]
        return mpf(v.numerator) / v.denominator


def flow_unit_factor_s(code: int) -> mpf:
    """Route S: the same units from other definitions (231 cubic inches, 12 inches a foot)."""
    inch3 = Fraction(254, 10000) ** 3
    ft3 = inch3 * 12**3
    usgal = 231 * inch3
    impgal = Fraction(454609, 10**5) / 1000
    day = 24 * 3600
    table = [ft3, usgal / 60, usgal * 10**6 / day, impgal * 10**6 / day, 43560 * ft3 / day]
    table += [Fraction(1, 10**3), Fraction(1, 10**3) / 60, Fraction(10**6, 10**3) / day]
    table += [Fraction(1, 60 * 60), Fraction(1, day)]
    with mpmath.workdps(100):
        v = table[code]
        return mpf(v.numerator) / v.denominator
