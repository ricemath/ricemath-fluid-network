function test_quality()
    % TEST_QUALITY Check the water quality wrappers against closed forms of tests/quality.rs.
    % Copyright (c) 2026 Kevin J. Rice
    ns = 'ricemath.fluidnetwork.';
    half = log(2) / 3;
    assert(abs(feval([ns, 'bulk_decay'], 8, half, 3) - 4) < 1e-12);
    assert(feval([ns, 'bulk_decay'], 5, 0, 100), 5);
    assert(abs(feval([ns, 'node_mix'], [1, 3], [10, 20]) - 17.5) < 1e-12);
    [value, err] = feval([ns, 'bulk_decay'], 1, 1, -1);
    assert(isempty(value));
    assert(err.kind_name, 'invalid_input');
    assert(abs(feval([ns, 'event_step'], 10, 4, 1) - 4) < 1e-12);
    assert(abs(feval([ns, 'event_step'], 10, 0, 0) - 10) < 1e-12);
end

%!test
%! % Given closed-form cases, when the wrappers run, then results agree with the Rust tests.
%! test_quality();
