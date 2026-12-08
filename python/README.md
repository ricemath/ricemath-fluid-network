# pyrmathfluidnetwork

Python package of the ricemath-fluid-network crate: water pipe network hydraulics (head loss laws,
the gradient solver and extended-period simulation). The platform wheel holds the C library of the
crate and calls it with `ctypes`; the package has no runtime dependency.

```sh
pip install pyrmathfluidnetwork
```

```python
import pyrmathfluidnetwork
```

Results describe hydraulic behaviour; they do not assess network adequacy. See `docs/python.md` of the
repository for the API.
