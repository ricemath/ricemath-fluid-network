# Methods: law

## pipe_loss

h = h_major + h_minor, dh/dq = dh_major/dq + dh_minor/dq. Steps: check (in this order) the viscosity of `DarcyWeisbach`; `length`, `diameter` and `roughness` > 0 and `minor_loss` >= 0; q finite. The major loss comes from the law: `HazenWilliams` gives `hazen_williams_loss`, `DarcyWeisbach { viscosity }` gives `darcy_weisbach_loss`, `ChezyManning` gives `manning_loss`. When `minor_loss > 0`, `minor_loss` is added to h and to the slope. A result that is not finite gives `NoValue`. This is the definition of the total loss of a pipe in this crate.
