"""Writes tests/data/uncertain_reference.tsv: derivatives for the uncertain forms.

Run from the repository root:
  python3 tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
Needs mpmath (50 digits). It uses the formulas of spec/ only (headloss.yaml, manning.yaml,
demand.yaml) and shares no code with the crate. Each row: function, output index, the inputs and
the partial derivatives of that output by each input, as comma lists of 30 digits. The points
come from a fixed rule (a linear congruence), so the file is the same at each run.
"""

from collections.abc import Callable, Sequence

from mpmath import diff, fabs, mp, mpf, nstr, pi, power

mp.dps = 50
N_EXP = 1 / mpf("0.54")
K_SI = mpf("0.849")
Formula = Callable[..., "mpf"]


def hw_base(d: mpf, c: mpf) -> mpf:
    """Give B = K C (pi d^2 / 4) (d / 4)^0.63 of headloss.yaml."""
    return K_SI * c * (pi * d * d / 4) * power(d / 4, mpf("0.63"))


def hw_resistance(length: mpf, d: mpf, c: mpf) -> mpf:
    """Give the resistance L / B^n."""
    return length / power(hw_base(d, c), N_EXP)


def hw_head(q: mpf, length: mpf, d: mpf, c: mpf) -> mpf:
    """Give the head loss L (|q| / B)^n sign(q)."""
    h = length * power(fabs(q) / hw_base(d, c), N_EXP)
    return -h if q < 0 else h


def hw_slope(q: mpf, length: mpf, d: mpf, c: mpf) -> mpf:
    """Give dh/dq = n L (|q| / B)^(n - 1) / B."""
    b = hw_base(d, c)
    return N_EXP * length * power(fabs(q) / b, N_EXP - 1) / b


def manning_area(d: mpf) -> mpf:
    """Give A R^(2/3) of manning.yaml, with R = d / 4."""
    return (pi * d * d / 4) * power(d / 4, mpf(2) / 3)


def manning_head(q: mpf, length: mpf, d: mpf, n: mpf) -> mpf:
    """Give the head loss L n^2 q |q| / (A^2 R^(4/3))."""
    v = n * q / manning_area(d)
    return length * v * fabs(v)


def manning_slope(q: mpf, length: mpf, d: mpf, n: mpf) -> mpf:
    """Give dh/dq = 2 L n^2 |q| / (A^2 R^(4/3))."""
    return 2 * length * n * fabs(n * q / manning_area(d)) / manning_area(d)


def emitter_flow(coef: mpf, g: mpf, p: mpf) -> mpf:
    """Give C p^g for p > 0."""
    return coef * power(p, g)


def emitter_slope(coef: mpf, g: mpf, p: mpf) -> mpf:
    """Give g C p^(g - 1) for p > 0."""
    return g * coef * power(p, g - 1)


# name, outputs, ranges of each input as (low, high); the ranges follow range_note of the specs.
CASES: list[tuple[str, list[Formula], list[tuple[str, str]]]] = [
    (
        "hazen_williams_resistance",
        [hw_resistance],
        [("50", "5000"), ("0.05", "1.5"), ("60", "150")],
    ),
    (
        "hazen_williams_loss",
        [hw_head, hw_slope],
        [("-2", "2"), ("50", "5000"), ("0.05", "1.5"), ("60", "150")],
    ),
    (
        "manning_loss",
        [manning_head, manning_slope],
        [("-2", "2"), ("50", "5000"), ("0.05", "1.5"), ("0.008", "0.04")],
    ),
    ("emitter_flow", [emitter_flow, emitter_slope], [("0.1", "5"), ("0.5", "2"), ("1", "80")]),
]
POINTS = 12


def point(ranges: Sequence[tuple[str, str]], index: int) -> list[mpf]:
    """Return the point `index`: each input from a linear congruence between its two limits."""
    out = []
    for j, (lo, hi) in enumerate(ranges):
        u = mpf((index * 7919 + j * 104729 + 13) % 1009 + 1) / 1011
        out.append(mpf(lo) + (mpf(hi) - mpf(lo)) * u)
    return out


def main() -> None:
    """Print the rows."""
    print("# function\toutput\tinputs\tderivatives (mpmath, 50 digits, shown with 30)")
    for name, formulas, ranges in CASES:
        for k, f in enumerate(formulas):
            for index in range(POINTS):
                x = point(ranges, index)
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
