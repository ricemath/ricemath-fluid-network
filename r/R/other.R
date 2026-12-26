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
FLOW_UNITS <- c("CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD")
unit_code <- function(units) {
  if (is.character(units)) units <- match(match.arg(units, FLOW_UNITS), FLOW_UNITS) - 1L
  as.integer(num(units))
}
flow_unit_factor <- function(units) check(.Call(w_flow_unit_factor, unit_code(units)))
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
# Curves: a list with one table (columns level, volume) per tank; an empty table is a round tank.
eps_run_curve <- function(w, junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step,
                          steps, law, viscosity, tolerance, max_iterations) {
  if (!is.list(curves)) stop("curves must be a list with one table for each tank")
  j <- table_of(junctions, JUNCTION)
  p <- table_of(pipes, PIPE)
  counts <- vapply(curves, function(x) as.double(NROW(x) * (length(x) > 0L)), double(1))
  values <- unlist(lapply(curves, function(x) as.double(t(matrix(table_of(x, c("level", "volume")), ncol = 2L)))), use.names = FALSE)
  v <- check(.Call(w, j, nums(reservoirs), table_of(tanks, TANK), p, nums(pattern),
                   law_code(law), num(viscosity), num(pattern_step), num(hydraulic_step), num(steps),
                   num(tolerance), num(max_iterations), counts, as.double(values)))
  by_step <- function(x, rows) matrix(x, nrow = rows, ncol = length(x) %/% max(rows, 1), byrow = TRUE)
  list(heads = by_step(v$heads, steps), flows = by_step(v$flows, steps), levels = by_step(v$levels, steps + 1))
}
eps_run_curve_euler <- function(junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step,
                                steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8,
                                max_iterations = 100) {
  eps_run_curve(w_eps_run_curve_euler, junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step,
                hydraulic_step, steps, law, viscosity, tolerance, max_iterations)
}
eps_run_curve_trap <- function(junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step,
                               steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8,
                               max_iterations = 100) {
  eps_run_curve(w_eps_run_curve_trap, junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step,
                hydraulic_step, steps, law, viscosity, tolerance, max_iterations)
}
text_bytes <- function(text) {
  if (is.raw(text)) return(text)
  if (!is.character(text)) stop("text must be character or raw")
  charToRaw(enc2utf8(paste(text, collapse = "\n")))
}
inp_counts <- function(text) {
  stats::setNames(check(.Call(w_inp_counts, text_bytes(text))), c("junctions", "reservoirs", "tanks", "pipes"))
}
inp_tables <- function(v) {
  frame <- function(x, columns, ids) {
    data.frame(id = ids, matrix(x, ncol = length(columns), dimnames = list(NULL, columns)))
  }
  list(junctions = frame(v$junctions, JUNCTION, v$junction_ids),
       reservoirs = frame(v$reservoirs, "head", v$reservoir_ids),
       tanks = frame(v$tanks, TANK, v$tank_ids),
       pipes = frame(v$pipes, PIPE, v$pipe_ids),
       units = v$units, headloss = v$headloss)
}
inp_read <- function(text) inp_tables(check(.Call(w_inp_read, text_bytes(text))))

