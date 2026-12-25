# Uncertain scalar inputs. An input is uncertain when it has the S3 class "uncertain". It is read only through the
# accessors nominal() and std_dev(); a caller class may define its own methods. Correlation comes from covariance().
# The result is value + sum(g[i] * (x[i] - nominal(x[i]))), built with the operators of the caller's class.
nominal <- function(x) UseMethod("nominal")
std_dev <- function(x) UseMethod("std_dev")
covariance <- function(x, y) UseMethod("covariance")
nominal.uncertain <- function(x) unclass(x)$nominal
std_dev.uncertain <- function(x) unclass(x)$std_dev
# The same value twice is the same quantity: fully correlated. Any other pair is independent by default.
covariance.uncertain <- function(x, y) if (identical(x, y)) as.double(std_dev(x))^2 else 0

is_uncertain <- function(x) inherits(x, "uncertain")
unavailable <- function(x) attr(x, "unavailable")

PROPAGATED <- list(
  emitter_flow = c("coefficient", "exponent", "pressure"),
  pressure_demand = c("required", "p_min", "p_required", "pressure", "exponent"),
  reynolds = c("q", "diameter", "viscosity"),
  darcy_friction_factor = c("re", "rel_roughness"),
  darcy_weisbach_loss = c("q", "length", "diameter", "roughness", "viscosity"),
  colebrook_friction_factor = c("re", "rel_roughness"),
  churchill_friction_factor = c("re", "rel_roughness"),
  haaland_friction_factor = c("re", "rel_roughness"),
  hazen_williams_resistance = c("length", "diameter", "c"),
  hazen_williams_loss = c("q", "length", "diameter", "c"),
  manning_loss = c("q", "length", "diameter", "n"),
  minor_loss = c("q", "diameter", "k"),
  pump_curve_one_point = c("flow", "head"),
  bulk_decay = c("c0", "k", "time"),
  wall_rate_first_order = c("kw", "kf", "radius"),
  pipe_travel_time = c("length", "diameter", "flow"),
  pipe_step_outlet_lag = c("c_old", "c_new", "k", "travel_time", "time"),
  tank_cmix_step = c("volume", "conc", "c_in", "inflow", "outflow", "dt"),
  hazen_williams_loss_rhw = c("q", "length", "diameter", "c"),
  darcy_weisbach_loss_cw = c("q", "length", "diameter", "roughness", "viscosity")
)
NOTE_NEAR_LIMIT <- 1L
NOTE_UNAVAILABLE <- 2L

condition_of <- function(message, class, ...) {
  structure(class = c(class, "error", "condition"), list(message = message, call = NULL, ...))
}
binding_error <- function(field, reason) {
  condition_of(paste0("invalid_input (", field, "): ", reason), "ricemath_error", kind = "invalid_input", field = field)
}

deviation_of <- function(x, parameter) {
  value <- std_dev(x)
  if (!is.numeric(value) || length(value) != 1L || !is.finite(value) || value < 0) {
    stop(binding_error("std_dev", paste0("std_dev of ", parameter, " must be finite and not negative")))
  }
  as.double(value)
}

correlation_matrix <- function(args, sds) {
  n <- length(args)
  flat <- diag(n)
  found <- FALSE
  for (i in seq_len(n - 1L)) {
    for (j in (i + 1L):n) {
      if (is_uncertain(args[[i]]) && is_uncertain(args[[j]]) && sds[i] > 0 && sds[j] > 0) {
        rho <- as.double(covariance(args[[i]], args[[j]])) / (sds[i] * sds[j])
        if (is.finite(rho) && rho != 0) {
          flat[i, j] <- flat[j, i] <- rho
          found <- TRUE
        }
      }
    }
  }
  if (found) as.double(t(flat)) else NULL
}

uncertain_call <- function(name, args) {
  parameters <- PROPAGATED[[name]]
  for (i in seq_along(args)) {
    x <- args[[i]]
    if (is.list(x) && !is_uncertain(x) && any(vapply(x, is_uncertain, logical(1)))) {
      stop(condition_of(paste0(parameters[i], ": uncertain elements in a batch are not supported"),
                        "ricemath_type_error", field = parameters[i]))
    }
  }
  if (!any(vapply(args, is_uncertain, logical(1)))) {
    return(do.call(name, lapply(args, num)))
  }
  n <- length(args)
  nominals <- double(n)
  sds <- double(n)
  for (i in seq_len(n)) {
    if (is_uncertain(args[[i]])) {
      sds[i] <- deviation_of(args[[i]], parameters[i])
      nominals[i] <- num(nominal(args[[i]]))
    } else {
      nominals[i] <- num(args[[i]])
    }
  }
  corr <- if (n > 1L) correlation_matrix(args, sds) else NULL
  raw <- check(.Call(w_propagate, match(name, names(PROPAGATED)) - 1L, nominals, sds, corr))
  k <- length(raw$value)
  fields <- vector("list", k)
  reasons <- character(0)
  for (o in seq_len(k)) {
    kind <- bitwAnd(raw$note[o], 255L)
    position <- bitwShiftR(raw$note[o], 8L)
    named <- if (position >= 1L && position <= n) parameters[position] else ""
    if (kind == NOTE_UNAVAILABLE) {
      fields[o] <- list(NA_real_)
      reasons[as.character(o)] <- if (nzchar(named)) paste0("unavailable: ", named) else "unavailable"
      next
    }
    if (kind == NOTE_NEAR_LIMIT) {
      warning(structure(class = c("near_limit", "warning", "condition"),
                        list(message = paste0(if (nzchar(named)) named else "seam", ": near limit"),
                             call = NULL, input = named)))
    }
    result <- raw$value[o]
    for (i in seq_len(n)) {
      g <- raw$grad[(o - 1L) * n + i]
      if (is_uncertain(args[[i]]) && is.finite(g)) {
        result <- result + g * (args[[i]] - nominals[i])
      }
    }
    fields[[o]] <- result
  }
  if (length(reasons) == k) {
    stop(binding_error(if (k == 1L) parameters[1L] else "all outputs", paste(reasons, collapse = "; ")))
  }
  if (k == 1L) return(fields[[1L]])
  structure(fields, class = "uncertain_result", unavailable = reasons)
}

print.uncertain_result <- function(x, ...) {
  cat("<uncertain_result>\n")
  for (o in seq_along(x)) {
    cat("[[", o, "]]\n", sep = "")
    print(unclass(x)[[o]], ...)
    reason <- attr(x, "unavailable")[as.character(o)]
    if (!is.na(reason)) cat("unavailable: ", reason, "\n", sep = "")
  }
  invisible(x)
}
