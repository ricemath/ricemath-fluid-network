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
| excel | controls_apply_pressure | writes link states into caller buffers; a cell function has no buffer |
| excel | controls_apply_rules | writes link states into caller buffers; a cell function has no buffer |
| excel | controls_apply_time | writes link states into caller buffers; a cell function has no buffer |
| excel | gga_solve | takes a loss callback; a worksheet formula cannot give a callback |
| excel | inp_convert_si | converts the tables of a network in place; a cell cannot change another cell |
| excel | sparse_pcg_solve | needs index arrays and work buffers that a worksheet range does not hold |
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
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
