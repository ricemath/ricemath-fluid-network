I will resolve the retained MATLAB coverage conflict and documentation findings.
I will inspect the existing wrappers and replay tests before changing implementation.
I will preserve shared page text and regenerate affected generated files as required.
I will run focused language and page checks; the factory runs the full gate.
Reproduced all three page-check failures; retained both MATLAB and Perl conflict rows and added a declaration checked against all seven generator exclusions.
Page self-tests and all 35 page checks pass; MATLAB generator and every gate-listed gen_*.py check pass without regeneration. MATLAB lint and the coverage regression are running.
MATLAB coverage passes 2/2 including rejection of missing page declarations. mw-test cannot collect .m tests, so Octave runs them directly; building the C library for native replay and documentation tests.
Verified exactly the seven assigned MATLAB gap names were removed from the declared base, with no additions. The native library built; full MATLAB replay/docs checks and focused Rust parity tests are running directly because mw-test collected zero tests.
