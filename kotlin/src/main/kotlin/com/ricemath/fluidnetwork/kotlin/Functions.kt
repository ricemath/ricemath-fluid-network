// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.fluidnetwork.kotlin

import com.ricemath.fluidnetwork.FluidNetwork
import com.ricemath.fluidnetwork.Measured
import com.ricemath.fluidnetwork.Uncertain

/**
 * Returns the version text of the C library.
 *
 * @return the version
 */
fun version(): String = FluidNetwork.version()

/**
 * Reynolds number.
 *
 * @param q flow in m^3/s
 * @param diameter pipe diameter in m
 * @param viscosity kinematic viscosity in m^2/s
 * @return the Reynolds number
 */
fun reynolds(q: Double, diameter: Double, viscosity: Double): Double = FluidNetwork.reynolds(q, diameter, viscosity)

/**
 * Reynolds number. Single precision form.
 *
 * @param q flow in m^3/s
 * @param diameter pipe diameter in m
 * @param viscosity kinematic viscosity in m^2/s
 * @return the Reynolds number
 */
fun reynolds(q: Float, diameter: Float, viscosity: Float): Float = FluidNetwork.reynolds(q, diameter, viscosity)

/**
 * Darcy friction factor.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return the friction factor
 */
fun darcyFrictionFactor(re: Double, relRoughness: Double): Double = FluidNetwork.darcyFrictionFactor(re, relRoughness)

/**
 * Darcy friction factor. Single precision form.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return the friction factor
 */
fun darcyFrictionFactor(re: Float, relRoughness: Float): Float = FluidNetwork.darcyFrictionFactor(re, relRoughness)

/**
 * Churchill friction factor.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return the friction factor
 */
fun churchillFrictionFactor(re: Double, relRoughness: Double): Double = FluidNetwork.churchillFrictionFactor(re, relRoughness)

/**
 * Churchill friction factor. Single precision form.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return the friction factor
 */
fun churchillFrictionFactor(re: Float, relRoughness: Float): Float = FluidNetwork.churchillFrictionFactor(re, relRoughness)

/**
 * Haaland friction factor.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return the friction factor
 */
fun haalandFrictionFactor(re: Double, relRoughness: Double): Double = FluidNetwork.haalandFrictionFactor(re, relRoughness)

/**
 * Haaland friction factor. Single precision form.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return the friction factor
 */
fun haalandFrictionFactor(re: Float, relRoughness: Float): Float = FluidNetwork.haalandFrictionFactor(re, relRoughness)

/**
 * Hazen-Williams resistance.
 *
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param c Hazen-Williams coefficient
 * @return the resistance
 */
fun hazenWilliamsResistance(length: Double, diameter: Double, c: Double): Double = FluidNetwork.hazenWilliamsResistance(length, diameter, c)

/**
 * Hazen-Williams resistance. Single precision form.
 *
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param c Hazen-Williams coefficient
 * @return the resistance
 */
fun hazenWilliamsResistance(length: Float, diameter: Float, c: Float): Float = FluidNetwork.hazenWilliamsResistance(length, diameter, c)

/**
 * Water quality: first-order bulk decay in mg/L.
 *
 * @param c0 start concentration in mg/L
 * @param k rate in 1/s
 * @param time time in s
 * @return the concentration
 */
fun bulkDecay(c0: Double, k: Double, time: Double): Double = FluidNetwork.bulkDecay(c0, k, time)

/**
 * Water quality: first-order bulk decay in mg/L. Single precision form.
 *
 * @param c0 start concentration in mg/L
 * @param k rate in 1/s
 * @param time time in s
 * @return the concentration
 */
fun bulkDecay(c0: Float, k: Float, time: Float): Float = FluidNetwork.bulkDecay(c0, k, time)

/**
 * Water quality: first-order wall rate with mass transfer, in 1/s.
 *
 * @param kw wall rate
 * @param kf mass transfer rate
 * @param radius pipe radius in m
 * @return the rate in 1/s
 */
fun wallRateFirstOrder(kw: Double, kf: Double, radius: Double): Double = FluidNetwork.wallRateFirstOrder(kw, kf, radius)

/**
 * Water quality: first-order wall rate with mass transfer, in 1/s. Single precision form.
 *
 * @param kw wall rate
 * @param kf mass transfer rate
 * @param radius pipe radius in m
 * @return the rate in 1/s
 */
fun wallRateFirstOrder(kw: Float, kf: Float, radius: Float): Float = FluidNetwork.wallRateFirstOrder(kw, kf, radius)

/**
 * Water quality: pipe travel time in s.
 *
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param flow flow in m^3/s
 * @return the time in s
 */
fun pipeTravelTime(length: Double, diameter: Double, flow: Double): Double = FluidNetwork.pipeTravelTime(length, diameter, flow)

/**
 * Water quality: pipe travel time in s. Single precision form.
 *
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param flow flow in m^3/s
 * @return the time in s
 */
fun pipeTravelTime(length: Float, diameter: Float, flow: Float): Float = FluidNetwork.pipeTravelTime(length, diameter, flow)

/**
 * Water quality: pipe outlet concentration after a step change, LAG.
 *
 * @param cOld old concentration
 * @param cNew new concentration
 * @param k rate in 1/s
 * @param travelTime travel time in s
 * @param time time in s
 * @return the outlet concentration
 */
fun pipeStepOutletLag(cOld: Double, cNew: Double, k: Double, travelTime: Double, time: Double): Double = FluidNetwork.pipeStepOutletLag(cOld, cNew, k, travelTime, time)

/**
 * Water quality: pipe outlet concentration after a step change, LAG. Single precision form.
 *
 * @param cOld old concentration
 * @param cNew new concentration
 * @param k rate in 1/s
 * @param travelTime travel time in s
 * @param time time in s
 * @return the outlet concentration
 */
