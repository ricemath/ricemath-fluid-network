Task: fix the bloat finding (427 lines over a 400 budget) for the X33 Ada and Perl port.
No merge conflicts remain in the tree (checked with a marker search).
Cut the comment block in ada/src/ricemath_fluid_network-sparse.ads and joined the checks in the Sparse_Pcg_Solve body into one if-expression.
Not done: tools/gate.sh needs approval here and was not run. The bloat measure is not known, so the 400-line budget is not proven met.
