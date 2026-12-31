Fix the reported Python number-form lint and typing findings without changing the public behavior.
Read repository rules and inspect the existing generator before editing generated outputs.
Regenerate bindings, run focused Python checks and relevant gate lint commands.
The full project gate is reserved for factory merge checks by the task instructions.
Reproduced the reported lint failures; fixed generation of union hints, runtime signature storage and typed test inputs. Regenerated the scalar stubs; next verify lint and behavior.
Ruff is clean. Pyright required a statically generated export list and module-dictionary assignment in the NumPy fallback; implemented both without lint suppressions. The C library build is running for the focused Rust harness.
Generated static exports now satisfy Ruff and make installed symbols visible to Pyright; removed the redundant Fraction.from_float calls found by refurb. Started required fmt, lint-standard and workspace Clippy checks.
Focused Ruff, Pyright (zero warnings), refurb, cargo fmt, generated-file checks and lint-standard checks passed. Waiting for the local native build before number-form and fixture tests.
The native build passed. mw-test collected zero tests for this standalone Rust harness, so use its declared gate step directly (rustc --test plus the executable); added assertions for every exported name and preserved signature.
The 20-function number-form checks pass, including all new export/signature assertions. mw-test routes this repository to cargo and cannot run Python files, so the seven named binding/fixture modules are running with their native pytest runner. Combined generated names into the existing literal export list to avoid new Vulture reports.