fun pipeStepOutletLag(cOld: Float, cNew: Float, k: Float, travelTime: Float, time: Float): Float = FluidNetwork.pipeStepOutletLag(cOld, cNew, k, travelTime, time)

/**
 * Water quality: complete-mix tank step, exact.
 *
 * @param volume tank volume in m^3
 * @param conc tank concentration
 * @param cIn inflow concentration
 * @param inflow inflow in m^3/s
 * @param outflow outflow in m^3/s
 * @param dt step in s
 * @return the new concentration
 */
fun tankCmixStep(volume: Double, conc: Double, cIn: Double, inflow: Double, outflow: Double, dt: Double): Double = FluidNetwork.tankCmixStep(volume, conc, cIn, inflow, outflow, dt)

/**
 * Water quality: complete-mix tank step, exact. Single precision form.
 *
 * @param volume tank volume in m^3
 * @param conc tank concentration
 * @param cIn inflow concentration
 * @param inflow inflow in m^3/s
 * @param outflow outflow in m^3/s
 * @param dt step in s
 * @return the new concentration
 */
fun tankCmixStep(volume: Float, conc: Float, cIn: Float, inflow: Float, outflow: Float, dt: Float): Float = FluidNetwork.tankCmixStep(volume, conc, cIn, inflow, outflow, dt)

/**
 * Emitter flow in m^3/s and derivative per m of pressure head.
 *
 * @param coefficient emitter coefficient
 * @param exponent emitter exponent
 * @param pressure pressure head in m
 * @return flow and derivative
 */
fun emitterFlow(coefficient: Double, exponent: Double, pressure: Double): DoubleArray = FluidNetwork.emitterFlow(coefficient, exponent, pressure)

/**
 * Emitter flow in m^3/s and derivative per m of pressure head. Single precision form.
 *
 * @param coefficient emitter coefficient
 * @param exponent emitter exponent
 * @param pressure pressure head in m
 * @return flow and derivative
 */
fun emitterFlow(coefficient: Float, exponent: Float, pressure: Float): FloatArray = FluidNetwork.emitterFlow(coefficient, exponent, pressure)

/**
 * Pressure demand and derivative.
 *
 * @param required required demand
 * @param pMin minimum pressure
 * @param pRequired required pressure
 * @param pressure pressure
 * @param exponent exponent
 * @return demand and derivative
 */
fun pressureDemand(required: Double, pMin: Double, pRequired: Double, pressure: Double, exponent: Double): DoubleArray = FluidNetwork.pressureDemand(required, pMin, pRequired, pressure, exponent)

/**
 * Pressure demand and derivative. Single precision form.
 *
 * @param required required demand
 * @param pMin minimum pressure
 * @param pRequired required pressure
 * @param pressure pressure
 * @param exponent exponent
 * @return demand and derivative
 */
fun pressureDemand(required: Float, pMin: Float, pRequired: Float, pressure: Float, exponent: Float): FloatArray = FluidNetwork.pressureDemand(required, pMin, pRequired, pressure, exponent)

/**
 * Darcy-Weisbach loss and derivative.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param roughness roughness in m
 * @param viscosity kinematic viscosity in m^2/s
 * @return loss in m and derivative
 */
fun darcyWeisbachLoss(q: Double, length: Double, diameter: Double, roughness: Double, viscosity: Double): DoubleArray = FluidNetwork.darcyWeisbachLoss(q, length, diameter, roughness, viscosity)

/**
 * Darcy-Weisbach loss and derivative. Single precision form.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param roughness roughness in m
 * @param viscosity kinematic viscosity in m^2/s
 * @return loss in m and derivative
 */
fun darcyWeisbachLoss(q: Float, length: Float, diameter: Float, roughness: Float, viscosity: Float): FloatArray = FluidNetwork.darcyWeisbachLoss(q, length, diameter, roughness, viscosity)

/**
 * Colebrook factor and derivative.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return factor and derivative
 */
fun colebrookFrictionFactor(re: Double, relRoughness: Double): DoubleArray = FluidNetwork.colebrookFrictionFactor(re, relRoughness)

/**
 * Colebrook factor and derivative. Single precision form.
 *
 * @param re Reynolds number
 * @param relRoughness relative roughness
 * @return factor and derivative
 */
fun colebrookFrictionFactor(re: Float, relRoughness: Float): FloatArray = FluidNetwork.colebrookFrictionFactor(re, relRoughness)

/**
 * Hazen-Williams loss and derivative.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param c Hazen-Williams coefficient
 * @return loss in m and derivative
 */
fun hazenWilliamsLoss(q: Double, length: Double, diameter: Double, c: Double): DoubleArray = FluidNetwork.hazenWilliamsLoss(q, length, diameter, c)

/**
 * Hazen-Williams loss and derivative. Single precision form.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param c Hazen-Williams coefficient
 * @return loss in m and derivative
 */
fun hazenWilliamsLoss(q: Float, length: Float, diameter: Float, c: Float): FloatArray = FluidNetwork.hazenWilliamsLoss(q, length, diameter, c)

/**
 * Manning loss and derivative.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param n Manning coefficient
 * @return loss in m and derivative
 */
fun manningLoss(q: Double, length: Double, diameter: Double, n: Double): DoubleArray = FluidNetwork.manningLoss(q, length, diameter, n)

/**
 * Manning loss and derivative. Single precision form.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param n Manning coefficient
 * @return loss in m and derivative
 */
fun manningLoss(q: Float, length: Float, diameter: Float, n: Float): FloatArray = FluidNetwork.manningLoss(q, length, diameter, n)

/**
 * Minor loss and derivative.
 *
 * @param q flow in m^3/s
 * @param diameter pipe diameter in m
 * @param k loss coefficient
 * @return loss in m and derivative
 */
fun minorLoss(q: Double, diameter: Double, k: Double): DoubleArray = FluidNetwork.minorLoss(q, diameter, k)

