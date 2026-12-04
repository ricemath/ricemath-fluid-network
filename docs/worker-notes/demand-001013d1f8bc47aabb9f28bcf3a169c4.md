Continue the existing XLL implementation and resolve the retained gate failures.
Read PLAN.md and AGENTS.md before inspecting the authorized XLL files.
Check the Wine loader failure and include-cleaner findings, then make a scoped fix.
Run the focused XLL harness and the declared tools/gate.sh gate; record results here.
Investigation: existing direct stddef.h includes address retained include-cleaner findings. Checking MinGW TLS runtime dependencies; Windows Rust target is absent on this host.
