# Language coverage

Each language package gives the same functions as the C header. When a function is not in a
language, this page says why. A function that is not written yet is not here: it is in the list
`tools/language_gaps/LANGUAGE.txt`, and each list only becomes shorter. The table is empty when each
function that is absent has no technical reason.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| matlab | eps_run | The MEX gateway has no adapter for the nested RmEpsModel, RmEpsBuffers and RmEpsResults slices and their scratch storage. |
| matlab | eps_run_curve_euler | The MEX gateway has no adapter for the EPS model, buffers and results, or the RmEpsCurves counts and point slices passed by value. |
| matlab | eps_run_curve_trap | The MEX gateway has no adapter for the EPS model, buffers and results, or the RmEpsCurves counts and point slices passed by value. |
| matlab | inp_counts | The MEX gateway has no output adapter for RmInpCounts, the four size_t section counts returned by this core-section reader. |
| matlab | inp_read | The MEX gateway has no adapter for RmInpTables, whose RmText ID slices refer into the caller's UTF-8 text alongside numeric record slices and scratch storage. |
| matlab | inp_write | The MEX gateway has no adapter for the RmInpTables ID slices and caller-owned UTF-8 output buffer required by the writer. |
| matlab | sparse_pcg_solve | The MEX gateway has no adapter for the CSR size_t row and column index arrays together with mutable solution and work buffers; MATLAB sparse matrices are not this C buffer layout. |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