/**
 * Minor loss and derivative. Single precision form.
 *
 * @param q flow in m^3/s
 * @param diameter pipe diameter in m
 * @param k loss coefficient
 * @return loss in m and derivative
 */
fun minorLoss(q: Float, diameter: Float, k: Float): FloatArray = FluidNetwork.minorLoss(q, diameter, k)

/**
 * Hazen-Williams loss in the rounded form and derivative.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param c Hazen-Williams coefficient
 * @return loss in m and derivative
 */
fun hazenWilliamsLossRhw(q: Double, length: Double, diameter: Double, c: Double): DoubleArray = FluidNetwork.hazenWilliamsLossRhw(q, length, diameter, c)

/**
 * Hazen-Williams loss in the rounded form and derivative. Single precision form.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param c Hazen-Williams coefficient
 * @return loss in m and derivative
 */
fun hazenWilliamsLossRhw(q: Float, length: Float, diameter: Float, c: Float): FloatArray = FluidNetwork.hazenWilliamsLossRhw(q, length, diameter, c)

/**
 * Darcy-Weisbach loss with Colebrook-White and derivative.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param roughness roughness in m
 * @param viscosity kinematic viscosity in m^2/s
 * @return loss in m and derivative
 */
fun darcyWeisbachLossCw(q: Double, length: Double, diameter: Double, roughness: Double, viscosity: Double): DoubleArray = FluidNetwork.darcyWeisbachLossCw(q, length, diameter, roughness, viscosity)

/**
 * Darcy-Weisbach loss with Colebrook-White and derivative. Single precision form.
 *
 * @param q flow in m^3/s
 * @param length pipe length in m
 * @param diameter pipe diameter in m
 * @param roughness roughness in m
 * @param viscosity kinematic viscosity in m^2/s
 * @return loss in m and derivative
 */
fun darcyWeisbachLossCw(q: Float, length: Float, diameter: Float, roughness: Float, viscosity: Float): FloatArray = FluidNetwork.darcyWeisbachLossCw(q, length, diameter, roughness, viscosity)

/**
 * Pump curve [h0, r, c] from one point.
 *
 * @param flow flow in m^3/s
 * @param head head in m
 * @return the three curve values
 */
fun pumpCurveOnePoint(flow: Double, head: Double): DoubleArray = FluidNetwork.pumpCurveOnePoint(flow, head)

/**
 * Pump curve [h0, r, c] from one point. Single precision form.
 *
 * @param flow flow in m^3/s
 * @param head head in m
 * @return the three curve values
 */
fun pumpCurveOnePoint(flow: Float, head: Float): FloatArray = FluidNetwork.pumpCurveOnePoint(flow, head)

/**
 * Pump curve [h0, r, c] from three [flow, head] points.
 *
 * @param points six values: flow and head of three points
 * @return the three curve values
 */
fun pumpCurveThreePoints(points: DoubleArray): DoubleArray = FluidNetwork.pumpCurveThreePoints(points)

/**
 * Pump curve [h0, r, c] from three [flow, head] points. Single precision form.
 *
 * @param points six values: flow and head of three points
 * @return the three curve values
 */
fun pumpCurveThreePoints(points: FloatArray): FloatArray = FluidNetwork.pumpCurveThreePoints(points)

/**
 * Pump gain and derivative.
 *
 * @param curve the three curve values
 * @param speed relative speed
 * @param q flow in m^3/s
 * @return gain and derivative
 */
fun pumpGain(curve: DoubleArray, speed: Double, q: Double): DoubleArray = FluidNetwork.pumpGain(curve, speed, q)

/**
 * Pump gain and derivative. Single precision form.
 *
 * @param curve the three curve values
 * @param speed relative speed
 * @param q flow in m^3/s
 * @return gain and derivative
 */
fun pumpGain(curve: FloatArray, speed: Float, q: Float): FloatArray = FluidNetwork.pumpGain(curve, speed, q)

/**
 * Pump flow at a head and derivative.
 *
 * @param curve the three curve values
 * @param speed relative speed
 * @param head head in m
 * @return flow and derivative
 */
fun pumpFlowAtHead(curve: DoubleArray, speed: Double, head: Double): DoubleArray = FluidNetwork.pumpFlowAtHead(curve, speed, head)

/**
 * Pump flow at a head and derivative. Single precision form.
 *
 * @param curve the three curve values
 * @param speed relative speed
 * @param head head in m
 * @return flow and derivative
 */
fun pumpFlowAtHead(curve: FloatArray, speed: Float, head: Float): FloatArray = FluidNetwork.pumpFlowAtHead(curve, speed, head)

/**
 * Tank area in m^2.
 *
 * @param tank the tank
 * @return the area
 */
fun tankArea(tank: Tank): Double = FluidNetwork.tankArea(tank)

/**
 * Tank area in m^2. Single precision form.
 *
 * @param tank the tank
 * @return the area
 */
fun tankAreaF32(tank: Tank): Float = FluidNetwork.tankAreaF32(tank)

/**
 * Tank volume in m^3.
 *
 * @param tank the tank
 * @param level water level in m
 * @return the volume
 */
fun tankVolume(tank: Tank, level: Double): Double = FluidNetwork.tankVolume(tank, level)

/**
 * Tank volume in m^3. Single precision form.
 *
 * @param tank the tank
 * @param level water level in m
 * @return the volume
 */
fun tankVolume(tank: Tank, level: Float): Float = FluidNetwork.tankVolume(tank, level)

/**
 * Tank level after one step.
 *
 * @param tank the tank
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @param dt step in s
 * @return the new level
 */
fun tankStep(tank: Tank, level: Double, inflow: Double, dt: Double): Double = FluidNetwork.tankStep(tank, level, inflow, dt)

/**
 * Tank level after one step. Single precision form.
 *
 * @param tank the tank
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @param dt step in s
 * @return the new level
 */
