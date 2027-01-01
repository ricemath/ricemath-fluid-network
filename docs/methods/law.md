# Methods: law

## pipe_loss

h = h_major + h_minor, dh/dq = dh_major/dq + dh_minor/dq. Steps: check (in this order) the viscosity of `DarcyWeisbach`; `length`, `diameter` and `roughness` > 0 and `minor_loss` >= 0; q finite. The major loss comes from the law: `HazenWilliams` gives `hazen_williams_loss`, `DarcyWeisbach { viscosity }` gives `darcy_weisbach_loss`, `ChezyManning` gives `manning_loss`. When `minor_loss > 0`, `minor_loss` is added to h and to the slope. A result that is not finite gives `NoValue`. This is the definition of the total loss of a pipe in this crate.

## pipe_loss_u

Uses the defining formula of `pipe_loss` with independent measured inputs. The nominal value is obtained from the native plain call before propagation and retained without arithmetic changes. Every real record field is measured; discrete fields remain exact. In f32, the nominal call uses f32 while propagation uses f64 and rounds the standard deviation once.

For a differentiable function, its first-order expansion is dy = sum(g_i dx_i). Independence gives var(y) = sum((g_i s_i)^2). The implementation evaluates one input at a time, accumulating the standard deviation with hypot. Slopes use Richardson central differences with step h = 0.001 max(abs(x), s), up to eight widths divided by four. Second-order left and right slopes and the two widths must agree within the supplied curvature and rounding tolerances. Domain edges use a one-sided estimate; a corner, jump or nonfinite slope returns NoOutput. Exact inputs are not varied. A two-standard-deviation excursion outside the domain yields a NearLimit warning. The original nominal error remains Plain. No allocation or correlations are introduced.

Validation: `tests/uncertain_rest.rs` compares uncertainties to analytic derivatives, retains native result bits, and checks domains and corners. The slope unit tests cover smooth functions, one-sided domains, corners, steps and infinite slopes. This is a derivation from the first-order expansion and independent variances; no outside source was read.
