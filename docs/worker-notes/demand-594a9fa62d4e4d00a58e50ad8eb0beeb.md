# FNET-X31-WATER-QUALITY-TANK-EVENTS-IN-RS-2

Search `src/` for a hydraulic step that stops when a tank hits full, empty, or a control level. If that code is missing, add constant-area and variable-area event times in the Rust crate, with tests and a tank-events section in `docs/expansion/x31-water-quality-tank-events-in.md`.

No Petri change, no logfile reads, no settings files. Tests stay under one minute. Fixtures come from `tools/oracle`, not typed by hand.

- 15:13 start: read AGENTS.md, PLAN.md, and the part-1 expansion note. Next: search tank, eps, and controls for an in-step event time.
