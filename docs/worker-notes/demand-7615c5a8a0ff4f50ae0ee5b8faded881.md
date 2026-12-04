Continue the existing C API mutant tests and preserve their acceptance criteria.
Read the repository plan and source rules before making changes.
Resolve the retained Perl lint findings with lint-only changes allowed by the owner.
Run focused C API tests and the declared gate; record the outcome here.
Reproduced six Perl critic findings; initialized the localized test variable, used Carp, renamed the ambiguous helper, and documented two targeted lint exceptions for protocol adapters. Next run the focused checks and gate.
Focused C API suite passes: 25 tests, including all six mutant regressions; Perl critic and perltidy pass for both edited files. Full gate is running with writable caches under target.
