Read the repository plan and existing Excel/wasm interfaces before changing bindings.
Write replay coverage first, then implement the named Excel functions within the authorized file set.
Verify exact result bits and mapped errors, run the focused Node tests and the project gate.
Keep fixture generators, shared code, and the existing branch unchanged.
Wrote replay tests first; they fail without the required results environment variable. The host lacks the wasm target; next implement bindings and run static checks plus the project gate.
