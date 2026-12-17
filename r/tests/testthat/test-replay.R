# Replays the fixtures of the repository (tests/fixtures, tests/data) through the R functions.
root <- Sys.getenv("RICEMATH_FLUIDNETWORK_ROOT")

INP <- c("net_1", "net_2", "bad_node", "bad_number", "bad_status", "before_section", "few_fields", "bad_units")
inp_bytes <- function(number) {
  path <- file.path(root, "tests", "fixtures", paste0(INP[number], ".inp"))
  readBin(path, "raw", file.size(path))
}
rows_of <- function(..., n) {
  v <- c(...)
  matrix(v, ncol = n, byrow = TRUE)
}
# Splits the values after position `at` into groups of counts * widths.
groups <- function(a, at, counts, widths) {
  lapply(seq_along(counts), function(i) {
    size <- counts[i] * widths[i]
    part <- a[at + seq_len(size)]
    at <<- at + size
    part
  })
}
tank <- function(v) stats::setNames(as.list(v), c("elevation", "init_level", "min_level", "max_level", "diameter"))
curve <- function(a) rows_of(a[1 + seq_len(2 * a[1])], n = 2)

# The fixtures number the nodes from 0, the package from 1.
pipes_of <- function(v) rows_of(v, n = 7) + rep(c(1, 1, 0, 0, 0, 0, 0), each = length(v) / 7)

call_row <- function(f, a) {
  at <- function(i) a[i + 1]
  entry <- function(v) v[a[1] + 1]
  rest <- as.list(a[-1])
  switch(f,
    hazen_williams_loss = , darcy_weisbach_loss = , manning_loss = , minor_loss = , emitter_flow = ,
    pressure_demand = , pump_curve_one_point = , colebrook_friction_factor = entry(do.call(f, rest)),
    hazen_williams_resistance = , reynolds = , darcy_friction_factor = , churchill_friction_factor = ,
    haaland_friction_factor = do.call(f, as.list(a)),
    pump_curve_three_points = entry(pump_curve_three_points(rows_of(a[-1], n = 2))),
    pump_gain = entry(pump_gain(a[2:4], at(4), at(5))),
    pump_flow_at_head = entry(pump_flow_at_head(a[2:4], at(4), at(5))),
    tank_area = tank_area(tank(a)),
    tank_volume = tank_volume(tank(a), at(5)),
    tank_step = tank_step(tank(a), at(5), at(6), at(7)),
    tank_fill_time = tank_fill_time(tank(a), at(5), at(6)),
    curve_tank_volume = curve_tank_volume(curve(a), a[2 * a[1] + 2]),
    curve_tank_level = curve_tank_level(curve(a), a[2 * a[1] + 2]),
    curve_tank_fill_time = curve_tank_fill_time(curve(a), a[2 * a[1] + 2], a[2 * a[1] + 3]),
    curve_tank_step = curve_tank_step(curve(a), a[2 * a[1] + 2], a[2 * a[1] + 3], a[2 * a[1] + 4]),
    pattern_factor = pattern_factor(a[1 + seq_len(a[1])], a[a[1] + 2], a[a[1] + 3]),
    pipe_loss = entry(pipe_loss(c(start = 1, end = 2, length = at(4), diameter = at(5), roughness = at(6),
                                  minor_loss = at(7), open = 1), at(3), law = at(1), viscosity = at(2))),
    flow_unit_factor = flow_unit_factor(a[1]),
    gga_solve = {
      g <- groups(a, 5, a[3:5], c(2, 1, 7))
      r <- gga_solve(rows_of(g[[1]], n = 2), g[[2]], pipes_of(g[[3]]), tolerance = gga_tolerance,
                     max_iterations = gga_iterations)
      (if (a[1] == 0) r$heads else r$flows)[a[2] + 1]
    },
    eps_run = {
      g <- groups(a, 10, a[c(3, 4, 5, 6, 10)], c(2, 1, 5, 7, 1))
      r <- eps_run(rows_of(g[[1]], n = 2), g[[2]], rows_of(g[[3]], n = 5), pipes_of(g[[4]]), g[[5]],
                   at(8), at(7), at(6), tolerance = gga_tolerance, max_iterations = gga_iterations)
      as.vector(t(r[[a[1] + 1]]))[a[2] + 1]
    },
    inp_counts = inp_counts(inp_bytes(a[1]))[[a[2] + 1]],
    inp_read = {
      r <- inp_read(inp_bytes(a[1]))
      k <- a[2]
      i <- a[3] + 1
      if (k <= 1) r$junctions[i, k + 2]
      else if (k == 2) r$reservoirs$head[i]
      else if (k <= 7) r$tanks[i, k - 1]
      else if (k <= 9) r$pipes[i, k - 6] - 1
      else if (k <= 14) r$pipes[i, k - 6]
      else if (k == 15) r$units else r$headloss
    },
    stop("no R call for ", f))
}
gga_tolerance <- 1e-10
gga_iterations <- 100

replay <- function(path) {
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")][-1]
  faults <- character(0)
  for (line in lines) {
    col <- strsplit(line, "\t", fixed = TRUE)[[1]]
    a <- as.numeric(strsplit(col[2], ",", fixed = TRUE)[[1]])
    got <- tryCatch(call_row(col[1], a), ricemath_error = function(e) e, error = function(e) e)
    ok <- if (col[3] == "-") {
      want <- as.numeric(col[4])
      bound <- as.numeric(col[6]) * (2^-52 * as.numeric(col[5]) + .Machine$double.xmin)
      is.numeric(got) && length(got) == 1L && isTRUE(got == want || abs(got - want) <= bound)
    } else {
      parts <- strsplit(col[3], ":", fixed = TRUE)[[1]]
      if (!parts[1] %in% c("NoValue", "Singular", "Parse")) parts <- c("InvalidInput", parts[length(parts)])
      kind <- c(NoValue = "NO_VALUE", Singular = "SINGULAR", Parse = "PARSE",
                InvalidInput = "INVALID_INPUT")[[parts[1]]]
      inherits(got, "ricemath_error") && grepl(kind, gsub("([a-z])([A-Z])", "\\1_\\2", got$kind), ignore.case = TRUE)
    }
    if (!ok) {
      shown <- if (inherits(got, "error")) conditionMessage(got) else format(got, digits = 17)
      faults <- c(faults, paste(col[1], col[2], "want", col[3], col[4], "got", shown[1]))
    }
  }
  list(rows = length(lines), faults = faults)
}

for (name in c("fixtures/values", "data/colebrook", "data/friction_explicit", "data/pump_inverse",
               "data/tank_curve", "data/tank_time")) {
  test_that(paste("the rows of", name, "agree"), {
    skip_if(root == "", "needs RICEMATH_FLUIDNETWORK_ROOT (the repository)")
    r <- replay(file.path(root, "tests", paste0(name, ".tsv")))
    expect_gt(r$rows, 0)
    expect_identical(head(r$faults, 15), character(0))
  })
}
