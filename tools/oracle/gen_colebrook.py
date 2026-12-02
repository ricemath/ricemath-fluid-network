"""Write tests/data/colebrook.tsv and colebrook_f32.tsv (the Colebrook-White friction factor).

Run from the repository root:
nice -n 10 <oracle python> -I tools/oracle/gen_colebrook.py --date YYYY-MM-DD.
Route O: mpmath.findroot at 60 digits, the slope by mpmath.diff. Route X: fluids Colebrook in
float64 for entry 0, kept within 1e-9 of the scale. The factor k comes from a float mirror of the
Newton method of the crate. formulas.py and mirror.py are read only.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys

fluids = importlib.import_module("fluids")
mpmath = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
mi = importlib.import_module("mirror")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA = ROOT / "tests" / "data"
TYPES = {"f64": (np.float64, 2.0**-52), "f32": (np.float32, 2.0**-23)}
K_MIN = 16
X_REL = 1e-9
NAME = "colebrook_friction_factor"
REYNOLDS = [4000.0, 1e5, 1e8]
ROUGHNESS = [0.0, 1e-4, 0.05]
BAD = [
    (3999.0, 1e-4, "re"),
    (math.nan, 1e-4, "re"),
    (math.inf, 1e-4, "re"),
    (1e5, -1e-9, "rel_roughness"),
    (1e5, 1.5, "rel_roughness"),
    (1e5, math.nan, "rel_roughness"),
]


def f_of(r: mpmath.mpf, rel: float) -> mpmath.mpf:
    """Return f at 60 digits for Reynolds number r."""
    a, b = mpmath.mpf(rel) / mpmath.mpf("3.7"), mpmath.mpf("2.51")
    y = mpmath.findroot(
        lambda y: y + 2 * mpmath.log10(a + b / r * y),
        mpmath.mpf(7),
        tol=mpmath.mpf(10) ** -55,
    )
    return 1 / y**2


def mirror(f: type, re: object, rel: object) -> list:
    """Return [f, df/dRe] of the float Newton method of the crate."""
    ac, bc = rel / f(3.7), f(2.51) / re
    a = f(2) / f(math.log(10))
    y = f(1) / np.sqrt(mi.turbulent(f, re, rel)[0])
    for _ in range(30):
        w = ac + bc * y
        step = (y + a * np.log(w)) / (f(1) + a * bc / w)
        y = y - step
        if abs(step) <= f(8) * f(np.finfo(f).eps) * abs(y):
            break
    w = ac + bc * y
    return [f(1) / (y * y), -(f(2) * a * bc) / (y * y * re * (w + a * bc))]


def build(tname: str) -> list[str]:
    """Return the data rows of one type."""
    f, eps = TYPES[tname]
    tiny = float(np.finfo(f).tiny)
    rows = []
    for rel in ROUGHNESS:
        for re in REYNOLDS:
            a = [float(f(re)), float(f(rel))]
            with mpmath.workdps(60):
                r0 = mpmath.mpf(a[0])
                of = [
                    float(f_of(r0, a[1])),
                    float(mpmath.diff(lambda r, rl=a[1]: f_of(r, rl), r0)),
                ]
            sc = [abs(v) for v in of]
            m = mirror(f, f(a[0]), f(a[1]))
            units = [
                abs(float(mv) - ov) / (eps * s + tiny)
                for mv, ov, s in zip(m, of, sc, strict=True)
            ]
            k = max(K_MIN, 2 ** math.ceil(math.log2(4 * max(*units, 1.0))))
            xv = float(fluids.friction.Colebrook(a[0], a[1]))
            for i in range(2):
                x = xv if i == 0 and abs(xv - of[0]) <= X_REL * sc[0] + tiny else None
                xs = repr(x) if x is not None else "-"
                mono = "down" if i == 0 else "up"
                args = ",".join(repr(v) for v in (float(i), *a))
                group = f"colebrook({a[1]!r}):{i}"
                rows.append(
                    f"{NAME}\t{args}\t-\t{of[i]!r}\t{sc[i]!r}\t{k}\t{xs}\t{mono}\t{group}"
                )
    for re, rel, name in BAD:
        args = ",".join(repr(v) for v in (0.0, float(f(re)), float(f(rel))))
        rows.append(f"{NAME}\t{args}\tInvalidInput:{name}\t-\t-\t-\t-\t-\t-")
    return rows


def header(tname: str, date: str, rows: list[str]) -> list[str]:
    """Return the comment lines of a data file."""
    tn = "float64" if tname == "f64" else "float32"
    ks = max(int(r.split("\t")[5]) for r in rows if r.split("\t")[2] == "-")
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; fluids {fluids.__version__}"
    )
    return [
        f"# generator: tools/oracle/gen_colebrook.py {VERSION}; date {date}; {versions}",
        (
            f"# type: {tn}; args: entry (0 = f, 1 = df/dRe), re, rel_roughness, "
            "exact values of the type"
        ),
        (
            "# route O: o = mpmath.findroot at 60 digits of the Colebrook-White law, slope by "
            "mpmath.diff, rounded to f64"
        ),
        (
            "# bound: |y - o| <= k * (eps * scale + tiny); eps = 2^-52 (f64) or 2^-23 (f32); "
            "tiny = the smallest normal value of the type; scale = |o|"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of a float mirror "
            "of the Newton method over the two entries of one call, at least 16"
        ),
        (
            "# route X: x = fluids.friction.Colebrook in float64 for entry 0, where it is within "
            "1e-9 * scale of o; check |y - x| <= bound + |x - o|; the slope has no x"
        ),
        (
            "# route P: mono down (f) or up (df/dRe, negative and rising to 0) over re in one "
            "group; no step against the direction larger than 2 * bound"
        ),
        "# error: InvalidInput:<argument name>",
        f"# k by function: {NAME} {ks}",
        "function\targs\terror\to\tscale\tk\tx\tmono\tgroup",
    ]


def main() -> int:
    """Write both data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    DATA.mkdir(exist_ok=True)
    for tname, file in (("f64", "colebrook.tsv"), ("f32", "colebrook_f32.tsv")):
        rows = build(tname)
        text = "\n".join([*header(tname, date, rows), *rows]) + "\n"
        (DATA / file).write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
