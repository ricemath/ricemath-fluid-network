# Methods: quality

## bulk_decay

Derivation. First-order reaction: dc/dt = -k c. Separate: dc/c = -k dt. Integrate from 0 to t: ln(c/c0) = -k t, so c = c0 exp(-k t). With k < 0 the same equation gives growth. Units: c in mg/L, k in 1/s, t in s. Errors: `InvalidInput` for a value that is not finite; `NoValue` for a result that is not finite.

## wall_rate_first_order

Derivation. The wall reaction is first order in the wall concentration cw with rate constant kw (m/s): wall flux = kw cw. The mass transfer through the film is kf (c - cw). In the steady state the two fluxes are equal: kf (c - cw) = kw cw, so cw = kf c/(kw + kf) and the flux is kw kf c/(kw + kf). The wall area for each volume of a round pipe of radius r is 2 pi r L/(pi r^2 L) = 2/r. The rate of change of c is then -k c with k = 2 kw kf/(r (kw + kf)): the code form. With kw = kf, k = kf/r; with kw = 0, k = 0. Units: kw and kf in m/s, r in m, k in 1/s. Range: kw >= 0, kf > 0, r > 0.

## node_mix

c = sum(flow_i c_i) / sum(flow_i): the flow-weighted mean. Flows in m^3/s, finite and not negative; concentrations in mg/L, same length. A zero total flow or a bad slice gives an error. A definition of the mixing rule.

## pipe_step_outlet_lag

Derivation. Plug flow with a first-order reaction: dc/dt + v dc/dx = -k c. Along a path x = x0 + v t this is dc/dt = -k c, so c = c_start exp(-k t). Water at the outlet at time `time` entered at time - L/v, with the travel time T = L/v. If time >= T, that water entered the inlet at time T earlier or later, when the inlet had the new concentration, and it has decayed for T: c = c_new exp(-k T). If time < T, the water is older than the start: it was in the pipe at time 0 with c_old and has decayed for `time`: c = c_old exp(-k time). The code calls `bulk_decay` for both cases. Range: travel_time > 0, time >= 0.

## pipe_travel_time

t = L A / Q, A = pi d^2/4. Units: L and d in m, Q in m^3/s, t in s. All finite and positive. A definition (volume of the pipe over the flow).

## tank_cmix_step

Derivation. A mixed tank with volume V(t) = V0 + (Qin - Qout) t and mass V c obeys d(V c)/dt = Qin cin - Qout c. Expand the left side with dV/dt = Qin - Qout: V dc/dt = Qin (cin - c). With net = Qin - Qout different from 0, change the variable to V: dc/dV = (Qin/net)(cin - c)/V, so (c - cin) = (c0 - cin)(V0/V)^(Qin/net). When net = 0, V is constant and c - cin = (c0 - cin) exp(-Qin dt/V0). The code evaluates these two forms, with V = V0 + net dt, which must be > 0. Units: mg/L, m^3, m^3/s, s. Range: volume > 0; concentrations, flows and dt >= 0.

## tank_fifo_outflow

The segments (volume, concentration) are ordered from oldest to newest. The outflow of `out_volume` takes whole segments from the oldest on, and part of the last one. The result is the volume-weighted mean concentration of the volume taken. A definition of the FIFO rule.

## tank_lifo_outflow

As `tank_fifo_outflow` with the segments taken from the newest on. A definition of the LIFO rule.

## node_mix_u

Write the flow-weighted mean as C = sum(q_i c_i) / Q, Q = sum(q_i). Differentiation gives dC/dq_i = (c_i - C) / Q and dC/dc_i = q_i / Q. For independent measured flows and concentrations, accumulate the standard deviation as hypot of each derivative times its input standard deviation. Caller storage holds the nominal arrays for the original node_mix call; no allocation is required. The original call validates inputs and provides the exact native result bits.

Precision: propagation is evaluated in f64 and rounded once for f32. Nominal values are retained bit for bit. A non-finite standard deviation is an error.

Validation: `tests/uncertain_rest_2.rs` checks native bits, analytic derivatives or fixed-seed Monte Carlo with 4000 samples and a five percent bound, and invalid domains.
