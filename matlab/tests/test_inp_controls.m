function test_inp_controls()
    % TEST_INP_CONTROLS Check the controls and INP section wrappers; numbers as in capi tests.
    % Copyright (c) 2026 Kevin J. Rice
    ns = 'ricemath.fluidnetwork.';
    elevations = 0;
    fixed = 50;
    simple = [0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10];
    rules = [1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0];
    for narrow = [false, true]
        cast_to = @(value) value;
        if narrow
            cast_to = @single;
        end
        base = {cast_to(elevations), cast_to(fixed), cast_to(simple), cast_to(rules)};
        links = cast_to([1, 1; 1, 2]);
        result = feval([ns, 'controls_apply_time'], base{:}, [], cast_to(10), links);
        assert(double(result.changed), 1);
        assert(result.links(2, 2), cast_to(5));
        assert(isa(result.links, class(links)));
        result = feval([ns, 'controls_apply_pressure'], base{:}, cast_to(80), links);
        assert(double(result.changed), 1);
        assert(result.links(1, 1), cast_to(0));
        result = feval([ns, 'controls_apply_rules'], base{:}, cast_to(20), cast_to(0), links);
        assert(double(result.changed), 1);
        assert(result.next(2, 1), cast_to(0));
        assert(links(2, 1), cast_to(1));
    end
    text = sprintf('[TIMES]\nDuration 2:00\nHydraulic Timestep 0:30\nPattern Timestep 1:00\n');
    times = feval([ns, 'inp_times_read'], text);
    assert(times.duration, 7200);
    assert(times.hydraulic_step, 1800);
    assert(times.pattern_step, 3600);
    patterns = sprintf('[PATTERNS]\nP1 1.0 2.0\nP1 0.5\nP2 3\n');
    assert(feval([ns, 'inp_pattern_read'], patterns, 'P1'), [1; 2; 0.5]);
    curves = sprintf('[CURVES]\nC1 0 1\nC1 2 5\n');
    assert(feval([ns, 'inp_curve_read'], curves, 'C1'), [0, 1; 2, 5]);
    pumps = sprintf('[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8\n');
    pump = feval([ns, 'inp_pump_read'], pumps, 0);
    assert(pump.found, 1);
    assert(pump.id, 'A');
    assert(pump.curve, 'C1');
    assert(pump.has_power, 0);
    pump = feval([ns, 'inp_pump_read'], pumps, 1);
    assert(pump.power, 7.5);
    assert(abs(pump.speed - 0.8) < 1e-12);
    assert(feval([ns, 'inp_pump_read'], pumps, 2).found, 0);
    valves = sprintf('[VALVES]\nV1 A B 300 prv 40\nV2 B C 200 TCV 2.5 0.3\n');
    valve = feval([ns, 'inp_valve_read'], valves, 1);
    assert(valve.id, 'V2');
    assert(valve.kind, 4);
    assert(valve.minor_loss, 0.3);
    tables = struct('junctions', [10, 2], 'reservoirs', 100, 'tanks', [1, 2, 3, 4, 5], ...
                    'pipes', [0, 1, 100, 200, 130, 0, 1]);
    converted = feval([ns, 'inp_convert_si'], 0, tables);
    length_factor = feval([ns, 'inp_length_factor'], 0);
    diameter_factor = feval([ns, 'inp_diameter_factor'], 0);
    assert(abs(converted.junctions(1) - 10 * length_factor) < 1e-12);
    assert(abs(converted.reservoirs - 100 * length_factor) < 1e-12);
    assert(abs(converted.tanks(5) - 5 * length_factor) < 1e-12);
    assert(abs(converted.pipes(3) - 100 * length_factor) < 1e-12);
    assert(abs(converted.pipes(4) - 200 * diameter_factor) < 1e-12);
    assert(converted.pipes(5), 130);
    errors();
end

function errors()
    ns = 'ricemath.fluidnetwork.';
    caught = @(call) call_error(call);
    assert(caught(@() feval([ns, 'controls_apply_time'], 0, 50, [], [], [], NaN, [1, 1])), ...
           'ricemath:fluidnetwork:invalid_input');
    assert(caught(@() feval([ns, 'controls_apply_pressure'], 0, 50, [], [], 1, [1, 1, 1])), ...
           'ricemath:fluidnetwork:invalid_input');
    assert(caught(@() feval([ns, 'inp_pump_read'], sprintf('[PUMPS]\nC N1 N2 bogus 1'), 0)), ...
           'ricemath:fluidnetwork:parse');
    assert(caught(@() feval([ns, 'inp_valve_read'], 5, 0)), 'ricemath:fluidnetwork:invalid_input');
    empty_tables = struct('junctions', [1, 1], 'reservoirs', zeros(0, 1), ...
                          'tanks', zeros(0, 5), 'pipes', zeros(0, 7));
    assert(caught(@() feval([ns, 'inp_convert_si'], 99, empty_tables)), ...
           'ricemath:fluidnetwork:invalid_input');
    [value, err] = feval([ns, 'inp_times_read'], sprintf('[TIMES]\nDuration xyz'));
    assert(isempty(value));
    assert(~isempty(err.kind_name));
end

function id = call_error(call)
    id = '';
    try
        call();
    catch thrown
        id = thrown.identifier;
    end
end

%!test
%! % Given controls and INP texts, when the wrappers run, then results agree with the Rust tests.
%! test_inp_controls();
