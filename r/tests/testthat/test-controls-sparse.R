# Given C flat records, when controls run, then results match the existing binding replay.
test_that("controls replay time, pressure and rules without changing inputs", {
  simple <- c(0, 1, 0, 0, 0, 0, 30, 1, 2, 5, 2, 0, 0, 10)
  rules <- c(1, 3, 1, 1, 0, 0, 3, 0, 1, 0, 1, 1, 0)
  links <- c(1, 1, 1, 2)
  expect_equal(controls_apply_time(0, 50, simple, rules, 10, links, previous = 5),
               list(changed = TRUE, links = c(1, 1, 1, 5)))
  expect_equal(controls_apply_pressure(0, 50, simple, rules, 40, links),
               list(changed = TRUE, links = c(0, 1, 1, 2)))
  expect_equal(controls_apply_rules(0, 50, simple, rules, 40, 10, links),
               list(changed = TRUE, links = c(1, 1, 0, 2)))
  expect_equal(links, c(1, 1, 1, 2))
  expect_true(controls_apply_time(0, 50, simple, rules, 10, links)$changed)
  expect_false(controls_apply_rules(0, 50, simple, rules, 40, 10, c(0, 1, 1, 2))$changed)
  expect_false(controls_apply_time(0, 50, simple, rules, 9, links, previous = 5)$changed)
  expect_false(controls_apply_pressure(0, 50, simple, rules, 30, links)$changed)
  expect_error(controls_apply_pressure(0, 50, simple, rules, numeric(), links), class = "ricemath_error")
  expect_error(controls_apply_rules(0, 50, simple, rules, 40, NaN, links), class = "ricemath_error")
  expect_error(controls_apply_time(0, 50, simple, rules, 10, c(1, 1, 1)))
  expect_error(controls_apply_time(0, 50, c(99, simple[-1]), rules, 10, links), class = "ricemath_error")
})

# Given a CSR system, when PCG runs, then it agrees with the existing dense solver.
test_that("sparse PCG solves, accepts a solved start and rejects bad input", {
  rp <- c(0, 2, 4)
  col <- c(0, 1, 0, 1)
  val <- c(4, 1, 1, 3)
  b <- c(1, 2)
  x <- c(0, 0)
  answer <- sparse_pcg_solve(rp, col, val, b, x)
  expect_equal(answer$x, ldlt_solve(matrix(val, 2), b), tolerance = 1e-10)
  expect_gt(answer$iterations, 0)
  expect_equal(sparse_pcg_solve(rp, col, val, b, answer$x)$iterations, 0)
  expect_equal(x, c(0, 0))
  expect_error(sparse_pcg_solve(c(0, 2), col, val, b), class = "ricemath_error")
  expect_error(sparse_pcg_solve(rp, c(0, 9, 0, 1), val, b), class = "ricemath_error")
  expect_error(sparse_pcg_solve(rp, col, val, b, tolerance = -1), class = "ricemath_error")
  expect_error(sparse_pcg_solve(rp, col, val, b, tolerance = 1e-15, max_iterations = 1), class = "ricemath_error")
  expect_error(sparse_pcg_solve(c(0, 1.5, 4), col, val, b))
  expect_error(sparse_pcg_solve(rp, col, val, b, max_iterations = 1.5))
  expect_error(sparse_pcg_solve(rp, col, val[-1], b))
  expect_error(sparse_pcg_solve(rp, col, val, b, x = 0))
})
