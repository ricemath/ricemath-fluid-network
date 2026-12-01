Prepare the 0.1.0 release documents and version metadata within the assigned file set.
Read the plan, provenance and measured validation report before deriving function tables.
Keep publication disabled and preserve all library, fixture and tool files.
Run the offline package listing and the declared gate; record results here.
Read the release plan, provenance, specs, module methods and report; confirmed worst errors use eps * scale + tiny units. Next derive both tables and add a caller-buffer network example.
Updated all seven release files; generated the two 22-function tables from report values and captured the actual package inventory with fixture byte counts. Publication remains disabled. Next run the gate and compile the README examples.
The standard Rust suite and report comparison passed; no_std checks are running. Initial standalone README check needed the configured build artifact location rather than target/debug/deps; retrying with the actual rlib path.
- 2026-12-01T15:29:55Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, PLAN.md, README.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-b42ca9c8b8a94aec9e560efe1e6f887a.md.
Gate exited 0 with GATE GREEN, including no_std host tests and the microcontroller build. Both README examples passed rustdoc after supplying absolute artifact and dependency paths.
Final Rust document checks cover metadata, all table errors, the disclaimer, package inventory and protected paths. A historical PLAN read was truncated by the command environment; used its bounded diff to check that only status and accuracy changed.
Finished: all four document criteria passed standalone Rust checks, both README examples passed, and tools/gate.sh ended GATE GREEN. The bounded PLAN diff was reviewed directly after correcting an overly strict check-helper hunk assumption. Only the seven release files and required worker notes changed; no publish, push, tag or git write was run.