fun tankStep(tank: Tank, level: Float, inflow: Float, dt: Float): Float = FluidNetwork.tankStep(tank, level, inflow, dt)

/**
 * Tank fill time in s.
 *
 * @param tank the tank
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @return the time
 */
fun tankFillTime(tank: Tank, level: Double, inflow: Double): Double = FluidNetwork.tankFillTime(tank, level, inflow)

/**
 * Tank fill time in s. Single precision form.
 *
 * @param tank the tank
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @return the time
 */
fun tankFillTime(tank: Tank, level: Float, inflow: Float): Float = FluidNetwork.tankFillTime(tank, level, inflow)

/**
 * Time to a level in a tank, LIN.
 *
 * @param tank the tank
 * @param level water level in m
 * @param target target level in m
 * @param inflow inflow in m^3/s
 * @return the time, and 1 when an event exists, else 0
 */
fun tankEventTimeLin(tank: Tank, level: Double, target: Double, inflow: Double): DoubleArray = FluidNetwork.tankEventTimeLin(tank, level, target, inflow)

/**
 * Time to a level in a tank, LIN. Single precision form.
 *
 * @param tank the tank
 * @param level water level in m
 * @param target target level in m
 * @param inflow inflow in m^3/s
 * @return the time, and 1 when an event exists, else 0
 */
fun tankEventTimeLin(tank: Tank, level: Float, target: Float, inflow: Float): FloatArray = FluidNetwork.tankEventTimeLin(tank, level, target, inflow)

/**
 * Pattern factor at a time.
 *
 * @param factors the pattern multipliers
 * @param step pattern step in s
 * @param time time in s
 * @return the factor
 */
fun patternFactor(factors: DoubleArray, step: Double, time: Double): Double = FluidNetwork.patternFactor(factors, step, time)

/**
 * Pattern factor at a time. Single precision form.
 *
 * @param factors the pattern multipliers
 * @param step pattern step in s
 * @param time time in s
 * @return the factor
 */
fun patternFactor(factors: FloatArray, step: Float, time: Float): Float = FluidNetwork.patternFactor(factors, step, time)

/**
 * Volume of a curve tank.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @return the volume
 */
fun curveTankVolume(curve: DoubleArray, level: Double): Double = FluidNetwork.curveTankVolume(curve, level)

/**
 * Volume of a curve tank. Single precision form.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @return the volume
 */
fun curveTankVolume(curve: FloatArray, level: Float): Float = FluidNetwork.curveTankVolume(curve, level)

/**
 * Level of a curve tank.
 *
 * @param curve level and volume pairs, flat
 * @param volume volume in m^3
 * @return the level
 */
fun curveTankLevel(curve: DoubleArray, volume: Double): Double = FluidNetwork.curveTankLevel(curve, volume)

/**
 * Level of a curve tank. Single precision form.
 *
 * @param curve level and volume pairs, flat
 * @param volume volume in m^3
 * @return the level
 */
fun curveTankLevel(curve: FloatArray, volume: Float): Float = FluidNetwork.curveTankLevel(curve, volume)

/**
 * Curve tank fill time in s.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @return the time
 */
fun curveTankFillTime(curve: DoubleArray, level: Double, inflow: Double): Double = FluidNetwork.curveTankFillTime(curve, level, inflow)

/**
 * Curve tank fill time in s. Single precision form.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @return the time
 */
fun curveTankFillTime(curve: FloatArray, level: Float, inflow: Float): Float = FluidNetwork.curveTankFillTime(curve, level, inflow)

/**
 * Curve tank level after one step.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @param dt step in s
 * @return the new level
 */
fun curveTankStep(curve: DoubleArray, level: Double, inflow: Double, dt: Double): Double = FluidNetwork.curveTankStep(curve, level, inflow, dt)

/**
 * Curve tank level after one step. Single precision form.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @param inflow inflow in m^3/s
 * @param dt step in s
 * @return the new level
 */
fun curveTankStep(curve: FloatArray, level: Float, inflow: Float, dt: Float): Float = FluidNetwork.curveTankStep(curve, level, inflow, dt)

/**
 * Time to a level in a curve tank, LIN.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @param target target level in m
 * @param inflow inflow in m^3/s
 * @return the time, and 1 when an event exists, else 0
 */
fun curveTankEventTimeLin(curve: DoubleArray, level: Double, target: Double, inflow: Double): DoubleArray = FluidNetwork.curveTankEventTimeLin(curve, level, target, inflow)

/**
 * Time to a level in a curve tank, LIN. Single precision form.
 *
 * @param curve level and volume pairs, flat
 * @param level water level in m
 * @param target target level in m
 * @param inflow inflow in m^3/s
 * @return the time, and 1 when an event exists, else 0
 */
fun curveTankEventTimeLin(curve: FloatArray, level: Float, target: Float, inflow: Float): FloatArray = FluidNetwork.curveTankEventTimeLin(curve, level, target, inflow)

/**
 * Shortened step.
 *
 * @param dt step in s
 * @param event time to the event in s
 * @param hasEvent true when the event exists
 * @return the step
 */
fun eventStep(dt: Double, event: Double, hasEvent: Boolean): Double = FluidNetwork.eventStep(dt, event, hasEvent)

/**
 * Shortened step. Single precision form.
 *
 * @param dt step in s
 * @param event time to the event in s
 * @param hasEvent true when the event exists
 * @return the step
 */
fun eventStep(dt: Float, event: Float, hasEvent: Boolean): Float = FluidNetwork.eventStep(dt, event, hasEvent)

/**
 * Water quality: flow-weighted concentration at a node.
 *
 * @param flows flows
 * @param concs concentrations, as many as flows
 * @return the concentration
 */
fun nodeMix(flows: DoubleArray, concs: DoubleArray): Double = FluidNetwork.nodeMix(flows, concs)

