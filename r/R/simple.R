# Functions with number inputs only. An object or a list in an input goes to uncertain_call() (R/uncertain.R);
# a plain number takes the unchanged path.
emitter_flow <- function(coefficient, exponent, pressure) {
  if (is.object(coefficient) || is.list(coefficient) || is.object(exponent) || is.list(exponent) ||
      is.object(pressure) || is.list(pressure)) {
    return(uncertain_call("emitter_flow", list(coefficient, exponent, pressure)))
  }
  check(.Call(w_emitter_flow, num(coefficient), num(exponent), num(pressure)))
}
pressure_demand <- function(required, p_min, p_required, pressure, exponent) {
  if (is.object(required) || is.list(required) || is.object(p_min) || is.list(p_min) ||
      is.object(p_required) || is.list(p_required) || is.object(pressure) || is.list(pressure) ||
      is.object(exponent) || is.list(exponent)) {
    return(uncertain_call("pressure_demand", list(required, p_min, p_required, pressure, exponent)))
  }
  check(.Call(w_pressure_demand, num(required), num(p_min), num(p_required), num(pressure), num(exponent)))
}
reynolds <- function(q, diameter, viscosity) {
  if (is.object(q) || is.list(q) || is.object(diameter) || is.list(diameter) ||
      is.object(viscosity) || is.list(viscosity)) {
    return(uncertain_call("reynolds", list(q, diameter, viscosity)))
  }
  check(.Call(w_reynolds, num(q), num(diameter), num(viscosity)))
}
darcy_friction_factor <- function(re, rel_roughness) {
  if (is.object(re) || is.list(re) || is.object(rel_roughness) || is.list(rel_roughness)) {
    return(uncertain_call("darcy_friction_factor", list(re, rel_roughness)))
  }
  check(.Call(w_darcy_friction_factor, num(re), num(rel_roughness)))
}
darcy_weisbach_loss <- function(q, length, diameter, roughness, viscosity) {
  if (is.object(q) || is.list(q) || is.object(length) || is.list(length) || is.object(diameter) ||
      is.list(diameter) || is.object(roughness) || is.list(roughness) || is.object(viscosity) ||
      is.list(viscosity)) {
    return(uncertain_call("darcy_weisbach_loss", list(q, length, diameter, roughness, viscosity)))
  }
  check(.Call(w_darcy_weisbach_loss, num(q), num(length), num(diameter), num(roughness), num(viscosity)))
}
colebrook_friction_factor <- function(re, rel_roughness) {
  if (is.object(re) || is.list(re) || is.object(rel_roughness) || is.list(rel_roughness)) {
    return(uncertain_call("colebrook_friction_factor", list(re, rel_roughness)))
  }
  check(.Call(w_colebrook_friction_factor, num(re), num(rel_roughness)))
}
churchill_friction_factor <- function(re, rel_roughness) {
  if (is.object(re) || is.list(re) || is.object(rel_roughness) || is.list(rel_roughness)) {
    return(uncertain_call("churchill_friction_factor", list(re, rel_roughness)))
  }
  check(.Call(w_churchill_friction_factor, num(re), num(rel_roughness)))
}
haaland_friction_factor <- function(re, rel_roughness) {
  if (is.object(re) || is.list(re) || is.object(rel_roughness) || is.list(rel_roughness)) {
    return(uncertain_call("haaland_friction_factor", list(re, rel_roughness)))
  }
  check(.Call(w_haaland_friction_factor, num(re), num(rel_roughness)))
}
hazen_williams_resistance <- function(length, diameter, c) {
  if (is.object(length) || is.list(length) || is.object(diameter) || is.list(diameter) ||
      is.object(c) || is.list(c)) {
    return(uncertain_call("hazen_williams_resistance", list(length, diameter, c)))
  }
  check(.Call(w_hazen_williams_resistance, num(length), num(diameter), num(c)))
}
hazen_williams_loss <- function(q, length, diameter, c) {
  if (is.object(q) || is.list(q) || is.object(length) || is.list(length) || is.object(diameter) ||
      is.list(diameter) || is.object(c) || is.list(c)) {
    return(uncertain_call("hazen_williams_loss", list(q, length, diameter, c)))
  }
  check(.Call(w_hazen_williams_loss, num(q), num(length), num(diameter), num(c)))
}
manning_loss <- function(q, length, diameter, n) {
  if (is.object(q) || is.list(q) || is.object(length) || is.list(length) || is.object(diameter) ||
      is.list(diameter) || is.object(n) || is.list(n)) {
    return(uncertain_call("manning_loss", list(q, length, diameter, n)))
  }
  check(.Call(w_manning_loss, num(q), num(length), num(diameter), num(n)))
}
minor_loss <- function(q, diameter, k) {
  if (is.object(q) || is.list(q) || is.object(diameter) || is.list(diameter) || is.object(k) || is.list(k)) {
    return(uncertain_call("minor_loss", list(q, diameter, k)))
  }
  check(.Call(w_minor_loss, num(q), num(diameter), num(k)))
}
pump_curve_one_point <- function(flow, head) {
  if (is.object(flow) || is.list(flow) || is.object(head) || is.list(head)) {
    return(uncertain_call("pump_curve_one_point", list(flow, head)))
  }
  check(.Call(w_pump_curve_one_point, num(flow), num(head)))
}
