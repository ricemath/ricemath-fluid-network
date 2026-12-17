# Functions without fixture rows, and rejected input: the caller gets an error, the process goes on.
test_that("a rejected input signals ricemath_error", {
  e <- expect_error(reynolds(0.05, -1, 1e-6), class = "ricemath_error")
  expect_identical(e$field, "diameter")
  expect_error(pipe_loss(c(start = 1, end = 2, length = -1, diameter = 1, roughness = 100,
                           minor_loss = 0, open = 1), 0.1), class = "ricemath_error")
  expect_error(gga_solve(c(0, 0.1), 50, c(9, 1, 100, 0.3, 120, 0, 1)), class = "ricemath_error")
  expect_error(inp_read("[PIPES]\nx\n"), class = "ricemath_error")
  expect_error(tank_area(list(elevation = 0)))
  expect_error(reynolds("a", 1, 1))
  expect_gt(reynolds(0.05, 0.3, 1e-6), 0)
})

test_that("ldlt_solve solves a small system", {
  a <- matrix(c(4, 1, 1, 3), 2)
  b <- c(1, 2)
  expect_equal(ldlt_solve(a, b), solve(a, b))
  expect_error(ldlt_solve(a, c(1, 2, 3)), class = "ricemath_error")
})

test_that("work_len, check_slices and version answer", {
  n <- work_len(1, 1)
  expect_gt(n, 0)
  expect_silent(check_slices(c(0, 0.1), 50, c(2, 1, 100, 0.3, 120, 0, 1), n, 1, 1))
  expect_error(check_slices(c(0, 0.1), 50, c(2, 1, 100, 0.3, 120, 0, 1), 0, 1, 1), class = "ricemath_error")
  expect_match(version(), "^[0-9]+\\.")
})

test_that("a loss function gives the result of the law of the library", {
  pipe <- c(start = 2, end = 1, length = 100, diameter = 0.3, roughness = 120, minor_loss = 0, open = 1)
  own <- function(k, q) pipe_loss(pipe, q)
  expect_equal(gga_solve(c(0, 0.05), 50, pipe, loss = own), gga_solve(c(0, 0.05), 50, pipe))
  expect_error(gga_solve(c(0, 0.05), 50, pipe, loss = function(k, q) stop("no")), class = "ricemath_error")
})