/**
 * Water quality: flow-weighted concentration at a node. Single precision form.
 *
 * @param flows flows
 * @param concs concentrations, as many as flows
 * @return the concentration
 */
fun nodeMix(flows: FloatArray, concs: FloatArray): Float = FluidNetwork.nodeMix(flows, concs)

/**
 * Water quality: FIFO tank outflow concentration.
 *
 * @param volumes layer volumes
 * @param concs layer concentrations, as many as volumes
 * @param outVolume outflow volume
 * @return the concentration
 */
fun tankFifoOutflow(volumes: DoubleArray, concs: DoubleArray, outVolume: Double): Double = FluidNetwork.tankFifoOutflow(volumes, concs, outVolume)

/**
 * Water quality: FIFO tank outflow concentration. Single precision form.
 *
 * @param volumes layer volumes
 * @param concs layer concentrations, as many as volumes
 * @param outVolume outflow volume
 * @return the concentration
 */
fun tankFifoOutflow(volumes: FloatArray, concs: FloatArray, outVolume: Float): Float = FluidNetwork.tankFifoOutflow(volumes, concs, outVolume)

/**
 * Water quality: LIFO tank outflow concentration.
 *
 * @param volumes layer volumes
 * @param concs layer concentrations, as many as volumes
 * @param outVolume outflow volume
 * @return the concentration
 */
fun tankLifoOutflow(volumes: DoubleArray, concs: DoubleArray, outVolume: Double): Double = FluidNetwork.tankLifoOutflow(volumes, concs, outVolume)

/**
 * Water quality: LIFO tank outflow concentration. Single precision form.
 *
 * @param volumes layer volumes
 * @param concs layer concentrations, as many as volumes
 * @param outVolume outflow volume
 * @return the concentration
 */
fun tankLifoOutflow(volumes: FloatArray, concs: FloatArray, outVolume: Float): Float = FluidNetwork.tankLifoOutflow(volumes, concs, outVolume)

/**
 * Core solve scratch length.
 *
 * @param junctions junction count
 * @param pipes pipe count
 * @return the length
 */
fun workLen(junctions: Long, pipes: Long): Long = FluidNetwork.workLen(junctions, pipes)

/**
 * Core solve scratch length. Single precision form.
 *
 * @param junctions junction count
 * @param pipes pipe count
 * @return the length
 */
fun workLenF32(junctions: Long, pipes: Long): Long = FluidNetwork.workLenF32(junctions, pipes)

/**
 * Flow unit factor in m^3/s per file unit; codes 0 through 9.
 *
 * @param units flow unit code
 * @return the factor
 */
fun flowUnitFactor(units: Int): Double = FluidNetwork.flowUnitFactor(units)

/**
 * Flow unit factor in m^3/s per file unit; codes 0 through 9. Single precision form.
 *
 * @param units flow unit code
 * @return the factor
 */
fun flowUnitFactorF32(units: Int): Float = FluidNetwork.flowUnitFactorF32(units)

/**
 * Length factor in m per file length unit; flow unit codes 0 through 9.
 *
 * @param units flow unit code
 * @return the factor
 */
fun inpLengthFactor(units: Int): Double = FluidNetwork.inpLengthFactor(units)

/**
 * Length factor in m per file length unit; flow unit codes 0 through 9. Single precision form.
 *
 * @param units flow unit code
 * @return the factor
 */
fun inpLengthFactorF32(units: Int): Float = FluidNetwork.inpLengthFactorF32(units)

/**
 * Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9.
 *
 * @param units flow unit code
 * @return the factor
 */
fun inpDiameterFactor(units: Int): Double = FluidNetwork.inpDiameterFactor(units)

/**
 * Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9. Single precision form.
 *
 * @param units flow unit code
 * @return the factor
 */
fun inpDiameterFactorF32(units: Int): Float = FluidNetwork.inpDiameterFactorF32(units)

/**
 * Counts the sections of an input text.
 *
 * @param text the input text
 * @return the counts
 */
fun inpCounts(text: String): InpCounts = FluidNetwork.inpCounts(text)

/**
 * Counts the sections of an input text with the single precision library function.
 *
 * @param text the input text
 * @return the counts
 */
fun inpCountsF32(text: String): InpCounts = FluidNetwork.inpCountsF32(text)

/**
 * Reads the TIMES section in seconds.
 *
 * @param text the input text
 * @return the times
 */
fun inpTimesRead(text: String): InpTimes = FluidNetwork.inpTimesRead(text)

/**
 * Reads the TIMES section in seconds with the single precision library function.
 *
 * @param text the input text
 * @return the times
 */
fun inpTimesReadF32(text: String): InpTimes = FluidNetwork.inpTimesReadF32(text)

/**
 * Reads the multipliers of a pattern.
 *
 * @param text the input text
 * @param id the pattern id
 * @param capacity the most values to read
 * @return the multipliers
 */
fun inpPatternRead(text: String, id: String, capacity: Int): DoubleArray = FluidNetwork.inpPatternRead(text, id, capacity)

/**
 * Reads the multipliers of a pattern with the single precision library function.
 *
 * @param text the input text
 * @param id the pattern id
 * @param capacity the most values to read
 * @return the multipliers
 */
fun inpPatternReadF32(text: String, id: String, capacity: Int): FloatArray = FluidNetwork.inpPatternReadF32(text, id, capacity)

/**
 * Reads the points of a curve.
 *
 * @param text the input text
 * @param id the curve id
 * @param capacity the most points to read
 * @return the points as a flat array of x and y pairs
 */
fun inpCurveRead(text: String, id: String, capacity: Int): DoubleArray = FluidNetwork.inpCurveRead(text, id, capacity)

/**
 * Reads the points of a curve with the single precision library function.
 *
 * @param text the input text
 * @param id the curve id
 * @param capacity the most points to read
 * @return the points as a flat array of x and y pairs
 */
