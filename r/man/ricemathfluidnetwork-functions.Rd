\name{ricemathfluidnetwork-functions}
\alias{version}
\alias{work_len}
\alias{flow_unit_factor}
\alias{pipe_loss}
\alias{pump_curve_three_points}
\alias{pump_gain}
\alias{pump_flow_at_head}
\alias{tank_area}
\alias{tank_volume}
\alias{tank_step}
\alias{tank_fill_time}
\alias{pattern_factor}
\alias{curve_tank_volume}
\alias{curve_tank_level}
\alias{curve_tank_fill_time}
\alias{curve_tank_step}
\alias{check_slices}
\alias{ldlt_solve}
\alias{gga_solve}
\alias{eps_run}
\alias{eps_run_curve_euler}
\alias{eps_run_curve_trap}
\alias{inp_counts}
\alias{inp_read}
\alias{emitter_flow}
\alias{pressure_demand}
\alias{reynolds}
\alias{darcy_friction_factor}
\alias{darcy_weisbach_loss}
\alias{colebrook_friction_factor}
\alias{churchill_friction_factor}
\alias{haaland_friction_factor}
\alias{hazen_williams_resistance}
\alias{hazen_williams_loss}
\alias{manning_loss}
\alias{minor_loss}
\alias{pump_curve_one_point}
\title{Heads, flows, losses and tank levels of pipe networks}
\description{Calls of the RiceMath fluid network C library. Units are SI.}
\usage{
version()
work_len(junctions, pipes)
flow_unit_factor(units)
pipe_loss(pipe, q, law = "hazen_williams", viscosity = 1e-6)
pump_curve_three_points(points)
pump_gain(curve, speed, q)
pump_flow_at_head(curve, speed, head)
tank_area(tank)
tank_volume(tank, level)
tank_step(tank, level, inflow, dt)
tank_fill_time(tank, level, inflow)
pattern_factor(factors, step, time)
curve_tank_volume(curve, level)
curve_tank_level(curve, volume)
curve_tank_fill_time(curve, level, inflow)
curve_tank_step(curve, level, inflow, dt)
check_slices(junctions, fixed, pipes, work_len, heads_len, flows_len)
ldlt_solve(a, b)
gga_solve(junctions, fixed, pipes, law = "hazen_williams", viscosity = 1e-6, loss = NULL, tolerance = 1e-8, max_iterations = 100)
eps_run(junctions, reservoirs, tanks, pipes, pattern, pattern_step, hydraulic_step, steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100)
eps_run_curve_euler(junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step, steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100)
eps_run_curve_trap(junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step, steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100)
inp_counts(text)
inp_read(text)
emitter_flow(coefficient, exponent, pressure)
pressure_demand(required, p_min, p_required, pressure, exponent)
reynolds(q, diameter, viscosity)
darcy_friction_factor(re, rel_roughness)
darcy_weisbach_loss(q, length, diameter, roughness, viscosity)
colebrook_friction_factor(re, rel_roughness)
churchill_friction_factor(re, rel_roughness)
haaland_friction_factor(re, rel_roughness)
hazen_williams_resistance(length, diameter, c)
hazen_williams_loss(q, length, diameter, c)
manning_loss(q, length, diameter, n)
minor_loss(q, diameter, k)
pump_curve_one_point(flow, head)
}
\arguments{
\item{a}{Input; see the README of the package.}
\item{b}{Input; see the README of the package.}
\item{c}{Input; see the README of the package.}
\item{coefficient}{Input; see the README of the package.}
\item{curve}{Input; see the README of the package.}
\item{diameter}{Input; see the README of the package.}
\item{dt}{Input; see the README of the package.}
\item{exponent}{Input; see the README of the package.}
\item{factors}{Input; see the README of the package.}
\item{fixed}{Input; see the README of the package.}
\item{flow}{Input; see the README of the package.}
\item{flows_len}{Input; see the README of the package.}
\item{head}{Input; see the README of the package.}
\item{heads_len}{Input; see the README of the package.}
\item{hydraulic_step}{Input; see the README of the package.}
\item{inflow}{Input; see the README of the package.}
\item{junctions}{Input; see the README of the package.}
\item{k}{Input; see the README of the package.}
\item{law}{Input; see the README of the package.}
\item{length}{Input; see the README of the package.}
\item{level}{Input; see the README of the package.}
\item{loss}{Input; see the README of the package.}
\item{max_iterations}{Input; see the README of the package.}
\item{n}{Input; see the README of the package.}
\item{p_min}{Input; see the README of the package.}
\item{p_required}{Input; see the README of the package.}
\item{pattern}{Input; see the README of the package.}
\item{pattern_step}{Input; see the README of the package.}
\item{pipe}{Input; see the README of the package.}
\item{pipes}{Input; see the README of the package.}
\item{points}{Input; see the README of the package.}
\item{pressure}{Input; see the README of the package.}
\item{q}{Input; see the README of the package.}
\item{re}{Input; see the README of the package.}
\item{rel_roughness}{Input; see the README of the package.}
\item{required}{Input; see the README of the package.}
\item{reservoirs}{Input; see the README of the package.}
\item{roughness}{Input; see the README of the package.}
\item{speed}{Input; see the README of the package.}
\item{step}{Input; see the README of the package.}
\item{steps}{Input; see the README of the package.}
\item{tank}{Input; see the README of the package.}
\item{tanks}{Input; see the README of the package.}
\item{text}{Input; see the README of the package.}
\item{time}{Input; see the README of the package.}
\item{tolerance}{Input; see the README of the package.}
\item{units}{Input; see the README of the package.}
\item{viscosity}{Input; see the README of the package.}
\item{volume}{Input; see the README of the package.}
\item{work_len}{Input; see the README of the package.}
}
\value{The result of the calculation. A rejected input signals an error of class ricemath_error.}