# Water quality and law variants. A number input may be an uncertain value (see uncertain_call()).
bulk_decay <- function(c0, k, time) {
  if (is.object(c0) || is.list(c0) || is.object(k) || is.list(k) || is.object(time) || is.list(time)) {
    return(uncertain_call("bulk_decay", list(c0, k, time)))
  }
  check(.Call(w_bulk_decay, num(c0), num(k), num(time)))
}
wall_rate_first_order <- function(kw, kf, radius) {
  if (is.object(kw) || is.list(kw) || is.object(kf) || is.list(kf) || is.object(radius) || is.list(radius)) {
    return(uncertain_call("wall_rate_first_order", list(kw, kf, radius)))
  }
  check(.Call(w_wall_rate_first_order, num(kw), num(kf), num(radius)))
}
pipe_travel_time <- function(length, diameter, flow) {
  if (is.object(length) || is.list(length) || is.object(diameter) || is.list(diameter) || is.object(flow) || is.list(flow)) {
    return(uncertain_call("pipe_travel_time", list(length, diameter, flow)))
  }
  check(.Call(w_pipe_travel_time, num(length), num(diameter), num(flow)))
}
pipe_step_outlet_lag <- function(c_old, c_new, k, travel_time, time) {
  if (is.object(c_old) || is.list(c_old) || is.object(c_new) || is.list(c_new) || is.object(k) || is.list(k) || is.object(travel_time) || is.list(travel_time) || is.object(time) || is.list(time)) {
    return(uncertain_call("pipe_step_outlet_lag", list(c_old, c_new, k, travel_time, time)))
  }
  check(.Call(w_pipe_step_outlet_lag, num(c_old), num(c_new), num(k), num(travel_time), num(time)))
}
tank_cmix_step <- function(volume, conc, c_in, inflow, outflow, dt) {
  if (is.object(volume) || is.list(volume) || is.object(conc) || is.list(conc) || is.object(c_in) || is.list(c_in) || is.object(inflow) || is.list(inflow) || is.object(outflow) || is.list(outflow) || is.object(dt) || is.list(dt)) {
    return(uncertain_call("tank_cmix_step", list(volume, conc, c_in, inflow, outflow, dt)))
  }
  check(.Call(w_tank_cmix_step, num(volume), num(conc), num(c_in), num(inflow), num(outflow), num(dt)))
}
hazen_williams_loss_rhw <- function(q, length, diameter, c) {
  if (is.object(q) || is.list(q) || is.object(length) || is.list(length) || is.object(diameter) || is.list(diameter) || is.object(c) || is.list(c)) {
    return(uncertain_call("hazen_williams_loss_rhw", list(q, length, diameter, c)))
  }
  check(.Call(w_hazen_williams_loss_rhw, num(q), num(length), num(diameter), num(c)))
}
darcy_weisbach_loss_cw <- function(q, length, diameter, roughness, viscosity) {
  if (is.object(q) || is.list(q) || is.object(length) || is.list(length) || is.object(diameter) || is.list(diameter) || is.object(roughness) || is.list(roughness) || is.object(viscosity) || is.list(viscosity)) {
    return(uncertain_call("darcy_weisbach_loss_cw", list(q, length, diameter, roughness, viscosity)))
  }
  check(.Call(w_darcy_weisbach_loss_cw, num(q), num(length), num(diameter), num(roughness), num(viscosity)))
}
event_step <- function(dt, event = NULL) {
  has <- !is.null(event)
  check(.Call(w_event_step, num(dt), if (has) num(event) else 0, as.integer(has)))
}
node_mix <- function(flows, concs) check(.Call(w_node_mix, nums(flows), nums(concs)))
tank_fifo_outflow <- function(volumes, concs, out_volume) {
  check(.Call(w_tank_fifo_outflow, nums(volumes), nums(concs), num(out_volume)))
}
tank_lifo_outflow <- function(volumes, concs, out_volume) {
  check(.Call(w_tank_lifo_outflow, nums(volumes), nums(concs), num(out_volume)))
}
# Both give NULL when no event exists, else the time in s.
event_time_of <- function(v) if (v[2L] == 1) v[1L] else NULL
tank_event_time_lin <- function(tank, level, target, inflow) {
  event_time_of(check(.Call(w_tank_event_time_lin, tank_of(tank), num(level), num(target), num(inflow))))
}
curve_tank_event_time_lin <- function(curve, level, target, inflow) {
  event_time_of(check(.Call(w_curve_tank_event_time_lin, table_of(curve, CURVE), num(level), num(target),
                            num(inflow))))
}
inp_diameter_factor <- function(units) check(.Call(w_inp_diameter_factor, unit_code(units)))
inp_length_factor <- function(units) check(.Call(w_inp_length_factor, unit_code(units)))
inp_times_read <- function(text) {
  stats::setNames(check(.Call(w_inp_times_read, text_bytes(text))), c("duration", "hydraulic_step", "pattern_step"))
}
# Pump and valve rows: the n-th row (from 1) of PUMPS or VALVES; NULL when the file has no such row.
inp_pump_read <- function(text, index = 1) {
  check(.Call(w_inp_pump_read, text_bytes(text), num(index) - 1))
}
inp_valve_read <- function(text, index = 1) {
  check(.Call(w_inp_valve_read, text_bytes(text), num(index) - 1))
}
inp_pattern_read <- function(text, id) check(.Call(w_inp_pattern_read, text_bytes(text), charToRaw(enc2utf8(id))))
inp_curve_read <- function(text, id) {
  m <- check(.Call(w_inp_curve_read, text_bytes(text), charToRaw(enc2utf8(id))))
  matrix(m, ncol = 2L, dimnames = list(NULL, CURVE))
}
# The tables of the file in SI units (the units of the file are read first).
inp_convert_si <- function(text) inp_tables(check(.Call(w_inp_convert_si, text_bytes(text))))
# Text of the six core sections from the list that inp_read gives. The result is one character string.
inp_write <- function(model) {
  need <- c("junctions", "reservoirs", "tanks", "pipes", "units", "headloss")
  if (!is.list(model) || !all(need %in% names(model))) stop("model must be the list of inp_read")
  raw <- check(.Call(w_inp_write, as.character(model$junctions$id), table_of(model$junctions[JUNCTION], JUNCTION),
                     as.character(model$reservoirs$id), nums(model$reservoirs$head),
                     as.character(model$tanks$id), table_of(model$tanks[TANK], TANK),
                     as.character(model$pipes$id), table_of(model$pipes[PIPE], PIPE),
                     as.integer(num(model$units)), as.integer(num(model$headloss))))
  rawToChar(raw)
}
