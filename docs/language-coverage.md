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
| csharp | check_slices | it needs a network table and a scratch buffer of a size that the C library does not give |
| csharp | eps_run | it needs a model with nested tables and a scratch buffer of a size that the C library does not give |
| csharp | eps_run_curve_euler | it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give |
| csharp | eps_run_curve_trap | it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give |
| csharp | gga_solve | it needs a network table, a callback and a scratch buffer of a size that the C library does not give |
| csharp | inp_convert_si | it changes caller tables with a scratch buffer of a size that the C library does not give |
| csharp | inp_read | it fills caller tables with a scratch buffer of a size that the C library does not give |
| csharp | inp_write | it reads caller tables with a scratch buffer of a size that the C library does not give |
| csharp | sparse_pcg_solve | it needs sparse tables and a scratch buffer of a size that the C library does not give |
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
| java | check_slices | it needs a scratch buffer of a size that the C library does not give |
| java | eps_run | it needs a model with nested tables and a scratch buffer of a size that the C library does not give |
| java | eps_run_curve_euler | it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give |
| java | eps_run_curve_trap | it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give |
| java | gga_solve | it needs a network table and a scratch buffer of a size that the C library does not give |
| java | inp_convert_si | it changes caller tables with a scratch buffer of a size that the C library does not give |
| java | inp_read | it fills caller tables with a scratch buffer of a size that the C library does not give |
| java | inp_write | it reads caller tables with a scratch buffer of a size that the C library does not give |
| java | ldlt_solve | it needs a scratch buffer of a size that the C library does not give |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
