"""Writes tests/data/pump_uncertain_reference.tsv: derivatives for pump_gain and pump_flow_at_head.

Run from the repository root:
  python3 tools/oracle/pump_uncertain_reference.py > tests/data/pump_uncertain_reference.tsv
Needs mpmath (50 digits). It uses the power-law curve h = s^2 h0 - r s^(2-c) q^c of the pump
spec only and shares no code with the crate. Inputs are [h0, r, c, speed, q or head]. Each row:
function, output index, the inputs and the partial derivatives of that output by each input,
as comma lists of 30 digits. The slope output is differentiated from the value formula by
mpmath, so no hand-written derivative enters the reference. The points come from a fixed rule.
"""

from collections.abc import Callable, Sequence

from mpmath import diff, mp, mpf, nstr, power

mp.dps = 50
Formula = Callable[..., "mpf"]


def gain_head(h0: mpf, r: mpf, c: mpf, s: mpf, q: mpf) -> mpf:
    """Give the head gain s^2 h0 - r s^(2-c) q^c."""
    return s * s * h0 - r * power(s, 2 - c) * power(q, c)


def gain_slope(h0: mpf, r: mpf, c: mpf, s: mpf, q: mpf) -> mpf:
    """Give d(head gain)/dq by differentiation of the value formula."""
    return diff(lambda z: gain_head(h0, r, c, s, z), q)


def inverse_flow(h0: mpf, r: mpf, c: mpf, s: mpf, head: mpf) -> mpf:
    """Give the flow at a head: ((s^2 h0 - head) / (r s^(2-c)))^(1/c)."""
    return power((s * s * h0 - head) / (r * power(s, 2 - c)), 1 / c)


def inverse_slope(h0: mpf, r: mpf, c: mpf, s: mpf, head: mpf) -> mpf:
    """Give dq/dhead by differentiation of the value formula."""
    return diff(lambda z: inverse_flow(h0, r, c, s, z), head)


# name, outputs, ranges of each input as (low, high). The head of the inverse is a fraction of
# the shutoff head (the last range is a fraction, scaled below).
CASES: list[tuple[str, list[Formula], list[tuple[str, str]]]] = [
    (
        "pump_gain",
        [gain_head, gain_slope],
        [("20", "80"), ("100", "2000"), ("1.2", "2.5"), ("0.6", "1.3"), ("0.01", "0.2")],
    ),
    (
        "pump_flow_at_head",
        [inverse_flow, inverse_slope],
        [("20", "80"), ("100", "2000"), ("1.2", "2.5"), ("0.6", "1.3"), ("0.05", "0.9")],
    ),
]
POINTS = 12


def point(name: str, ranges: Sequence[tuple[str, str]], index: int) -> list[mpf]:
    """Return the point `index`: each input from a linear congruence between its two limits."""
    out = []
    for j, (lo, hi) in enumerate(ranges):
        u = mpf((index * 7919 + j * 104729 + 13) % 1009 + 1) / 1011
        out.append(mpf(lo) + (mpf(hi) - mpf(lo)) * u)
    if name == "pump_flow_at_head":
        out[4] = out[4] * out[3] * out[3] * out[0]
    return out


def main() -> None:
    """Print the rows."""
    print("# function\toutput\tinputs\tderivatives (mpmath, 50 digits, shown with 30)")
    for name, formulas, ranges in CASES:
        for k, f in enumerate(formulas):
            for index in range(POINTS):
                x = point(name, ranges, index)
                grad = []
                for i in range(len(x)):
                    order = tuple(1 if j == i else 0 for j in range(len(x)))
                    grad.append(diff(f, tuple(x), order))
                cols = [
                    name,
                    str(k),
                    ",".join(nstr(v, 30) for v in x),
                    ",".join(nstr(g, 30) for g in grad),
                ]
                print("\t".join(cols))


main()
