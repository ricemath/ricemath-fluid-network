# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy, scipy and fluids (the oracle environment of
the owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the input rules of each function, route O (mpmath at 60 digits: the closed forms, the gradient method iterated to a relative change of 1e-50, the extended period, a parser of the input files) and route S (an independent calculation at 100 digits: other forms of each law, `mpmath.diff`, the cubic transition from a linear system, `mpmath.findroot` of the three-point exponent and of the node-head equations, `mpmath.quad` of the tank area, a second parser, exact unit factors by `Fraction`). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs, and the plain forms that the fixtures must reject. It sets the tolerance factor `k` of each call. It is not code under test. |
| `gen_fixtures.py` | The grids and networks (test numbers, not data of a utility). Writes `values.tsv`, `values_f32.tsv`, the input files `net_*.inp` and `bad_*.inp`/`before_section.inp`/`few_fields.inp`, and `MANIFEST`. Route X is fluids, numpy and scipy in float64. It stops when routes O and S differ or when the mirror does not give a finite value where the oracle does. |

Run from the repository root (about 12 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
