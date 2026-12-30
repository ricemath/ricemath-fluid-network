# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (route O at 60 digits, route S at 100 digits), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (tolerance factors); float64 closed forms for route X |
| scipy | 1.18.1 | BSD-3-Clause | documentation | `scipy.optimize.root` for route X of the networks |
| fluids | 1.3.1 | MIT | documentation | route X: Reynolds number, friction factors, Manning velocity, `head_from_K` |
| Python standard library | 3.14.4 | PSF | documentation | the generator and the gate checks |
| EPANET 2.2 user manual and source (OpenWaterAnalytics/EPANET) | - | MIT | not read | named by the plan row (audit 2026-11-21); the input format subset is written from memory (`read: none`) |
| WNTR | - | BSD-3-Clause | not read | named by the plan row; not read, not run, not installed |
| Todini and Pilati (1988), a gradient algorithm for the analysis of pipe networks | - | copyright | not read | the method as recalled (`read: none`) |
| Swamee and Jain (1976); Wagner, Shamir and Marks (1988) | - | copyright | not read | the friction factor and the pressure-driven demand as recalled (`read: none`) |
| AWWA, EN 805 and other design standards or utility rules | - | copyright | never | design rules: not in this crate (owner decision D13) |
<!-- parts -->

Values: mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 and fluids 1.3.1 (Python 3.14.4, the oracle environment
of the owner). The generator calls these packages for values. Their source code was not read.

The Rust code is written new from the mathematics: the head loss laws and their derivatives, the pump
curves, the demand laws, the gradient method and the tank mass balance. The LDL^T solver follows the
ricemath-frame seed (same author). No upstream code is ported.

## Citations of the methods

The table names each method source and says whether anyone read it. `none` means that nobody read it.
The code follows the mathematics as recalled. The README of the crate links to this table.

| Method | Source | Read |
|---|---|---|
| Global gradient solve of a network | Todini and Pilati (1988) | none |
| Friction factor (Swamee-Jain) and pressure-driven demand (Wagner-Shamir-Marks) | Swamee and Jain (1976); Wagner, Shamir and Marks (1988) | none |
| Input file format subset | EPANET 2.2 user manual and source (OpenWaterAnalytics/EPANET) | none |
| Network solver comparison | WNTR | none |
| Design rules | AWWA, EN 805 and other design standards or utility rules | never |

Statement: the authors did not read, translate or run the source or tests of EPANET, WNTR or any other
network solver, or any GPL, LGPL or AGPL library, while writing this repository, and did not read any
design standard. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
