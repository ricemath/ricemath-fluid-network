I will inspect the twelve reported language gaps and the existing language coverage tests.
I will reuse existing APIs under alternate names and document technical restrictions where appropriate.
I will implement any remaining functions within the task paths and run focused checks.
The complete project gate is deferred to the factory as required by this run.

Inspection found Go Controls methods and existing Perl technical exceptions; implementing the four R wrappers and checking XLL representation restrictions next.

Added failing R control and PCG tests, documented eight existing mappings/restrictions, and wrote R wrappers with call-owned native storage. Next: compile and replay.

Native C lint and language checker pass; the generated lists lost exactly the twelve task entries. R package install and focused Rust coverage tests are running.

R suite passes: 177 assertions, no failures, warnings or skips (3.4 s). Perl coverage passes all seven assertions; Go controls and Rust clippy are being checked.

Go control tests pass; Rust clippy and checker self-tests pass; base comparison confirms removals 3/3/2/4 with zero additions. mw-test selected no Rust tests, so its run failed; direct focused cargo tests passed. Added initial-step, inactive-rule and malformed-argument cases before final R replay.

Final validation adds generated tank-time boundary replay and tank-curve CSR interpolation replay using the existing tests/data files; no fixture was edited. Full gate remains reserved for the factory.