fun inpCurveReadF32(text: String, id: String, capacity: Int): FloatArray = FluidNetwork.inpCurveReadF32(text, id, capacity)

/**
 * Reads pump `index` of the PUMPS section.
 *
 * @param text the input text
 * @param index the pump index, from 0
 * @return the pump, or empty when the section has no such pump
 */
fun inpPumpRead(text: String, index: Long): InpPump? = FluidNetwork.inpPumpRead(text, index).orElse(null)

/**
 * Reads pump `index` of the PUMPS section with the single precision library function.
 *
 * @param text the input text
 * @param index the pump index, from 0
 * @return the pump, or empty when the section has no such pump
 */
fun inpPumpReadF32(text: String, index: Long): InpPump? = FluidNetwork.inpPumpReadF32(text, index).orElse(null)

/**
 * Reads valve `index` of the VALVES section.
 *
 * @param text the input text
 * @param index the valve index, from 0
 * @return the valve, or empty when the section has no such valve
 */
fun inpValveRead(text: String, index: Long): InpValve? = FluidNetwork.inpValveRead(text, index).orElse(null)

/**
 * Reads valve `index` of the VALVES section with the single precision library function.
 *
 * @param text the input text
 * @param index the valve index, from 0
 * @return the valve, or empty when the section has no such valve
 */
fun inpValveReadF32(text: String, index: Long): InpValve? = FluidNetwork.inpValveReadF32(text, index).orElse(null)

/**
 * Applies the simple controls and the rules at a time. `links` holds an open flag and a setting for
 * each link and changes only when the call succeeds.
 *
 * @param elevations junction elevations
 * @param fixed fixed heads
 * @param simple simple controls, flat
 * @param rules rules, flat
 * @param previous the previous time, used when `hasPrevious` is true
 * @param hasPrevious true when `previous` is given
 * @param time the time in s
 * @param links the open and setting pairs, changed in place
 * @return true when a link changed
 */
fun controlsApplyTime(elevations: DoubleArray, fixed: DoubleArray, simple: DoubleArray, rules: DoubleArray, previous: Double, hasPrevious: Boolean, time: Double, links: DoubleArray): Boolean = FluidNetwork.controlsApplyTime(elevations, fixed, simple, rules, previous, hasPrevious, time, links)

/**
 * Single precision form of `controlsApplyTime(double[], double[], double[], double[], double, boolean, double, double[])`.
 *
 * @param elevations junction elevations
 * @param fixed fixed heads
 * @param simple simple controls, flat
 * @param rules rules, flat
 * @param previous the previous time, used when `hasPrevious` is true
 * @param hasPrevious true when `previous` is given
 * @param time the time in s
 * @param links the open and setting pairs, changed in place
 * @return true when a link changed
 */
fun controlsApplyTime(elevations: FloatArray, fixed: FloatArray, simple: FloatArray, rules: FloatArray, previous: Float, hasPrevious: Boolean, time: Float, links: FloatArray): Boolean = FluidNetwork.controlsApplyTime(elevations, fixed, simple, rules, previous, hasPrevious, time, links)

/**
 * Applies the simple controls and the rules to the junction heads.
 *
 * @param elevations junction elevations
 * @param fixed fixed heads
 * @param simple simple controls, flat
 * @param rules rules, flat
 * @param heads junction heads
 * @param links the open and setting pairs, changed in place
 * @return true when a link changed
 */
fun controlsApplyPressure(elevations: DoubleArray, fixed: DoubleArray, simple: DoubleArray, rules: DoubleArray, heads: DoubleArray, links: DoubleArray): Boolean = FluidNetwork.controlsApplyPressure(elevations, fixed, simple, rules, heads, links)

/**
 * Single precision form of `controlsApplyPressure(double[], double[], double[], double[], double[], double[])`.
 *
 * @param elevations junction elevations
 * @param fixed fixed heads
 * @param simple simple controls, flat
 * @param rules rules, flat
 * @param heads junction heads
 * @param links the open and setting pairs, changed in place
 * @return true when a link changed
 */
fun controlsApplyPressure(elevations: FloatArray, fixed: FloatArray, simple: FloatArray, rules: FloatArray, heads: FloatArray, links: FloatArray): Boolean = FluidNetwork.controlsApplyPressure(elevations, fixed, simple, rules, heads, links)

/**
 * Applies the rules to the heads and the time. `links` is read; `next` gets the new pairs.
 *
 * @param elevations junction elevations
 * @param fixed fixed heads
 * @param simple simple controls, flat
 * @param rules rules, flat
 * @param heads junction heads
 * @param time the time in s
 * @param links the present open and setting pairs
 * @param next receives the new open and setting pairs; same length as `links`
 * @return true when a link changed
 */
fun controlsApplyRules(elevations: DoubleArray, fixed: DoubleArray, simple: DoubleArray, rules: DoubleArray, heads: DoubleArray, time: Double, links: DoubleArray, next: DoubleArray): Boolean = FluidNetwork.controlsApplyRules(elevations, fixed, simple, rules, heads, time, links, next)

/**
 * Single precision form of `controlsApplyRules(double[], double[], double[], double[], double[], double, double[], double[])`.
 *
 * @param elevations junction elevations
 * @param fixed fixed heads
 * @param simple simple controls, flat
 * @param rules rules, flat
 * @param heads junction heads
 * @param time the time in s
 * @param links the present open and setting pairs
 * @param next receives the new open and setting pairs; same length as `links`
 * @return true when a link changed
 */
fun controlsApplyRules(elevations: FloatArray, fixed: FloatArray, simple: FloatArray, rules: FloatArray, heads: FloatArray, time: Float, links: FloatArray, next: FloatArray): Boolean = FluidNetwork.controlsApplyRules(elevations, fixed, simple, rules, heads, time, links, next)

/**
 * Pipe loss and derivative.
 *
 * @param law the loss law
 * @param pipe the pipe
 * @param q flow in m^3/s
 * @return loss in m and derivative
 */
