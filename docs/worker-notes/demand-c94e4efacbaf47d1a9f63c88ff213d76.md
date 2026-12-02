Review the retained Colebrook implementation and the reported spec fixture path failure.
Fix the generator type annotation reported by Pyright within the authorized file set.
Run focused Rust tests and the declared gate, preserving the existing acceptance criteria.
Focused Colebrook tests pass (4 tests); check_specs already resolves the fixture path and reports 23 implemented functions. The remaining reported defect is the dynamic mpmath import used as a type namespace.
The full gate passed with GATE GREEN. A direct mpmath import introduced a missing-import diagnostic on this host, so use SupportsFloat annotations while retaining dynamic optional imports.
Pyright now reports zero errors and Ruff passes. The authorized oracle generator ran successfully with the original fixture date and produced unchanged data; running the final gate after the annotation fix.
Complete: final tools/gate.sh exited 0 with GATE GREEN; Pyright and Ruff pass, all four focused Colebrook tests pass, and the largest sampled Swamee-Jain gap is about 2.078 percent. No fixture path change was needed at the retained head.
