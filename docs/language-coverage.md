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
| ada | controls_apply_pressure | the name is Controls.Apply_Pressure |
| ada | controls_apply_rules | the name is Controls.Apply_Rules |
| ada | controls_apply_time | the name is Controls.Apply_Time |
| ada | eps_run | the name is Eps.Run |
| ada | eps_run_curve_euler | the name is Eps.Run_Curve_Euler |
| ada | eps_run_curve_trap | the name is Eps.Run_Curve_Trap |
| ada | inp_convert_si | the name is Inp.Convert_Si |
| ada | inp_curve_read | the name is Inp.Curve_Read |
| ada | inp_diameter_factor | the name is Inp.Diameter_Factor |
| ada | inp_length_factor | the name is Inp.Length_Factor |
| ada | inp_pattern_read | the name is Inp.Pattern_Read |
| ada | inp_pump_read | the name is Inp.Pump_Read |
| ada | inp_read | the name is Inp.Read |
| ada | inp_times_read | the name is Inp.Times_Read |
| ada | inp_valve_read | the name is Inp.Valve_Read |
| ada | inp_write | the name is Inp.Write |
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
| excel | controls_apply_pressure | writes link states into caller buffers; a cell function has no buffer |
| excel | controls_apply_rules | writes link states into caller buffers; a cell function has no buffer |
| excel | controls_apply_time | writes link states into caller buffers; a cell function has no buffer |
| excel | gga_solve | takes a loss callback; a worksheet formula cannot give a callback |
| excel | inp_convert_si | converts the tables of a network in place; a cell cannot change another cell |
| excel | sparse_pcg_solve | needs index arrays and work buffers that a worksheet range does not hold |
| excel-xll | gga_solve | it needs a C callback, which a worksheet cell cannot give |
| excel-xll | sparse_pcg_solve | it needs index arrays of whole numbers and work buffers, which a worksheet range does not hold |
| excel-xll | version | library information, not a calculation |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| go | controls_apply_pressure | the name is Controls.ApplyPressure |
| go | controls_apply_rules | the name is Controls.ApplyRules |
| go | controls_apply_time | the name is Controls.ApplyTime |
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
| matlab | eps_run | The MEX gateway has no adapter for the nested RmEpsModel, RmEpsBuffers and RmEpsResults slices and their scratch storage. |
| matlab | eps_run_curve_euler | The MEX gateway has no adapter for the EPS model, buffers and results, or the RmEpsCurves counts and point slices passed by value. |
| matlab | eps_run_curve_trap | The MEX gateway has no adapter for the EPS model, buffers and results, or the RmEpsCurves counts and point slices passed by value. |
| matlab | inp_counts | The MEX gateway has no output adapter for RmInpCounts, the four size_t section counts returned by this core-section reader. |
| matlab | inp_read | The MEX gateway has no adapter for RmInpTables, whose RmText ID slices refer into the caller's UTF-8 text alongside numeric record slices and scratch storage. |
| matlab | inp_write | The MEX gateway has no adapter for the RmInpTables ID slices and caller-owned UTF-8 output buffer required by the writer. |
| matlab | sparse_pcg_solve | The MEX gateway has no adapter for the CSR size_t row and column index arrays together with mutable solution and work buffers; MATLAB sparse matrices are not this C buffer layout. |
| perl | inp_convert_si | works in place on C table records; Perl passes tables only through inp_read |
| perl | inp_write | writes from C table records into a caller buffer; Perl has no table record writer |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
