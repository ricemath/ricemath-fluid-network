start: check state after merge; review failures were gate (ruff baseline, perlcritic, perltidy). Verify each, fix.
end: check_lints ok; perlcritic+perltidy clean; prove perl/t pass except 22-pod/30-measured (FFI::Platypus missing locally, env). No code change needed.
