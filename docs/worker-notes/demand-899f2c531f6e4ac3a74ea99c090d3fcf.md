# Worker notes: FNET-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE

- Plan: fix the clippy finding in tests/install_texts_true.rs (assert on empty vec), wrap the long lines it rustfmt flagged, and check that the user pages say no package is absent from a registry.
- Then find the pages that still say "not on"/"not yet on"/"not in" with a registry, and rewrite them as install command first, then the build sentence.
- Run only the focused test file (cargo test --test install_texts_true), not the whole gate.
- Done: test file rewritten rustfmt-clean; cargo test --test install_texts_true 5 passed; clippy -D warnings clean; rustfmt check clean. C# and Java pages already had install-before-build text; no scanned user page matches.
- Left as is: CHANGELOG.d/_frame.md lines 33 and 43 ("not on PyPI yet", "not on nuget.org today"); not in the user-page scan. Final: commit and stop.
