I will inspect the listed Go and Python lint sites and their baseline entries.
I will make behavior-preserving edits without changing public signatures or arithmetic order.
I will run focused lint and language tests, then tools/gate.sh, and record any limitations.
Confirmed all 11 Python diagnostics before editing; the exception baselines already contain no entries for these files. Fixed formatting/imports, private module lookup, Go result names, range copies, and checked parser errors; two additional test callers need the pointer helper argument.
