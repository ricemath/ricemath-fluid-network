% Hydraulic calculations with synthetic inputs in SI units.
% Copyright (c) 2026 Kevin J. Rice
loss = ricemath.fluidnetwork.hazen_williams_loss(0.1, 100, 0.2, 130);
fprintf('head loss: %.12g m; slope: %.12g\n', loss(1), loss(2));
re = ricemath.fluidnetwork.reynolds(single(0.05), single(0.2), single(1e-6));
fprintf('Re (single): %.12g\n', re);
emitter = ricemath.fluidnetwork.emitter_flow(0.5, 0.5, 20);
fprintf('emitter flow: %.12g m^3/s\n', emitter(1));
pump = ricemath.fluidnetwork.pump_curve_one_point(0.05, 50);
fprintf('pump curve: %.12g %.12g %.12g\n', pump);
factor = ricemath.fluidnetwork.pattern_factor([1, 2, 0.5], 3600, 3600);
fprintf('pattern factor: %.12g\n', factor);
[unused, err] = ricemath.fluidnetwork.reynolds(1, -1, 1);
fprintf('failed call: %.12g %s (%s)\n', err.status, err.kind_name, err.field);
