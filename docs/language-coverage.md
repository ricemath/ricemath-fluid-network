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
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
