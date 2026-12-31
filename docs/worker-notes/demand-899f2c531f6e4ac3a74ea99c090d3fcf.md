# Worker notes: FNET-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE
- Plan: read AGENTS.md, csharp/README.md, java/README.md, and find "not on"/"not yet"/"not in" install sentences.
- Rewrite install text as command first, then "If the registry does not have this version, build it from the source:".
- Add a gate check (Rust test under tests/) that fails on the forbidden sentences in user pages.
- Run only focused tests; do not run tools/gate.sh.
