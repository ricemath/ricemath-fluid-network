# Worker notes: FNET-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE

- Plan: fix the clippy finding in tests/install_texts_true.rs (assert on empty vec), wrap the long lines it rustfmt flagged, and check that the user pages say no package is absent from a registry.
- Then find the pages that still say "not on"/"not yet on"/"not in" with a registry, and rewrite them as install command first, then the build sentence.
- Run only the focused test file (cargo test --test install_texts_true), not the whole gate.
