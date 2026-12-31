Implement Python number forms from the existing manifest and C binding without changing the public plain API.
Read repository guidance and binding generators, then add generated dispatch, coverage, and documentation.
Run focused Python and generator checks plus the required relevant lint commands; the factory runs the full gate.
Confirmed manifest and C ratio header. Existing bindings use a shared factory and an optional PyO3 backend; number dispatch will wrap the selected backend and retain float calls. Added the initial failing integration check; building the C library next.
