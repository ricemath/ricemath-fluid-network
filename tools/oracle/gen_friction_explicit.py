"""Generate explicit friction data with independent O, X and float mirror routes."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
fluids = importlib.import_module("fluids")
scipy = importlib.import_module("scipy")
NAMES = ["churchill_friction_factor", "haaland_friction_factor"]
RE = [1.0, 500.0, 2000.0, 3000.0, 1e4, 1e6, 1e8]
REL = [0.0, 1e-4, 0.05]
GRID_RE = [1e4, 3e4, 1e5, 1e6, 1e7, 1e8]
GRID_REL = [1e-6, 1e-5, 1e-4, 1e-3, 1e-2]
DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def oracle(name: str, re: float, rel: float) -> float:
    """Evaluate the defining forms at 60 decimal digits, rounded to f64."""
    with mp.workdps(60):
        r, e = mp.mpf(re), mp.mpf(rel)
        if name == NAMES[1]:
            return float(1 / (-mp.mpf("1.8") * mp.log10((e / mp.mpf("3.7")) **
                         mp.mpf("1.11") + mp.mpf("6.9") / r)) ** 2)
        a = (mp.mpf("2.457") * mp.log(1 / ((7 / r) ** mp.mpf("0.9") +
             mp.mpf("0.27") * e))) ** 16
        b = (37530 / r) ** 16
        return float(8 * ((8 / r) ** 12 + (a + b) ** -mp.mpf("1.5")) ** (mp.mpf(1) / 12))


def mirror(name: str, f: type, re: float, rel: float) -> float:
    """Mirror the stated method in the requested floating point type."""
    r, e = f(re), f(rel)
    if name == NAMES[1]:
        t = -f(1.8) * np.log10((e / f(3.7)) ** f(1.11) + f(6.9) / r)
        return float(f(1) / (t * t))
    a = abs(f(2.457) * np.log(f(1) / ((f(7) / r) ** f(0.9) + f(0.27) * e)))
    b = f(37530) / r
    m, s = max(a, b), min(a, b)
    v = -f(24) * np.log(m) - f(1.5) * np.log1p((s / m) ** f(16))
    u = f(12) * (np.log(f(8)) - np.log(r))
    hi, lo = max(u, v), min(u, v)
    return float(f(8) * np.exp((hi + np.log1p(np.exp(lo - hi))) / f(12)))


def gap_bound() -> float:
    """Measure both laws against the implicit Colebrook equation at 60 digits."""
    worst = 0.0
    with mp.workdps(60):
        for re in GRID_RE:
            for rel in GRID_REL:
                y = mp.findroot(lambda y, r=re, e=rel: y + 2 * mp.log10(
                    mp.mpf(e) / mp.mpf("3.7") + mp.mpf("2.51") * y / r), 7)
                c = float(1 / y**2)
                worst = max(worst, *(abs(oracle(n, re, rel) - c) / c for n in NAMES))
    return 1.25 * worst


def rows(f: type) -> list[str]:
    """Build exact-type inputs, measured bounds, independent X values, and errors."""
    result = []
    eps, tiny = float(np.finfo(f).eps), float(np.finfo(f).tiny)
    for name in NAMES:
        xfun = fluids.friction.Churchill_1977 if name == NAMES[0] else fluids.friction.Haaland
        for rel in REL:
            for re in RE:
                if name == NAMES[1] and re < 1e4:
                    continue
                r, e = float(f(re)), float(f(rel))
                o, x = oracle(name, r, e), float(xfun(r, e))
                if abs(x - o) > 1e-12 * abs(o):
                    msg = f"route X disagreement: {name} {r} {e} {o} {x}"
                    raise ValueError(msg)
                units = abs(mirror(name, f, r, e) - o) / (eps * abs(o) + tiny)
                k = max(16, 2 ** math.ceil(math.log2(max(1.0, 4 * units))))
                mono = "down" if re >= 1e4 else "-"
                result.append(f"{name}\t{r!r},{e!r}\t-\t{o!r}\t{abs(o)!r}\t{k}\t{x!r}"
                              f"\t{mono}\t{name}:{e!r}")
        for re, rel, arg in [(0.0, 0.0, "re"), (math.nan, 0.0, "re"),
                             (math.inf, 0.0, "re"), (1e4, -1e-9, "rel_roughness"),
                             (1e4, 1.5, "rel_roughness")]:
            result.append(f"{name}\t{float(f(re))!r},{float(f(rel))!r}\tInvalidInput:{arg}"
                          "\t-\t-\t-\t-\t-\t-")
    return result


def main() -> int:
    """Write the two data files with reproducible environment and rule headers."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = "; ".join(f"{n} {m.__version__}" for n, m in
                         [("mpmath", mp), ("numpy", np), ("scipy", scipy), ("fluids", fluids)])
    gap = gap_bound()
    for f, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        header = [(f"# generator: tools/oracle/gen_friction_explicit.py 1.0; date {date}; "
                  f"python {sys.version.split()[0]}; {versions}"),
                  f"# type: {f.__name__}; args: re, rel_roughness; exact type values",
                  "# O: defining forms, mpmath 60 digits; X: fluids float64; gap <= 1e-12 relative",
                  "# bound: |y-o| <= k*(eps*scale+tiny); scale=|o|; X bound adds |x-o|",
                  "# k: least power of two >= 4 times mirror error in bound units, at least 16",
                  "# P: down with Re >= 1e4 per group (reversal <= 2*bound); up with roughness",
                  "# G: " + repr(gap),
                  "# G = 1.25 * largest relative Colebrook gap; Re and roughness grid in generator",
                  "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"]
        (DATA / f"friction_explicit{suffix}.tsv").write_text(
            "\n".join([*header, *rows(f)]) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
