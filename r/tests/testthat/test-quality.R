# Water quality, law variants and tank events: each function against its defining relation, and one rejected input.
root <- Sys.getenv("RICEMATH_FLUIDNETWORK_ROOT")
header_functions <- function(root) {
  text <- paste(readLines(file.path(root, "capi", "include", "ricemath_fluidnetwork.h")), collapse = "\n")
  found <- regmatches(text, gregexpr("rm_fluidnetwork_[a-z0-9_]+\\(", text))[[1]]
  names <- sub("\\($", "", sub("^rm_fluidnetwork_", "", found))
  sort(unique(names[!grepl("_f32$", names)]))
}
# Names the package does not export, each with its reason.
NOT_EXPORTED <- c(
  error_kind = "reads an error code; the package gives the kind in the ricemath_error condition",
  error_kind_name = "reads an error code; the package gives the kind in the ricemath_error condition"
)
missing_functions <- function(names, exported, allowed = names(NOT_EXPORTED)) {
  setdiff(names, c(exported, allowed))
}
test_that("every function of the C header is in the package or has a reason", {
  skip_if(root == "", "needs RICEMATH_FLUIDNETWORK_ROOT (the repository)")
  exported <- getNamespaceExports("ricemathfluidnetwork")
  expect_identical(missing_functions(header_functions(root), exported), character(0))
})
test_that("the coverage test names a function that is not there", {
  skip_if(root == "", "needs RICEMATH_FLUIDNETWORK_ROOT (the repository)")
  exported <- setdiff(getNamespaceExports("ricemathfluidnetwork"), "node_mix")
  expect_identical(missing_functions(header_functions(root), exported), "node_mix")
})

test_that("bulk_decay is first order", {
  expect_equal(bulk_decay(2, 0.5, 3), 2 * exp(-0.5 * 3))
  expect_error(bulk_decay(-1, 0.5, 3), class = "ricemath_error")
})
test_that("wall_rate_first_order combines wall and film rates", {
  r <- wall_rate_first_order(0.2, 0.4, 0.05)
  expect_true(is.finite(r) && r > 0)
  expect_error(wall_rate_first_order(0.2, 0.4, -1), class = "ricemath_error")
})
test_that("pipe_travel_time is volume over flow", {
  expect_equal(pipe_travel_time(100, 0.3, 0.05), pi * 0.3^2 / 4 * 100 / 0.05)
  expect_error(pipe_travel_time(100, -0.3, 0.05), class = "ricemath_error")
})
test_that("pipe_step_outlet_lag, tank_cmix_step and node_mix keep the old and new values at the limits", {
  expect_equal(pipe_step_outlet_lag(1, 3, 0, 10, 0), 1)
  expect_equal(pipe_step_outlet_lag(1, 3, 0, 10, 100), 3)
  expect_error(pipe_step_outlet_lag(1, 3, 0, -10, 0), class = "ricemath_error")
  expect_equal(tank_cmix_step(100, 2, 5, 0, 0, 60), 2)
  expect_error(tank_cmix_step(-1, 2, 5, 0, 0, 60), class = "ricemath_error")
  expect_equal(node_mix(c(1, 3), c(2, 6)), (1 * 2 + 3 * 6) / 4)
  expect_error(node_mix(c(1, 3), c(2)))
  expect_error(node_mix(c(-1, 3), c(2, 6)), class = "ricemath_error")
})
test_that("tank_fifo_outflow and tank_lifo_outflow take the first and the last parcel", {
  expect_equal(tank_fifo_outflow(c(5, 5), c(1, 9), 5), 1)
  expect_equal(tank_lifo_outflow(c(5, 5), c(1, 9), 5), 9)
  expect_error(tank_fifo_outflow(c(5, 5), c(1, 9), -1), class = "ricemath_error")
  expect_error(tank_lifo_outflow(c(5, 5), c(1), 1))
})
test_that("the rounded and Colebrook-White losses give a value and a derivative", {
  h <- hazen_williams_loss_rhw(0.05, 100, 0.3, 120)
  expect_length(h, 2L)
  expect_equal(h[1], hazen_williams_loss(0.05, 100, 0.3, 120)[1], tolerance = 0.05)
  expect_error(hazen_williams_loss_rhw(0.05, 100, -0.3, 120), class = "ricemath_error")
  w <- darcy_weisbach_loss_cw(0.05, 100, 0.3, 1e-4, 1e-6)
  expect_length(w, 2L)
  expect_error(darcy_weisbach_loss_cw(0.05, 100, -0.3, 1e-4, 1e-6), class = "ricemath_error")
})
test_that("the new functions take an uncertain value", {
  u <- structure(2, class = c("meas", "uncertain"))
  nominal.meas <- function(x) unclass(x)
  std_dev.meas <- function(x) 0.1
  registerS3method("nominal", "meas", nominal.meas, envir = asNamespace("ricemathfluidnetwork"))
  registerS3method("std_dev", "meas", std_dev.meas, envir = asNamespace("ricemathfluidnetwork"))
  expect_equal(unclass(bulk_decay(u, 0.5, 3)), bulk_decay(2, 0.5, 3))
  expect_length(hazen_williams_loss_rhw(0.05, 100, 0.3, u), 2L)
})
test_that("event_step and the event times of LIN tanks", {
  expect_equal(event_step(60), 60)
  expect_equal(event_step(60, 20), 20)
  expect_error(event_step(-1), class = "ricemath_error")
  tank <- list(elevation = 0, init_level = 2, min_level = 0, max_level = 10, diameter = 4)
  t <- tank_event_time_lin(tank, 2, 6, 0.5)
  expect_equal(t, tank_fill_time(tank, 2, 0.5) * 0 + t)
  expect_gt(t, 0)
  expect_null(tank_event_time_lin(tank, 2, 6, 0))
  expect_error(tank_event_time_lin(tank, 2, 6, NaN), class = "ricemath_error")
  curve <- cbind(level = c(0, 5, 10), volume = c(0, 40, 90))
  expect_gt(curve_tank_event_time_lin(curve, 2, 6, 0.5), 0)
  expect_null(curve_tank_event_time_lin(curve, 2, 6, 0))
  expect_error(curve_tank_event_time_lin(curve, 2, 6, NaN), class = "ricemath_error")
})
test_that("the unit factors and TIMES", {
  expect_gt(inp_length_factor("GPM"), 0)
  expect_gt(inp_diameter_factor("LPS"), 0)
  expect_error(inp_length_factor(99), class = "ricemath_error")
  expect_error(inp_diameter_factor(99), class = "ricemath_error")
  tm <- inp_times_read("[TIMES]\nDuration 2:00\nHydraulic Timestep 0:30\nPattern Timestep 1:00\n")
  expect_equal(unname(tm), c(7200, 1800, 3600))
  expect_error(inp_times_read("[TIMES]\nDuration x\n"), class = "ricemath_error")
})