fun pipeLoss(law: Law, pipe: Pipe, q: Double): DoubleArray = FluidNetwork.pipeLoss(law, pipe, q)

/**
 * Pipe loss and derivative, single precision form.
 *
 * @param law the loss law
 * @param pipe the pipe
 * @param q flow in m^3/s
 * @return loss in m and derivative
 */
fun pipeLoss(law: Law, pipe: Pipe, q: Float): FloatArray = FluidNetwork.pipeLoss(law, pipe, q)

/**
 * Sparse conjugate gradient solve of A x = b for a symmetric positive definite matrix in CSR form.
 *
 * @param rowPtr the row pointers, one more than the rows
 * @param col the column of each value
 * @param val the values
 * @param b the right side
 * @param tol the tolerance
 * @param maxIter the most iterations
 * @return the solution and the iteration count
 */
fun sparsePcgSolve(rowPtr: LongArray, col: LongArray, `val`: DoubleArray, b: DoubleArray, tol: Double, maxIter: Long): PcgResult = FluidNetwork.sparsePcgSolve(rowPtr, col, `val`, b, tol, maxIter)

/**
 * Sparse conjugate gradient solve, single precision form.
 *
 * @param rowPtr the row pointers, one more than the rows
 * @param col the column of each value
 * @param val the values
 * @param b the right side
 * @param tol the tolerance
 * @param maxIter the most iterations
 * @return the solution and the iteration count
 */
fun sparsePcgSolve(rowPtr: LongArray, col: LongArray, `val`: FloatArray, b: FloatArray, tol: Float, maxIter: Long): PcgResultF32 = FluidNetwork.sparsePcgSolve(rowPtr, col, `val`, b, tol, maxIter)

