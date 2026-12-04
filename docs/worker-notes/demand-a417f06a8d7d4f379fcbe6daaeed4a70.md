Continue the existing gate prerequisite implementation and resolve retained review failures.
Read repository rules and inspect the gate and its regression tests before changing behavior.
Keep required-tool failures strict; update only authorized obsolete assertions or unused includes.
Run focused regression tests and the declared full gate, recording any environment limitation.
Initial check: all three required Rust targets are installed; prerequisite regressions pass 47/47. Full gate is running to reproduce the retained failures.
