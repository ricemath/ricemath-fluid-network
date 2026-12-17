# Functions with number inputs only.
emitter_flow <- function(coefficient, exponent, pressure) {
  check(.Call(w_emitter_flow, num(coefficient), num(exponent), num(pressure)))
}
pressure_demand <- function(required, p_min, p_required, pressure, exponent) {
  check(.Call(w_pressure_demand, num(required), num(p_min), num(p_required), num(pressure), num(exponent)))
}
reynolds <- function(q, diameter, viscosity) {
  check(.Call(w_reynolds, num(q), num(diameter), num(viscosity)))
}
darcy_friction_factor <- function(re, rel_roughness) {
  check(.Call(w_darcy_friction_factor, num(re), num(rel_roughness)))
}
darcy_weisbach_loss <- function(q, length, diameter, roughness, viscosity) {
  check(.Call(w_darcy_weisbach_loss, num(q), num(length), num(diameter), num(roughness), num(viscosity)))
}
colebrook_friction_factor <- function(re, rel_roughness) {
  check(.Call(w_colebrook_friction_factor, num(re), num(rel_roughness)))
}
churchill_friction_factor <- function(re, rel_roughness) {
  check(.Call(w_churchill_friction_factor, num(re), num(rel_roughness)))
}
haaland_friction_factor <- function(re, rel_roughness) {
  check(.Call(w_haaland_friction_factor, num(re), num(rel_roughness)))
}
hazen_williams_resistance <- function(length, diameter, c) {
  check(.Call(w_hazen_williams_resistance, num(length), num(diameter), num(c)))
}
hazen_williams_loss <- function(q, length, diameter, c) {
  check(.Call(w_hazen_williams_loss, num(q), num(length), num(diameter), num(c)))
}
manning_loss <- function(q, length, diameter, n) {
  check(.Call(w_manning_loss, num(q), num(length), num(diameter), num(n)))
}
minor_loss <- function(q, diameter, k) {
  check(.Call(w_minor_loss, num(q), num(diameter), num(k)))
}
pump_curve_one_point <- function(flow, head) {
  check(.Call(w_pump_curve_one_point, num(flow), num(head)))
}
