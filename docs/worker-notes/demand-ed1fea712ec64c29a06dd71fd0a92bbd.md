Plan: fix gate wheel step: pip treats bare "python" as a requirement name; use ./python path.
Then run tools/gate.sh until GATE GREEN with wheel step not skipped.
- changed pip wheel arg to ./python; running gate
