Plan: X33 lists three built functions (sparse_pcg_solve, hazen_williams_loss_rhw, darcy_weisbach_loss_cw).
Add C exports (capi part_seven), header lines, wasm catalogue + call arms + JS/d.ts, and Rust tests that compare to Rust results.
Tests compute expected values from the Rust functions at run time; no fixture typed.
Done: C and wasm exports, tests pass; running gate.
