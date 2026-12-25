Start: fix gate findings: ruff baseline mismatch, perlcritic die->croak. Will inspect gate steps.
Replaced die with croak in perl/t/06-quality.t; check_lints.py passes (ruff baseline ok). perlcritic/perltidy not installed here, so unverified.
