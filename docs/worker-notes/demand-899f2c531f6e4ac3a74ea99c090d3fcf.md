# Worker notes: FNET-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE
- Plan: read AGENTS.md, csharp/README.md, java/README.md, and find "not on"/"not yet"/"not in" install sentences.
- Rewrite install text as command first, then "If the registry does not have this version, build it from the source:".
- Add a gate check (Rust test under tests/) that fails on the forbidden sentences in user pages.
- Run only focused tests; do not run tools/gate.sh.
- 2026-12-31T09:26:07Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: Cargo.toml, csharp/README.md, docs/worker-notes/demand-899f2c531f6e4ac3a74ea99c090d3fcf.md, java/README.md, python/README.md, tests/install_texts_true.rs.
- Done: csharp and java install text rewritten (command first, build sentence next); python table cells reworded; new test tests/install_texts_true.rs (5 tests) passes via cargo test --offline --locked --test install_texts_true. Gate not run (per session rules). Next: commit and stop.
