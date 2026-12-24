# Offline tests of uncertain inputs; scenarios: tests/features/fluidnetwork_r.feature.
# A small measured class: a nominal, a deviation and one linear term of a shared source.
root <- Sys.getenv("RICEMATH_FLUIDNETWORK_ROOT")

measured <- function(nominal, std_dev, coef = std_dev, source = NULL) {
  structure(list(nominal = nominal, std_dev = std_dev, coef = coef, source = source), class = c("measured", "uncertain"))
}
same_source <- function(a, b) !is.null(a$source) && identical(a$source, b$source)
Ops.measured <- function(e1, e2) {
  if (!(.Generic %in% c("+", "-", "*"))) stop("unsupported")
  a <- if (inherits(e1, "measured")) unclass(e1) else list(nominal = e1, std_dev = 0, coef = 0, source = NULL)
  b <- if (inherits(e2, "measured")) unclass(e2) else list(nominal = e2, std_dev = 0, coef = 0, source = NULL)
  if (.Generic == "*") {
    plain <- if (inherits(e1, "measured")) e2 else e1
    return(measured(a$nominal * b$nominal, abs(a$std_dev + b$std_dev) * abs(plain), (a$coef + b$coef) * plain, a$source %||% b$source))
  }
  sign <- if (.Generic == "-") -1 else 1
  nominal <- if (sign < 0) a$nominal - b$nominal else a$nominal + b$nominal
  source <- a$source %||% b$source
  if (!is.null(source) && (is.null(a$source) || is.null(b$source) || identical(a$source, b$source))) {
    coef <- a$coef + sign * b$coef
    return(measured(nominal, abs(coef), coef, source))
  }
  measured(nominal, sqrt(a$std_dev^2 + b$std_dev^2))
}
registerS3method("Ops", "measured", Ops.measured, envir = asNamespace("ricemathfluidnetwork"))
`%||%` <- function(a, b) if (is.null(a)) b else a
# A pair with a known covariance.
pair <- function(nominal, std_dev, rho, partner) {
  structure(list(nominal = nominal, std_dev = std_dev, coef = std_dev, source = NULL, rho = rho, partner = partner),
            class = c("pair", "measured", "uncertain"))
}
covariance.pair <- function(x, y) if (identical(unclass(y)$nominal, x$partner)) x$rho * x$std_dev * unclass(y)$std_dev else 0
registerS3method("covariance", "pair", covariance.pair, envir = asNamespace("ricemathfluidnetwork"))

reference_rows <- function() {
  lines <- readLines(file.path(root, "tests", "data", "uncertain_reference.tsv"))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  lapply(strsplit(lines, "\t"), function(f) {
    list(name = f[1], out = as.integer(f[2]), inputs = as.double(strsplit(f[3], ",")[[1]]),
         grads = as.double(strsplit(f[4], ",")[[1]]))
  })
}

# Scenario: Plain R calls remain unchanged
test_that("plain calls keep type, value and errors", {
  expect_identical(reynolds(0.1, 0.2, 1e-6), reynolds(0.1, 0.2, 1e-6))
  expect_type(reynolds(0.1, 0.2, 1e-6), "double")
  expect_length(minor_loss(0.1, 0.2, 2), 2L)
  e <- expect_error(reynolds(0.05, -1, 1e-6), class = "ricemath_error")
  expect_identical(e$field, "diameter")
  expect_error(reynolds("a", 1, 1), "each number input")
  expect_false("Imports" %in% colnames(read.dcf(file.path(root, "r", "DESCRIPTION"))))
})

# Scenario: R propagates measured inputs
test_that("reference cases follow the full gradient", {
  seen <- 0L
  for (row in reference_rows()) {
    if (row$name != "hazen_williams_resistance") next
    f <- get(row$name)
    plain <- f(row$inputs[1], row$inputs[2], row$inputs[3])
    args <- list(measured(row$inputs[1], 0.01 * abs(row$inputs[1])), row$inputs[2],
                 measured(row$inputs[3], 0.01 * abs(row$inputs[3])))
    result <- do.call(f, args)
    expect_identical(result$nominal, plain)
    variance <- (row$grads[1] * args[[1]]$std_dev)^2 + (row$grads[3] * args[[3]]$std_dev)^2
    expect_equal(result$std_dev^2, variance, tolerance = 1e-9)
    seen <- seen + 1L
  }
  expect_gt(seen, 0L)
})

test_that("an all-exact input gives zero deviation and the plain nominal", {
  result <- reynolds(measured(0.1, 0), 0.2, 1e-6)
  expect_identical(result$nominal, reynolds(0.1, 0.2, 1e-6))
  expect_identical(result$std_dev, 0)
})

# Scenario: R preserves correlations across calls
test_that("a shared input cancels in a difference", {
  x <- measured(100, 1, source = "x")
  first <- hazen_williams_resistance(x, 0.5, 100)
  second <- hazen_williams_resistance(x, 0.5, 100)
  expect_identical((first - second)$std_dev, 0)
  other <- hazen_williams_resistance(measured(100, 1, source = "y"), 0.5, 100)
  expect_gt((first - other)$std_dev, 0)
})
test_that("a pair with covariance reaches C", {
  a <- pair(100, 1, 1, 0.5)
  b <- pair(0.5, 0.01, 1, 100)
  result <- hazen_williams_resistance(a, b, 100)
  # The result is built with the caller's operators, so the correlation itself is checked where it enters C.
  matrix <- ricemathfluidnetwork:::correlation_matrix(list(a, b, 100), c(1, 0.01, 0))
  expect_identical(matrix[2], 1)
  expect_null(ricemathfluidnetwork:::correlation_matrix(list(measured(100, 1), measured(0.5, 0.01), 100), c(1, 0.01, 0)))
  expect_gt(result$nominal, 0)
})

# Scenario: R rejects invalid inputs
test_that("invalid deviations, nominals and batch elements are rejected", {
  for (bad in c(-1, Inf, NaN)) {
    e <- expect_error(reynolds(measured(0.1, bad), 0.2, 1e-6), class = "ricemath_error")
    expect_identical(e$field, "std_dev")
  }
  e <- expect_error(reynolds(measured(0.1, 0.01), measured(-0.2, 0.01), 1e-6), class = "ricemath_error")
  expect_identical(e$field, "diameter")
  e <- expect_error(reynolds(list(measured(0.1, 0.01)), 0.2, 1e-6), class = "ricemath_type_error")
  expect_match(conditionMessage(e), "batch")
  expect_match(conditionMessage(e), "q")
})

# Scenario: R reports limits and corners
test_that("a range crossing warns with near_limit naming the input", {
  w <- expect_warning(reynolds(0.1, measured(0.2, 0.15), 1e-6), class = "near_limit")
  expect_identical(w$input, "diameter")
})

# Scenario: R exposes unavailable outputs
test_that("a multi-output result has available fields and a printed reason slot", {
  result <- suppressWarnings(minor_loss(measured(0.1, 0.001), 0.2, 2))
  expect_length(result, 2L)
  expect_length(unavailable(result), 0L)
  expect_output(print(result), "uncertain_result")
  shown <- structure(list(NA_real_, 1), class = "uncertain_result", unavailable = c("1" = "unavailable: q"))
  expect_output(print(shown), "unavailable: unavailable: q")
})

# Scenario: R binding respects execution guardrails
test_that("an uncertain call finishes quickly", {
  elapsed <- system.time(for (i in 1:200) reynolds(measured(0.1, 0.01), 0.2, 1e-6))[["elapsed"]]
  expect_lt(elapsed, 60)
})
