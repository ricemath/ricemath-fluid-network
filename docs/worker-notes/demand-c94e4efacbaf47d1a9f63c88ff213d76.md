Review the retained Colebrook implementation and the reported spec fixture path failure.
Fix the generator type annotation reported by Pyright within the authorized file set.
Run focused Rust tests and the declared gate, preserving the existing acceptance criteria.
Focused Colebrook tests pass (4 tests); check_specs already resolves the fixture path and reports 23 implemented functions. The remaining reported defect is the dynamic mpmath import used as a type namespace.
The full gate passed with GATE GREEN. A direct mpmath import introduced a missing-import diagnostic on this host, so use SupportsFloat annotations while retaining dynamic optional imports.
