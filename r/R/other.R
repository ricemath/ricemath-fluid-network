# Error handling: every failed call signals a condition of class "ricemath_error".
check <- function(result) {
  if (result$code == 0L) {
    return(result$value)
  }
  text <- paste0(result$kind, if (nzchar(result$field)) paste0(" (", result$field, ")"),
                 if (nzchar(result$reason)) paste0(": ", result$reason))
  stop(structure(class = c("ricemath_error", "error", "condition"),
                 list(message = text, call = NULL, kind = result$kind, field = result$field)))
}

num <- function(x) {
  if (!is.numeric(x) || length(x) != 1L) stop("each number input must be one number")
  as.double(x)
}
nums <- function(x, n = NULL) {
  if (!is.numeric(x) || (!is.null(n) && length(x) != n)) stop("wrong number of values")
  as.double(x)
}
# A table (matrix or data frame) as a column-major vector with `columns` columns.
table_of <- function(x, columns) {
  if (length(x) == 0L) return(double(0))
  m <- if (is.data.frame(x)) data.matrix(x) else x
  if (is.null(dim(m))) m <- matrix(m, nrow = 1L)
  if (ncol(m) != length(columns)) stop("the table needs the columns ", paste(columns, collapse = ", "))
  if (!is.null(colnames(m)) && all(columns %in% colnames(m))) m <- m[, columns, drop = FALSE]
  as.double(m)
}
JUNCTION <- c("elevation", "demand")
TANK <- c("elevation", "init_level", "min_level", "max_level", "diameter")
PIPE <- c("start", "end", "length", "diameter", "roughness", "minor_loss", "open")
tank_of <- function(tank) {
  if (!all(TANK %in% names(tank))) stop("a tank needs ", paste(TANK, collapse = ", "))
  vapply(TANK, function(n) num(tank[[n]]), double(1), USE.NAMES = FALSE)
}
law_code <- function(law) {
  if (is.numeric(law)) return(as.integer(num(law)))
  match(match.arg(law, c("hazen_williams", "darcy_weisbach", "manning")),
        c("hazen_williams", "darcy_weisbach", "manning")) - 1L
}

version <- function() .Call(w_version)
work_len <- function(junctions, pipes) check(.Call(w_work_len, num(junctions), num(pipes)))
flow_unit_factor <- function(units) {
  codes <- c("CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD")
  if (is.character(units)) units <- match(match.arg(units, codes), codes) - 1L
  check(.Call(w_flow_unit_factor, as.integer(num(units))))
}
pipe_loss <- function(pipe, q, law = "hazen_williams", viscosity = 1e-6) {
  check(.Call(w_pipe_loss, law_code(law), num(viscosity), table_of(as.data.frame(as.list(pipe)), PIPE), num(q)))
}
pump_curve_three_points <- function(points) {
  if (!identical(dim(as.matrix(points)), c(3L, 2L))) stop("points must be 3 rows of flow and head")
  check(.Call(w_pump_curve_three_points, as.double(as.matrix(points))))
}
pump_gain <- function(curve, speed, q) check(.Call(w_pump_gain, nums(curve, 3L), num(speed), num(q)))
pump_flow_at_head <- function(curve, speed, head) {
  check(.Call(w_pump_flow_at_head, nums(curve, 3L), num(speed), num(head)))
}
tank_area <- function(tank) check(.Call(w_tank_area, tank_of(tank)))
tank_volume <- function(tank, level) check(.Call(w_tank_volume, tank_of(tank), num(level)))
tank_step <- function(tank, level, inflow, dt) {
  check(.Call(w_tank_step, tank_of(tank), num(level), num(inflow), num(dt)))
}
tank_fill_time <- function(tank, level, inflow) {
  check(.Call(w_tank_fill_time, tank_of(tank), num(level), num(inflow)))
}
pattern_factor <- function(factors, step, time) {
  check(.Call(w_pattern_factor, nums(factors), num(step), num(time)))
}
CURVE <- c("level", "volume")
curve_tank_volume <- function(curve, level) check(.Call(w_curve_tank_volume, table_of(curve, CURVE), num(level)))
curve_tank_level <- function(curve, volume) check(.Call(w_curve_tank_level, table_of(curve, CURVE), num(volume)))
curve_tank_fill_time <- function(curve, level, inflow) {
  check(.Call(w_curve_tank_fill_time, table_of(curve, CURVE), num(level), num(inflow)))
}
curve_tank_step <- function(curve, level, inflow, dt) {
  check(.Call(w_curve_tank_step, table_of(curve, CURVE), num(level), num(inflow), num(dt)))
}
check_slices <- function(junctions, fixed, pipes, work_len, heads_len, flows_len) {
  invisible(check(.Call(w_check_slices, table_of(junctions, JUNCTION), nums(fixed), table_of(pipes, PIPE),
                        num(work_len), num(heads_len), num(flows_len))))
}
ldlt_solve <- function(a, b) check(.Call(w_ldlt_solve, as.double(t(a)), nums(b)))
gga_solve <- function(junctions, fixed, pipes, law = "hazen_williams", viscosity = 1e-6, loss = NULL,
                      tolerance = 1e-8, max_iterations = 100) {
  if (!is.null(loss) && !is.function(loss)) stop("loss must be a function or NULL")
  check(.Call(w_gga_solve, table_of(junctions, JUNCTION), nums(fixed), table_of(pipes, PIPE),
              law_code(law), num(viscosity), loss, num(tolerance), num(max_iterations)))
}
eps_run <- function(junctions, reservoirs, tanks, pipes, pattern, pattern_step, hydraulic_step, steps,
                    law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100) {
  j <- table_of(junctions, JUNCTION)
  p <- table_of(pipes, PIPE)
  v <- check(.Call(w_eps_run, j, nums(reservoirs), table_of(tanks, TANK), p, nums(pattern),
                   law_code(law), num(viscosity), num(pattern_step), num(hydraulic_step), num(steps),
                   num(tolerance), num(max_iterations)))
  by_step <- function(x, rows) matrix(x, nrow = rows, ncol = length(x) %/% max(rows, 1), byrow = TRUE)
  list(heads = by_step(v$heads, steps), flows = by_step(v$flows, steps), levels = by_step(v$levels, steps + 1))
}
text_bytes <- function(text) {
  if (is.raw(text)) return(text)
  if (!is.character(text)) stop("text must be character or raw")
  charToRaw(enc2utf8(paste(text, collapse = "\n")))
}
inp_counts <- function(text) {
  stats::setNames(check(.Call(w_inp_counts, text_bytes(text))), c("junctions", "reservoirs", "tanks", "pipes"))
}
inp_read <- function(text) {
  v <- check(.Call(w_inp_read, text_bytes(text)))
  frame <- function(x, columns, ids) {
    data.frame(id = ids, matrix(x, ncol = length(columns), dimnames = list(NULL, columns)))
  }
  list(junctions = frame(v$junctions, JUNCTION, v$junction_ids),
       reservoirs = frame(v$reservoirs, "head", v$reservoir_ids),
       tanks = frame(v$tanks, TANK, v$tank_ids),
       pipes = frame(v$pipes, PIPE, v$pipe_ids),
       units = v$units, headloss = v$headloss)
}
