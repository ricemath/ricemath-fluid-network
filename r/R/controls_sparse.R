# Flat control records use the C encoding, including zero-based node and link indices.
control_call <- function(mode, elevations, fixed, simple, rules, heads, previous, time, links) {
  check(.Call(w_controls, mode, nums(elevations), nums(fixed), nums(simple), nums(rules),
              nums(heads), if (is.null(previous)) numeric() else num(previous), num(time), nums(links)))
}
controls_apply_time <- function(elevations, fixed, simple, rules, time, links, previous = NULL) {
  control_call(0L, elevations, fixed, simple, rules, numeric(), previous, time, links)
}
controls_apply_pressure <- function(elevations, fixed, simple, rules, heads, links) {
  control_call(1L, elevations, fixed, simple, rules, heads, NULL, 0, links)
}
controls_apply_rules <- function(elevations, fixed, simple, rules, heads, time, links) {
  control_call(2L, elevations, fixed, simple, rules, heads, NULL, time, links)
}
sparse_pcg_solve <- function(row_ptr, col, val, b, x = numeric(length(b)), tolerance = 1e-10,
                             max_iterations = 100) {
  if (!is.numeric(max_iterations) || length(max_iterations) != 1L ||
      !is.finite(max_iterations) || max_iterations < 1 || max_iterations >= 1e9 ||
      max_iterations != floor(max_iterations)) stop("max_iterations must be a positive whole number below 1e9")
  check(.Call(w_sparse_pcg_solve, nums(row_ptr), nums(col), nums(val), nums(b), nums(x, length(b)),
              num(tolerance), num(max_iterations)))
}
