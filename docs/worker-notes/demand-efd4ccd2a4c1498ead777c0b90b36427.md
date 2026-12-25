Plan: fix gate findings: regenerate fortran module/inc from C header (fortran/tools/gen.py); add Java methods or reasons in java/README.md for eps_run_curve_*.
Checked: gen.py --check rc=0, java README lists eps_run_curve_* reasons. No code change needed. refurb finding is tool report error (ValueError), not a code finding.
