I will reduce the existing Go pump and tank port to the enforced 400-line budget.
I will preserve the public formulas, validation order, and fixture coverage where possible.
I will use shared test helpers and table-driven checks, then run focused tests and tools/gate.sh.
The existing port has 786 lines; I will keep all fixture replays and consolidate their dispatch and decoding.
The four Go files now total 388 lines. Shared fixture.Read replaces duplicate parsing; the pump inverse table correctly has 41 rows.
Focused race tests pass for all 13 APIs and both float types. The gate reached Go staticcheck, whose default cache is read-only; I will rerun with caches under /tmp.
The full gate passed with GATE GREEN using temporary writable caches; all 838 fixture rows pass across float32 and float64.
To meet the budget, separate Rust property ports and the separate three-point/gain argument-error tables were removed; fixture error checks and explicit one-point errors remain.
Finished: 388 lines in the four Go files, shared fixture reader and replay checker reused, no hydraulic implementation change.
