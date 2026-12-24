Plan: add _propagate C exports in capi/src/lib.rs via a macro over the Rust *_propagate fns, declare them in the optional header, add C99 test + Rust test.
Reuse Rust uncertainty code; no new maths. Reading Propagated/Output/UncertainError and the export! macros first.
