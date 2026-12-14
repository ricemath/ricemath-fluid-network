I will implement the CPAN tag workflow, install guidance, and repository workflow test in the authorized file set.
I read PLAN.md, AGENTS.md, the wheels workflow, and perl/t/00-dist.t for local conventions.
I added workflow checks to perl/t/00-dist.t, revised the install guidance, and created the CPAN workflow.
Next I will run the focused Perl tests and inspect the gate for any workflow-specific checks.
- 2026-12-14T20:57:19Z launcher: no commit for 60 s; 186 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-20eb161fee4e4aca9e87fed696055d51.md, perl/t/00-dist.t.
- 2026-12-14T20:58:22Z launcher: no commit for 60 s; 249 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-20eb161fee4e4aca9e87fed696055d51.md, perl/t/00-dist.t.
- 2026-12-14T20:59:25Z launcher: no commit for 61 s; 312 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-20eb161fee4e4aca9e87fed696055d51.md, perl/t/00-dist.t.
The focused docs test cannot run because FFI::Platypus is unavailable offline; the new workflow assertion passes.
The full gate passed workflow and lint checks, then stalled during cargo test; I am recording the unresolved gate outcome.
