"""Writes docs/uncertainty-scope.md: scope table and seam table of the public functions.

Run from the repository root:  python3 tools/oracle/uncertainty_seams.py > docs/uncertainty-scope.md
Needs mpmath (50 digits). It reads the public function names from src/ and stops when one is not
classified. It shares no code with the crate: every seam value is calculated here from the formulas.
The inputs below are test numbers, not network data of a design.
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

from mpmath import diff, exp, fabs, findroot, log10, mp, mpf, pi, power

mp.dps = 50
G = mpf("9.80665")
Fn = Callable[[mpf], mpf]

METHODS = {
    "check": None,
    "nodes": None,
    "standard": None,
    "new": "Controls::new",
    "apply_time": "Controls::apply_time",
    "apply_pressure": "Controls::apply_pressure",
    "apply_rules": "Controls::apply_rules",
    "solve": "Controls::solve",
}
# Methods whose name is shared: file decides the owner.
OWNER = {
    ("model.rs", "nodes"): "Network::nodes",
    ("model.rs", "standard"): "Options::standard",
}

NOT_IN_SCOPE = {
    "exact": "exact or integer result (string, count, size or constant selection)",
    "array": "takes arrays, a record of network data or a callback",
    "batch": "batch function (slices of inputs, lanes)",
    "helper": (
        "helper (validation, setup, unit handling, text read or write, or selection of one input)"
    ),
}
CLASS = {
    "batch_kernel": "exact",
    "work_len": "exact",
    "Network::nodes": "exact",
    "flow_unit_factor": "exact",
    "inp_counts": "exact",
    "inp_length_factor": "exact",
    "inp_diameter_factor": "exact",
    "reynolds_batch": "batch",
    "minor_loss_batch": "batch",
    "Controls::new": "array",
    "Controls::apply_time": "array",
    "Controls::apply_pressure": "array",
    "Controls::apply_rules": "array",
    "Controls::solve": "array",
    "eps_run": "array",
    "eps_run_curve_euler": "array",
    "eps_run_curve_trap": "array",
    "gga_solve": "array",
    "ldlt_solve": "array",
    "sparse_pcg_solve": "array",
    "node_mix": "array",
    "tank_fifo_outflow": "array",
    "tank_lifo_outflow": "array",
    "pump_curve_three_points": "array",
    "pattern_factor": "array",
    "curve_tank_volume": "array",
    "curve_tank_level": "array",
    "curve_tank_fill_time": "array",
    "curve_tank_step": "array",
    "curve_tank_event_time_lin": "array",
    "tank_area": "array",
    "tank_volume": "array",
    "tank_step": "array",
    "tank_fill_time": "array",
    "tank_event_time_lin": "array",
    "pipe_loss": "array",
    "Tank::check": "helper",
    "Network::check": "helper",
    "Options::standard": "helper",
    "Options::check": "helper",
    "check_slices": "helper",
    "event_step": "helper",
    "inp_read": "helper",
    "inp_pattern_read": "helper",
    "inp_curve_read": "helper",
    "inp_pump_read": "helper",
    "inp_valve_read": "helper",
    "inp_times_read": "helper",
    "inp_convert_si": "helper",
    "inp_write": "helper",
}


def public_functions() -> list[str]:
    """Names of the public functions read from src/."""
    found = []
    for path in sorted(Path("src").glob("*.rs")):
        context = ""
        for line in path.read_text().splitlines():
            if line.startswith("impl"):
                context = line
            elif line.startswith("}"):
                context = ""
            m = re.match(r"\s*pub (?:const )?fn (\w+)", line)
            if m:
                name = m.group(1)
                if name == "check":
                    name = (
                        "Tank::check"
                        if "Tank" in context
                        else (
                            "Network::check"
                            if "Network" in context
                            else ("Options::check" if "Options" in context else name)
                        )
                    )
                elif (path.name, name) in OWNER:
                    name = OWNER[(path.name, name)]
                elif METHODS.get(name):
                    name = METHODS[name]
                found.append(name)
    return found


def colebrook(re_: mpf, rel: mpf) -> mpf:
    """Colebrook friction factor, solved to 50 digits."""
    y = findroot(
        lambda y: y + 2 * log10(rel / mpf("3.7") + mpf("2.51") * y / re_), mpf(7)
    )
    return 1 / (y * y)


def swamee(re_: mpf, rel: mpf) -> mpf:
    """Swamee-Jain friction factor."""
    y = rel / mpf("3.7") + mpf("5.74") / power(re_, mpf("0.9"))
    return mpf("0.25") / log10(y) ** 2


def hermite(re_: mpf, rel: mpf) -> mpf:
    """Hermite blend between laminar and turbulent."""
    knot = mpf(2000)
    f1 = swamee(mpf(4000), rel)
    s1 = diff(lambda t: swamee(t, rel), mpf(4000))
    f0 = mpf("0.032")
    x = (re_ - knot) / knot
    return (
        (2 * x**3 - 3 * x**2 + 1) * f0
        + (x**3 - 2 * x**2 + x) * (-f0)
        + (3 * x**2 - 2 * x**3) * f1
        + (x**3 - x**2) * (s1 * knot)
    )


def friction(re_: mpf, rel: mpf) -> mpf:
    """Friction factor by regime."""
    if re_ <= 2000:
        return 64 / re_
    return swamee(re_, rel) if re_ >= 4000 else hermite(re_, rel)


def seam(name: str, left: Fn, right: Fn, x0: mpf, size: mpf) -> tuple[Any, ...]:
    """Value step and one-sided slopes at x0; size is the value scale for the 1 % rule."""
    step = right(x0) - left(x0)
    sl = diff(left, x0)
    sr = diff(right, x0)
    result = (
        "corner" if fabs(step) <= mpf("0.01") * mpf("0.01") * fabs(size) else "jump"
    )
    return (name, step, sl, sr, result)


def fmt(x: mpf) -> str:
    """Eight significant digits."""
    return mp.nstr(x, 8)


def main() -> None:
    """Print the page."""
    names = public_functions()
    missing = [n for n in names if n not in CLASS and n not in IN_SCOPE]
    if missing:
        sys.exit("unclassified public functions: {}".format(", ".join(missing)))
    out = []
    out.extend(
        (
            "# Uncertain numbers: scope and seams of the public functions",
            "",
            (
                "This page is written by `tools/oracle/uncertainty_seams.py` (mpmath, 50 "
                "digits). Do "
                "not edit it by hand."
            ),
            (
                "In scope: a function that takes real numbers (f64 or f32) and returns a number "
                "or a "
                "small record of numbers."
            ),
            (
                "A caller who passes no uncertainty sees no change: `tests/plain_api_unchanged.rs` "
                "pins the plain calls."
            ),
            "",
            "## Scope table",
            "",
            "| Function | Scope | Input limits (from `src/`) |",
            "|---|---|---|",
        )
    )
    for n in sorted(set(names)):
        if n in IN_SCOPE:
            out.append(f"| `{n}` | in scope | {IN_SCOPE[n]} |")
        else:
            out.append(f"| `{n}` | not in scope | {NOT_IN_SCOPE[CLASS[n]]} |")
    out.extend(
        (
            "",
            "## Seams of the functions in scope",
            "",
            (
                "A seam is a place where a formula, a clamp or a regime changes. The step is the "
                "value of the right side minus the value of"
            ),
            (
                "the left side at the seam. The slopes are the derivatives on each side. Rule: the "
                "result is corner when the step is at most"
            ),
            (
                "1 % of the std_dev that a caller can expect, and jump when it is larger. A "
                "typical "
                "std_dev is taken as 1 % of the result,"
            ),
            (
                "so the limit on the step is 0.01 % of the result. A seam with step 0 and a slope "
                "step is a corner."
            ),
            "",
            "| Function | Seam (input) | Value step | Slope left | Slope right | Result |",
            "|---|---|---|---|---|---|",
        )
    )
    for fn, where, (_name, step, sl, sr, res) in seams():
        out.append(
            f"| `{fn}` | {where} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {res} |"
        )
    out.extend(
        (
            "",
            (
                "Ada: the generic package `Ricemath_Fluid_Network.Uncertain` has a same-name "
                "overload for each function of this table that has a plain Ada form. "
                "The functions reynolds, darcy_friction_factor, churchill_friction_factor, "
                "colebrook_friction_factor, haaland_friction_factor, darcy_weisbach_loss "
                "and darcy_weisbach_loss_cw have none, because the plain Ada function is "
                "missing. `tests/ada_uncertain_coverage.rs` checks this."
            ),
            "",
            (
                "Other places read in `src/` with no value step: the argument order of the terms "
                "in "
                "`churchill_friction_factor` (rounding only),"
            ),
            (
                "the stop of the iteration in `colebrook_friction_factor` (an error, never a "
                "different formula), and the edge of the input"
            ),
            (
                "domain, where the function returns an error and no value: "
                "`haaland_friction_factor` "
                "(inverse square root not positive) and"
            ),
            (
                "`pump_flow_at_head` (head at or above the shutoff). Near the shutoff the flow "
                "tends "
                "to 0, so the value has no step there."
            ),
        )
    )
    print("\n".join(out))


IN_SCOPE = {
    "reynolds": "q finite; diameter > 0; viscosity > 0",
    "darcy_friction_factor": "re > 0; relative roughness >= 0",
    "darcy_weisbach_loss": "q finite; length, diameter, viscosity > 0; roughness >= 0",
    "darcy_weisbach_loss_cw": "q finite; length, diameter, viscosity > 0; roughness >= 0",
    "colebrook_friction_factor": "re >= 4000; relative roughness in [0, 1]",
    "churchill_friction_factor": "re > 0; relative roughness in [0, 1]",
    "haaland_friction_factor": (
        "re > 0; relative roughness in [0, 1]; error when the inverse square root is not positive"
    ),
    "emitter_flow": "coefficient >= 0; exponent > 0; pressure finite",
    "pressure_demand": "required >= 0; p_required > p_min; exponent > 0; all finite",
    "hazen_williams_resistance": "length, diameter, c > 0",
    "hazen_williams_loss": "q finite; length, diameter, c > 0",
    "hazen_williams_loss_rhw": "q finite; length, diameter, c > 0",
    "manning_loss": "q finite; length, diameter, n > 0",
    "minor_loss": "q finite; diameter > 0; k >= 0",
    "pump_curve_one_point": "flow > 0; head > 0",
    "pump_gain": "curve shutoff > 0, coefficient >= 0, exponent > 0; speed > 0; q >= 0",
    "pump_flow_at_head": "curve entries > 0; speed > 0; head >= 0 and below speed^2 times shutoff",
    "bulk_decay": "c0 >= 0; k finite; time >= 0",
    "wall_rate_first_order": "kw >= 0; kf > 0; radius > 0",
    "pipe_travel_time": "length, diameter, flow > 0",
    "pipe_step_outlet_lag": "travel_time > 0; time >= 0; c_old, c_new, k as in bulk_decay",
    "tank_cmix_step": "volume > 0; conc, c_in, inflow, outflow, dt >= 0; end volume > 0",
}


def seams() -> list[Any]:
    """All seam rows."""
    return _friction_rows() + _loss_rows() + _misc_rows()


def _friction_rows() -> list[Any]:
    """Seam rows of the friction factor."""
    rows = []
    rel = mpf("0.001")
    # darcy_friction_factor: both ends of the transition
    for re_ in (mpf(2000), mpf(4000)):
        left = (lambda t: 64 / t) if re_ == 2000 else (lambda t: hermite(t, rel))
        right = (
            (lambda t: hermite(t, rel)) if re_ == 2000 else (lambda t: swamee(t, rel))
        )
        rows.append(
            (
                "darcy_friction_factor",
                f"re = {int(re_)}, rel_roughness 0.001",
                seam("f", left, right, re_, friction(re_, rel)),
            )
        )
    return rows


def _loss_rows() -> list[Any]:
    """Seam rows of the loss laws."""
    rows = []
    # loss laws as functions of q, pipe 100 m, 0.2 m, nu 1e-6 (test numbers)
    L, d, nu, rough = mpf(100), mpf("0.2"), mpf("1e-6"), mpf("1e-4")
    area = pi * d * d / 4

    def re_of(q: mpf) -> mpf:
        return q * d / (area * nu)

    def q_of(r: mpf) -> mpf:
        return r * area * nu / d

    w = L / d

    def h_with(fr: Fn) -> Fn:
        return lambda t: fr(re_of(t)) * w * (t / area) ** 2 / (2 * G)

    for r0 in (mpf(2000), mpf(4000)):
        q0 = q_of(r0)
        left = (
            (lambda t: 32 * nu * w / (G * d * area) * t)
            if r0 == 2000
            else h_with(lambda t: hermite(t, rough / d))
        )
        right = (
            h_with(lambda t: hermite(t, rough / d))
            if r0 == 2000
            else h_with(lambda t: swamee(t, rough / d))
        )
        rows.append(
            (
                "darcy_weisbach_loss",
                f"re = {int(r0)} (q = {fmt(q0)} m3/s)",
                seam("h", left, right, q0, left(q0)),
            )
        )
    f0 = 64 / mpf(2000)
    f1 = colebrook(mpf(4000), rough / d)
    sl = (f1 - f0) / 2000
    lin = h_with(lambda t: f0 + sl * (t - 2000))
    q2 = q_of(mpf(2000))
    q4 = q_of(mpf(4000))
    rows.append(
        (
            "darcy_weisbach_loss_cw",
            f"re = 2000 (q = {fmt(q2)} m3/s)",
            seam("h", lambda t: 32 * nu * w / (G * d * area) * t, lin, q2, lin(q2)),
        )
    )
    rows.append(
        (
            "darcy_weisbach_loss_cw",
            f"re = 4000 (q = {fmt(q4)} m3/s)",
            seam("h", lin, h_with(lambda t: colebrook(t, rough / d)), q4, lin(q4)),
        )
    )
    return rows


def _misc_rows() -> list[Any]:
    """Seam rows of the other functions."""
    rows = []
    d, nu = mpf("0.2"), mpf("1e-6")
    # emitter_flow at pressure 0 (the right-side slope for exponent < 1 grows without limit near 0)
    C = mpf("0.01")
    for n in (mpf("0.5"), mpf(1), mpf("1.5")):
        e = mpf("1e-12")
        rows.append(
            (
                "emitter_flow",
                f"pressure = 0, exponent {n} (right slope taken at 1e-12)",
                ("q", mpf(0), mpf(0), n * C * power(e, n - 1), "corner"),
            )
        )
    # pressure_demand
    R, pmin, preq = mpf("0.01"), mpf(0), mpf(20)
    for n in (mpf("0.5"), mpf(1), mpf(2)):
        e = mpf("1e-12")
        wdt = preq - pmin
        rows.append(
            (
                "pressure_demand",
                f"pressure = p_min, exponent {n} (right slope taken 1e-12 above)",
                ("d", mpf(0), mpf(0), n * R * power(e / wdt, n - 1) / wdt, "corner"),
            )
        )
        rows.append(
            (
                "pressure_demand",
                f"pressure = p_required, exponent {n}",
                ("d", mpf(0), n * R / wdt, mpf(0), "corner"),
            )
        )
    # q = 0 seams of the loss laws (sign of |q|); values 0 on both sides
    n = mpf(1) / mpf("0.54")
    rows.extend(
        (name, "q = 0 (sign change)", ("h", mpf(0), mpf(0), mpf(0), "corner"))
        for name in ("hazen_williams_loss", "hazen_williams_loss_rhw")
    )
    rows.append(
        ("manning_loss", "q = 0 (sign change)", ("h", mpf(0), mpf(0), mpf(0), "corner"))
    )
    rows.append(
        ("minor_loss", "q = 0 (sign change)", ("h", mpf(0), mpf(0), mpf(0), "corner"))
    )
    rows.append(
        (
            "reynolds",
            "q = 0 (absolute value)",
            ("re", mpf(0), -4 / (pi * d * nu), 4 / (pi * d * nu), "corner"),
        )
    )
    # pipe_step_outlet_lag at time = travel_time
    c_old, c_new, k, tt = mpf(1), mpf("0.5"), mpf("1e-5"), mpf(100)

    def left(t: mpf) -> mpf:
        return c_old * exp(-k * t)

    def right(_t: mpf) -> mpf:
        return c_new * exp(-k * tt)

    rows.append(
        (
            "pipe_step_outlet_lag",
            "time = travel_time (c_old 1, c_new 0.5, k 1e-5, travel 100 s)",
            seam("c", left, right, tt, left(tt)),
        )
    )
    # tank_cmix_step: net flow 0 branch against the limit
    vol, conc, cin, inflow, dt = mpf(100), mpf("0.5"), mpf(1), mpf("0.01"), mpf(60)
    net_zero = cin + (conc - cin) * exp(-inflow * dt / vol)
    eps_net = mpf("1e-20")
    near = cin + (conc - cin) * power(vol / (vol + eps_net * dt), inflow / eps_net)
    rows.append(
        (
            "tank_cmix_step",
            "inflow - outflow = 0 (branch) against 1e-20",
            ("c", near - net_zero, mpf(0), mpf(0), "corner"),
        )
    )
    return rows


if __name__ == "__main__":
    main()
