Plan: fix gate wheel step: pip treats bare "python" as a requirement name; use ./python path.
Then run tools/gate.sh until GATE GREEN with wheel step not skipped.
- changed pip wheel arg to ./python; running gate
- 2026-12-07T19:29:50Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-ed1fea712ec64c29a06dd71fd0a92bbd.md, tools/gate.sh.
- 2026-12-07T19:30:51Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-ed1fea712ec64c29a06dd71fd0a92bbd.md, tools/gate.sh.
- 2026-12-07T19:31:51Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-ed1fea712ec64c29a06dd71fd0a92bbd.md, tools/gate.sh.
- wheel was cp314-cp314; added bdist_wheel get_tag override -> py3-none; rerun gate