/**
 * Measured-input form of reynolds, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param viscosity measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun reynolds(q: Measured, diameter: Measured, viscosity: Measured): Uncertain = FluidNetwork.reynolds(q, diameter, viscosity)

/**
 * Array form of reynolds with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun reynoldsPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.reynoldsPropagate(values, stdDevs, corr)

/**
 * Measured-input form of darcyFrictionFactor, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param re measured input, same unit as the plain call
 * @param relRoughness measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun darcyFrictionFactor(re: Measured, relRoughness: Measured): Uncertain = FluidNetwork.darcyFrictionFactor(re, relRoughness)

/**
 * Array form of darcyFrictionFactor with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun darcyFrictionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.darcyFrictionFactorPropagate(values, stdDevs, corr)

/**
 * Measured-input form of colebrookFrictionFactor, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param re measured input, same unit as the plain call
 * @param relRoughness measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun colebrookFrictionFactor(re: Measured, relRoughness: Measured): Array<Uncertain> = FluidNetwork.colebrookFrictionFactor(re, relRoughness)

/**
 * Array form of colebrookFrictionFactor with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun colebrookFrictionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.colebrookFrictionFactorPropagate(values, stdDevs, corr)

/**
 * Measured-input form of churchillFrictionFactor, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param re measured input, same unit as the plain call
 * @param relRoughness measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun churchillFrictionFactor(re: Measured, relRoughness: Measured): Uncertain = FluidNetwork.churchillFrictionFactor(re, relRoughness)

/**
 * Array form of churchillFrictionFactor with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun churchillFrictionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.churchillFrictionFactorPropagate(values, stdDevs, corr)

/**
 * Measured-input form of haalandFrictionFactor, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param re measured input, same unit as the plain call
 * @param relRoughness measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun haalandFrictionFactor(re: Measured, relRoughness: Measured): Uncertain = FluidNetwork.haalandFrictionFactor(re, relRoughness)

/**
 * Array form of haalandFrictionFactor with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun haalandFrictionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.haalandFrictionFactorPropagate(values, stdDevs, corr)

/**
 * Measured-input form of darcyWeisbachLoss, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param roughness measured input, same unit as the plain call
 * @param viscosity measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun darcyWeisbachLoss(q: Measured, length: Measured, diameter: Measured, roughness: Measured, viscosity: Measured): Array<Uncertain> = FluidNetwork.darcyWeisbachLoss(q, length, diameter, roughness, viscosity)

/**
 * Array form of darcyWeisbachLoss with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun darcyWeisbachLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.darcyWeisbachLossPropagate(values, stdDevs, corr)

/**
 * Measured-input form of emitterFlow, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param coefficient measured input, same unit as the plain call
 * @param exponent measured input, same unit as the plain call
 * @param pressure measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun emitterFlow(coefficient: Measured, exponent: Measured, pressure: Measured): Array<Uncertain> = FluidNetwork.emitterFlow(coefficient, exponent, pressure)

/**
 * Array form of emitterFlow with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun emitterFlowPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.emitterFlowPropagate(values, stdDevs, corr)

/**
 * Measured-input form of pressureDemand, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param required measured input, same unit as the plain call
 * @param pMin measured input, same unit as the plain call
 * @param pRequired measured input, same unit as the plain call
 * @param pressure measured input, same unit as the plain call
 * @param exponent measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun pressureDemand(required: Measured, pMin: Measured, pRequired: Measured, pressure: Measured, exponent: Measured): Array<Uncertain> = FluidNetwork.pressureDemand(required, pMin, pRequired, pressure, exponent)

/**
 * Array form of pressureDemand with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun pressureDemandPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.pressureDemandPropagate(values, stdDevs, corr)

/**
 * Measured-input form of hazenWilliamsResistance, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param c measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun hazenWilliamsResistance(length: Measured, diameter: Measured, c: Measured): Uncertain = FluidNetwork.hazenWilliamsResistance(length, diameter, c)

/**
 * Array form of hazenWilliamsResistance with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun hazenWilliamsResistancePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.hazenWilliamsResistancePropagate(values, stdDevs, corr)

/**
 * Measured-input form of hazenWilliamsLoss, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param c measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun hazenWilliamsLoss(q: Measured, length: Measured, diameter: Measured, c: Measured): Array<Uncertain> = FluidNetwork.hazenWilliamsLoss(q, length, diameter, c)

/**
 * Array form of hazenWilliamsLoss with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun hazenWilliamsLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.hazenWilliamsLossPropagate(values, stdDevs, corr)

/**
 * Measured-input form of manningLoss, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param n measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun manningLoss(q: Measured, length: Measured, diameter: Measured, n: Measured): Array<Uncertain> = FluidNetwork.manningLoss(q, length, diameter, n)

/**
 * Array form of manningLoss with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun manningLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.manningLossPropagate(values, stdDevs, corr)

/**
 * Measured-input form of minorLoss, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param k measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun minorLoss(q: Measured, diameter: Measured, k: Measured): Array<Uncertain> = FluidNetwork.minorLoss(q, diameter, k)

/**
 * Array form of minorLoss with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun minorLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.minorLossPropagate(values, stdDevs, corr)

/**
 * Measured-input form of pumpCurveOnePoint, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param flow measured input, same unit as the plain call
 * @param head measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun pumpCurveOnePoint(flow: Measured, head: Measured): Array<Uncertain> = FluidNetwork.pumpCurveOnePoint(flow, head)

/**
 * Array form of pumpCurveOnePoint with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun pumpCurveOnePointPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.pumpCurveOnePointPropagate(values, stdDevs, corr)

/**
 * Measured-input form of bulkDecay, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param c0 measured input, same unit as the plain call
 * @param k measured input, same unit as the plain call
 * @param time measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun bulkDecay(c0: Measured, k: Measured, time: Measured): Uncertain = FluidNetwork.bulkDecay(c0, k, time)

/**
 * Array form of bulkDecay with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun bulkDecayPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.bulkDecayPropagate(values, stdDevs, corr)

/**
 * Measured-input form of wallRateFirstOrder, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param kw measured input, same unit as the plain call
 * @param kf measured input, same unit as the plain call
 * @param radius measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun wallRateFirstOrder(kw: Measured, kf: Measured, radius: Measured): Uncertain = FluidNetwork.wallRateFirstOrder(kw, kf, radius)

/**
 * Array form of wallRateFirstOrder with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun wallRateFirstOrderPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.wallRateFirstOrderPropagate(values, stdDevs, corr)

/**
 * Measured-input form of pipeTravelTime, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param flow measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun pipeTravelTime(length: Measured, diameter: Measured, flow: Measured): Uncertain = FluidNetwork.pipeTravelTime(length, diameter, flow)

/**
 * Array form of pipeTravelTime with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun pipeTravelTimePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.pipeTravelTimePropagate(values, stdDevs, corr)

/**
 * Measured-input form of pipeStepOutletLag, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param cOld measured input, same unit as the plain call
 * @param cNew measured input, same unit as the plain call
 * @param k measured input, same unit as the plain call
 * @param travelTime measured input, same unit as the plain call
 * @param time measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun pipeStepOutletLag(cOld: Measured, cNew: Measured, k: Measured, travelTime: Measured, time: Measured): Uncertain = FluidNetwork.pipeStepOutletLag(cOld, cNew, k, travelTime, time)

/**
 * Array form of pipeStepOutletLag with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun pipeStepOutletLagPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.pipeStepOutletLagPropagate(values, stdDevs, corr)

/**
 * Measured-input form of tankCmixStep, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param volume measured input, same unit as the plain call
 * @param conc measured input, same unit as the plain call
 * @param cIn measured input, same unit as the plain call
 * @param inflow measured input, same unit as the plain call
 * @param outflow measured input, same unit as the plain call
 * @param dt measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun tankCmixStep(volume: Measured, conc: Measured, cIn: Measured, inflow: Measured, outflow: Measured, dt: Measured): Uncertain = FluidNetwork.tankCmixStep(volume, conc, cIn, inflow, outflow, dt)

/**
 * Array form of tankCmixStep with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun tankCmixStepPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.tankCmixStepPropagate(values, stdDevs, corr)

/**
 * Measured-input form of hazenWilliamsLossRhw, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param c measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun hazenWilliamsLossRhw(q: Measured, length: Measured, diameter: Measured, c: Measured): Array<Uncertain> = FluidNetwork.hazenWilliamsLossRhw(q, length, diameter, c)

/**
 * Array form of hazenWilliamsLossRhw with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun hazenWilliamsLossRhwPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.hazenWilliamsLossRhwPropagate(values, stdDevs, corr)

/**
 * Measured-input form of darcyWeisbachLossCw, with independent inputs. The standard deviation of each input is in the
 * unit of that input.
 *
 * @param q measured input, same unit as the plain call
 * @param length measured input, same unit as the plain call
 * @param diameter measured input, same unit as the plain call
 * @param roughness measured input, same unit as the plain call
 * @param viscosity measured input, same unit as the plain call
 * @return the result with its standard deviation, gradient and warnings
 * @throws FluidNetworkException when the library reports an error
 */
fun darcyWeisbachLossCw(q: Measured, length: Measured, diameter: Measured, roughness: Measured, viscosity: Measured): Array<Uncertain> = FluidNetwork.darcyWeisbachLossCw(q, length, diameter, roughness, viscosity)

/**
 * Array form of darcyWeisbachLossCw with uncertainty. The inputs are in the plain-call order.
 *
 * @param values nominal values
 * @param stdDevs standard deviations, one for each value, each in the unit of its input
 * @param corr correlation matrix (row by row), or null for independent inputs
 * @return one result for each output
 * @throws FluidNetworkException when the library reports an error
 */
fun darcyWeisbachLossCwPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = FluidNetwork.darcyWeisbachLossCwPropagate(values, stdDevs, corr)
