# Methods: law

## pipe_loss

h = h_major + h_minor, and dh/dq = dh_major/dq + dh_minor/dq. The major loss comes from the law chosen in `law` (`hazen_williams_loss`, `darcy_weisbach_loss`, `manning_loss`), the minor loss from `minor_loss` when the field `minor_loss` of the pipe is more than 0. This is the definition of the total loss of a pipe in this crate. Errors are those of the chosen law.
