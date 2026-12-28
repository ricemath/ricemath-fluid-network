// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidNetwork

/// Emitter flow in m^3/s and derivative per m of pressure head.
public func emitterFlow(_ coefficient: Double, _ exponent: Double, _ pressure: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_emitter_flow(coefficient, exponent, pressure, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Emitter flow in m^3/s and derivative per m of pressure head.
public func emitterFlow(_ coefficient: Float, _ exponent: Float, _ pressure: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_emitter_flow_f32(coefficient, exponent, pressure, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Pressure demand and derivative.
public func pressureDemand(_ required: Double, _ pMin: Double, _ pRequired: Double, _ pressure: Double, _ exponent: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_pressure_demand(required, pMin, pRequired, pressure, exponent, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Pressure demand and derivative.
public func pressureDemand(_ required: Float, _ pMin: Float, _ pRequired: Float, _ pressure: Float, _ exponent: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_pressure_demand_f32(required, pMin, pRequired, pressure, exponent, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Reynolds number.
public func reynolds(_ q: Double, _ diameter: Double, _ viscosity: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_reynolds(q, diameter, viscosity, &out, &detail)
    try check(code, detail)
    return out
}

/// Reynolds number.
public func reynolds(_ q: Float, _ diameter: Float, _ viscosity: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_reynolds_f32(q, diameter, viscosity, &out, &detail)
    try check(code, detail)
    return out
}

/// Darcy friction factor.
public func darcyFrictionFactor(_ re: Double, _ relRoughness: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_darcy_friction_factor(re, relRoughness, &out, &detail)
    try check(code, detail)
    return out
}

/// Darcy friction factor.
public func darcyFrictionFactor(_ re: Float, _ relRoughness: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_darcy_friction_factor_f32(re, relRoughness, &out, &detail)
    try check(code, detail)
    return out
}

/// Darcy-Weisbach loss and derivative.
public func darcyWeisbachLoss(_ q: Double, _ length: Double, _ diameter: Double, _ roughness: Double, _ viscosity: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_darcy_weisbach_loss(q, length, diameter, roughness, viscosity, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Darcy-Weisbach loss and derivative.
public func darcyWeisbachLoss(_ q: Float, _ length: Float, _ diameter: Float, _ roughness: Float, _ viscosity: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_darcy_weisbach_loss_f32(q, length, diameter, roughness, viscosity, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Colebrook factor and derivative.
public func colebrookFrictionFactor(_ re: Double, _ relRoughness: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_colebrook_friction_factor(re, relRoughness, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Colebrook factor and derivative.
public func colebrookFrictionFactor(_ re: Float, _ relRoughness: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_colebrook_friction_factor_f32(re, relRoughness, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Churchill friction factor.
public func churchillFrictionFactor(_ re: Double, _ relRoughness: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_churchill_friction_factor(re, relRoughness, &out, &detail)
    try check(code, detail)
    return out
}

/// Churchill friction factor.
public func churchillFrictionFactor(_ re: Float, _ relRoughness: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_churchill_friction_factor_f32(re, relRoughness, &out, &detail)
    try check(code, detail)
    return out
}

/// Haaland friction factor.
public func haalandFrictionFactor(_ re: Double, _ relRoughness: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_haaland_friction_factor(re, relRoughness, &out, &detail)
    try check(code, detail)
    return out
}

/// Haaland friction factor.
public func haalandFrictionFactor(_ re: Float, _ relRoughness: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_haaland_friction_factor_f32(re, relRoughness, &out, &detail)
    try check(code, detail)
    return out
}

/// Hazen-Williams resistance.
public func hazenWilliamsResistance(_ length: Double, _ diameter: Double, _ c: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_hazen_williams_resistance(length, diameter, c, &out, &detail)
    try check(code, detail)
    return out
}

/// Hazen-Williams resistance.
public func hazenWilliamsResistance(_ length: Float, _ diameter: Float, _ c: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_hazen_williams_resistance_f32(length, diameter, c, &out, &detail)
    try check(code, detail)
    return out
}

/// Hazen-Williams loss and derivative.
public func hazenWilliamsLoss(_ q: Double, _ length: Double, _ diameter: Double, _ c: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_hazen_williams_loss(q, length, diameter, c, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Hazen-Williams loss and derivative.
public func hazenWilliamsLoss(_ q: Float, _ length: Float, _ diameter: Float, _ c: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_hazen_williams_loss_f32(q, length, diameter, c, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Core solve scratch length; rejects count overflow.
public func workLen(_ junctions: Int, _ pipes: Int) throws -> Int {
    var out: Int = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_work_len(junctions, pipes, &out, &detail)
    try check(code, detail)
    return out
}

/// Core solve scratch length; rejects count overflow.
public func workLenF32(_ junctions: Int, _ pipes: Int) throws -> Int {
    var out: Int = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_work_len_f32(junctions, pipes, &out, &detail)
    try check(code, detail)
    return out
}

/// Flow unit factor in m^3/s per file unit; codes 0 through 9 follow `FlowUnits`.
public func flowUnitFactor(_ units: Int32) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_flow_unit_factor(units, &out, &detail)
    try check(code, detail)
    return out
}

/// Flow unit factor in m^3/s per file unit; codes 0 through 9 follow `FlowUnits`.
public func flowUnitFactorF32(_ units: Int32) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_flow_unit_factor_f32(units, &out, &detail)
    try check(code, detail)
    return out
}

/// Manning loss and derivative.
public func manningLoss(_ q: Double, _ length: Double, _ diameter: Double, _ n: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_manning_loss(q, length, diameter, n, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Manning loss and derivative.
public func manningLoss(_ q: Float, _ length: Float, _ diameter: Float, _ n: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_manning_loss_f32(q, length, diameter, n, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Minor loss and derivative.
public func minorLoss(_ q: Double, _ diameter: Double, _ k: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_minor_loss(q, diameter, k, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Minor loss and derivative.
public func minorLoss(_ q: Float, _ diameter: Float, _ k: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_minor_loss_f32(q, diameter, k, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Pump curve `[h0, r, c]` from one point.
public func pumpCurveOnePoint(_ flow: Double, _ head: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 3)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_pump_curve_one_point(flow, head, outP.baseAddress!.assumingMemoryBound(to: (Double, Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Pump curve `[h0, r, c]` from one point.
public func pumpCurveOnePoint(_ flow: Float, _ head: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 3)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_pump_curve_one_point_f32(flow, head, outP.baseAddress!.assumingMemoryBound(to: (Float, Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Pump curve `[h0, r, c]` from three `[flow, head]` points.
public func pumpCurveThreePoints(_ points: [Double]) throws -> [Double] {
    guard points.count == 6 else { throw lengthError(1, expected: 6, found: points.count, field: "points") }
    var out = [Double](repeating: 0, count: 3)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(points) { pointsP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_pump_curve_three_points(UnsafeRawPointer(pointsP).assumingMemoryBound(to: ((Double, Double), (Double, Double), (Double, Double)).self), outP.baseAddress!.assumingMemoryBound(to: (Double, Double, Double).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Pump curve `[h0, r, c]` from three `[flow, head]` points.
public func pumpCurveThreePoints(_ points: [Float]) throws -> [Float] {
    guard points.count == 6 else { throw lengthError(1, expected: 6, found: points.count, field: "points") }
    var out = [Float](repeating: 0, count: 3)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(points) { pointsP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_pump_curve_three_points_f32(UnsafeRawPointer(pointsP).assumingMemoryBound(to: ((Float, Float), (Float, Float), (Float, Float)).self), outP.baseAddress!.assumingMemoryBound(to: (Float, Float, Float).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Pump gain and derivative.
public func pumpGain(_ curve: [Double], _ speed: Double, _ q: Double) throws -> [Double] {
    guard curve.count == 3 else { throw lengthError(1, expected: 3, found: curve.count, field: "curve") }
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_pump_gain(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double, Double).self), speed, q, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Pump gain and derivative.
public func pumpGain(_ curve: [Float], _ speed: Float, _ q: Float) throws -> [Float] {
    guard curve.count == 3 else { throw lengthError(1, expected: 3, found: curve.count, field: "curve") }
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_pump_gain_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float, Float).self), speed, q, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Pump flow at a head and derivative.
public func pumpFlowAtHead(_ curve: [Double], _ speed: Double, _ head: Double) throws -> [Double] {
    guard curve.count == 3 else { throw lengthError(1, expected: 3, found: curve.count, field: "curve") }
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_pump_flow_at_head(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double, Double).self), speed, head, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Pump flow at a head and derivative.
public func pumpFlowAtHead(_ curve: [Float], _ speed: Float, _ head: Float) throws -> [Float] {
    guard curve.count == 3 else { throw lengthError(1, expected: 3, found: curve.count, field: "curve") }
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_pump_flow_at_head_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float, Float).self), speed, head, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Tank area.
public func tankArea(_ tank: Tank) throws -> Double {
    var tankC = tank.c
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_area(&tankC, &out, &detail)
    try check(code, detail)
    return out
}

/// Tank area.
public func tankArea(_ tank: TankF32) throws -> Float {
    var tankC = tank.c
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_area_f32(&tankC, &out, &detail)
    try check(code, detail)
    return out
}

/// Tank volume.
public func tankVolume(_ tank: Tank, _ level: Double) throws -> Double {
    var tankC = tank.c
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_volume(&tankC, level, &out, &detail)
    try check(code, detail)
    return out
}

/// Tank volume.
public func tankVolume(_ tank: TankF32, _ level: Float) throws -> Float {
    var tankC = tank.c
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_volume_f32(&tankC, level, &out, &detail)
    try check(code, detail)
    return out
}

/// Tank level after one step.
public func tankStep(_ tank: Tank, _ level: Double, _ inflow: Double, _ dt: Double) throws -> Double {
    var tankC = tank.c
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_step(&tankC, level, inflow, dt, &out, &detail)
    try check(code, detail)
    return out
}

/// Tank level after one step.
public func tankStep(_ tank: TankF32, _ level: Float, _ inflow: Float, _ dt: Float) throws -> Float {
    var tankC = tank.c
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_step_f32(&tankC, level, inflow, dt, &out, &detail)
    try check(code, detail)
    return out
}

/// Pattern factor; factors are a pointer and a length.
public func patternFactor(_ factors: [Double], _ step: Double, _ time: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(factors) { factorsP in
        rm_fluidnetwork_pattern_factor(factorsP, factors.count, step, time, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Pattern factor; factors are a pointer and a length.
public func patternFactor(_ factors: [Float], _ step: Float, _ time: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(factors) { factorsP in
        rm_fluidnetwork_pattern_factor_f32(factorsP, factors.count, step, time, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Volume of a curve tank; the curve is `[level, volume]` pairs.
public func curveTankVolume(_ curve: [Double], _ level: Double) throws -> Double {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_volume(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double).self), curve.count / 2, level, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Volume of a curve tank; the curve is `[level, volume]` pairs.
public func curveTankVolume(_ curve: [Float], _ level: Float) throws -> Float {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_volume_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float).self), curve.count / 2, level, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Level of a curve tank; the curve is `[level, volume]` pairs.
public func curveTankLevel(_ curve: [Double], _ volume: Double) throws -> Double {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_level(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double).self), curve.count / 2, volume, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Level of a curve tank; the curve is `[level, volume]` pairs.
public func curveTankLevel(_ curve: [Float], _ volume: Float) throws -> Float {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_level_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float).self), curve.count / 2, volume, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Tank fill time.
public func tankFillTime(_ tank: Tank, _ level: Double, _ inflow: Double) throws -> Double {
    var tankC = tank.c
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_fill_time(&tankC, level, inflow, &out, &detail)
    try check(code, detail)
    return out
}

/// Tank fill time.
public func tankFillTime(_ tank: TankF32, _ level: Float, _ inflow: Float) throws -> Float {
    var tankC = tank.c
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_fill_time_f32(&tankC, level, inflow, &out, &detail)
    try check(code, detail)
    return out
}

/// Curve tank fill time.
public func curveTankFillTime(_ curve: [Double], _ level: Double, _ inflow: Double) throws -> Double {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_fill_time(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double).self), curve.count / 2, level, inflow, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Curve tank fill time.
public func curveTankFillTime(_ curve: [Float], _ level: Float, _ inflow: Float) throws -> Float {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_fill_time_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float).self), curve.count / 2, level, inflow, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Curve tank level after one step.
public func curveTankStep(_ curve: [Double], _ level: Double, _ inflow: Double, _ dt: Double) throws -> Double {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_step(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double).self), curve.count / 2, level, inflow, dt, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Curve tank level after one step.
public func curveTankStep(_ curve: [Float], _ level: Float, _ inflow: Float, _ dt: Float) throws -> Float {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        rm_fluidnetwork_curve_tank_step_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float).self), curve.count / 2, level, inflow, dt, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Water quality: first-order bulk decay, mg/L.
public func bulkDecay(_ c0: Double, _ k: Double, _ time: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_bulk_decay(c0, k, time, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: first-order bulk decay, mg/L.
public func bulkDecay(_ c0: Float, _ k: Float, _ time: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_bulk_decay_f32(c0, k, time, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: first-order wall rate with mass transfer, 1/s.
public func wallRateFirstOrder(_ kw: Double, _ kf: Double, _ radius: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_wall_rate_first_order(kw, kf, radius, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: first-order wall rate with mass transfer, 1/s.
public func wallRateFirstOrder(_ kw: Float, _ kf: Float, _ radius: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_wall_rate_first_order_f32(kw, kf, radius, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: flow-weighted concentration at a node; flows and concs share one length.
public func nodeMix(_ flows: [Double], _ concs: [Double]) throws -> Double {
    guard concs.count == flows.count else { throw lengthError(3, expected: flows.count, found: concs.count, field: "concs") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(flows) { flowsP in
        withBase(concs) { concsP in
            rm_fluidnetwork_node_mix(flowsP, concsP, flows.count, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Water quality: flow-weighted concentration at a node; flows and concs share one length.
public func nodeMix(_ flows: [Float], _ concs: [Float]) throws -> Float {
    guard concs.count == flows.count else { throw lengthError(3, expected: flows.count, found: concs.count, field: "concs") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(flows) { flowsP in
        withBase(concs) { concsP in
            rm_fluidnetwork_node_mix_f32(flowsP, concsP, flows.count, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Water quality: pipe travel time in s.
public func pipeTravelTime(_ length: Double, _ diameter: Double, _ flow: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_pipe_travel_time(length, diameter, flow, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: pipe travel time in s.
public func pipeTravelTime(_ length: Float, _ diameter: Float, _ flow: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_pipe_travel_time_f32(length, diameter, flow, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: pipe outlet concentration after a step change, LAG.
public func pipeStepOutletLag(_ cOld: Double, _ cNew: Double, _ k: Double, _ travelTime: Double, _ time: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_pipe_step_outlet_lag(cOld, cNew, k, travelTime, time, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: pipe outlet concentration after a step change, LAG.
public func pipeStepOutletLag(_ cOld: Float, _ cNew: Float, _ k: Float, _ travelTime: Float, _ time: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_pipe_step_outlet_lag_f32(cOld, cNew, k, travelTime, time, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: complete-mix tank step, exact.
public func tankCmixStep(_ volume: Double, _ conc: Double, _ cIn: Double, _ inflow: Double, _ outflow: Double, _ dt: Double) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_cmix_step(volume, conc, cIn, inflow, outflow, dt, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: complete-mix tank step, exact.
public func tankCmixStep(_ volume: Float, _ conc: Float, _ cIn: Float, _ inflow: Float, _ outflow: Float, _ dt: Float) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_tank_cmix_step_f32(volume, conc, cIn, inflow, outflow, dt, &out, &detail)
    try check(code, detail)
    return out
}

/// Water quality: FIFO tank outflow concentration; volumes and concs share one length.
public func tankFifoOutflow(_ volumes: [Double], _ concs: [Double], _ outVolume: Double) throws -> Double {
    guard concs.count == volumes.count else { throw lengthError(3, expected: volumes.count, found: concs.count, field: "concs") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(volumes) { volumesP in
        withBase(concs) { concsP in
            rm_fluidnetwork_tank_fifo_outflow(volumesP, concsP, volumes.count, outVolume, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Water quality: FIFO tank outflow concentration; volumes and concs share one length.
public func tankFifoOutflow(_ volumes: [Float], _ concs: [Float], _ outVolume: Float) throws -> Float {
    guard concs.count == volumes.count else { throw lengthError(3, expected: volumes.count, found: concs.count, field: "concs") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(volumes) { volumesP in
        withBase(concs) { concsP in
            rm_fluidnetwork_tank_fifo_outflow_f32(volumesP, concsP, volumes.count, outVolume, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Water quality: LIFO tank outflow concentration; volumes and concs share one length.
public func tankLifoOutflow(_ volumes: [Double], _ concs: [Double], _ outVolume: Double) throws -> Double {
    guard concs.count == volumes.count else { throw lengthError(3, expected: volumes.count, found: concs.count, field: "concs") }
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(volumes) { volumesP in
        withBase(concs) { concsP in
            rm_fluidnetwork_tank_lifo_outflow(volumesP, concsP, volumes.count, outVolume, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Water quality: LIFO tank outflow concentration; volumes and concs share one length.
public func tankLifoOutflow(_ volumes: [Float], _ concs: [Float], _ outVolume: Float) throws -> Float {
    guard concs.count == volumes.count else { throw lengthError(3, expected: volumes.count, found: concs.count, field: "concs") }
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(volumes) { volumesP in
        withBase(concs) { concsP in
            rm_fluidnetwork_tank_lifo_outflow_f32(volumesP, concsP, volumes.count, outVolume, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Time to a level in a tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0.
public func tankEventTimeLin(_ tank: Tank, _ level: Double, _ target: Double, _ inflow: Double) throws -> [Double] {
    var tankC = tank.c
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_tank_event_time_lin(&tankC, level, target, inflow, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Time to a level in a tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0.
public func tankEventTimeLin(_ tank: TankF32, _ level: Float, _ target: Float, _ inflow: Float) throws -> [Float] {
    var tankC = tank.c
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_tank_event_time_lin_f32(&tankC, level, target, inflow, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Time to a level in a curve tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0.
public func curveTankEventTimeLin(_ curve: [Double], _ level: Double, _ target: Double, _ inflow: Double) throws -> [Double] {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_curve_tank_event_time_lin(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Double, Double).self), curve.count / 2, level, target, inflow, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Time to a level in a curve tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0.
public func curveTankEventTimeLin(_ curve: [Float], _ level: Float, _ target: Float, _ inflow: Float) throws -> [Float] {
    guard curve.count % 2 == 0 else { throw lengthError(1, expected: 2, found: curve.count, field: "curve") }
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(curve) { curveP in
        out.withUnsafeMutableBytes { outP in
            rm_fluidnetwork_curve_tank_event_time_lin_f32(UnsafeRawPointer(curveP).assumingMemoryBound(to: (Float, Float).self), curve.count / 2, level, target, inflow, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Shortened step; `has_event` is 0 or 1 and event is ignored when 0.
public func eventStep(_ dt: Double, _ event: Double, _ hasEvent: Int32) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_event_step(dt, event, hasEvent, &out, &detail)
    try check(code, detail)
    return out
}

/// Shortened step; `has_event` is 0 or 1 and event is ignored when 0.
public func eventStep(_ dt: Float, _ event: Float, _ hasEvent: Int32) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_event_step_f32(dt, event, hasEvent, &out, &detail)
    try check(code, detail)
    return out
}

/// Read pattern `id` into `out` (capacity `out_len`); `count` gets the number of multipliers.
public func inpPatternRead(_ text: String, _ id: String, capacity: Int) throws -> [Double] {
    let textBytes = Array(text.utf8)
    let idBytes = Array(id.utf8)
    var out = [Double](repeating: 0, count: max(capacity, 1) * 1)
    var count = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(textBytes) { textP in
        withBase(idBytes) { idP in
            out.withUnsafeMutableBytes { outP in
                rm_fluidnetwork_inp_pattern_read(textP, textBytes.count, idP, idBytes.count, outP.baseAddress!.assumingMemoryBound(to: Double.self), capacity, &count, &detail)
            }
        }
    }
    try check(code, detail)
    return Array(out.prefix(min(count, capacity) * 1))
}

/// Read pattern `id` into `out` (capacity `out_len`); `count` gets the number of multipliers.
public func inpPatternReadF32(_ text: String, _ id: String, capacity: Int) throws -> [Float] {
    let textBytes = Array(text.utf8)
    let idBytes = Array(id.utf8)
    var out = [Float](repeating: 0, count: max(capacity, 1) * 1)
    var count = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(textBytes) { textP in
        withBase(idBytes) { idP in
            out.withUnsafeMutableBytes { outP in
                rm_fluidnetwork_inp_pattern_read_f32(textP, textBytes.count, idP, idBytes.count, outP.baseAddress!.assumingMemoryBound(to: Float.self), capacity, &count, &detail)
            }
        }
    }
    try check(code, detail)
    return Array(out.prefix(min(count, capacity) * 1))
}

/// Read curve `id` into `out` pairs (capacity `out_len`); `count` gets the number of points.
public func inpCurveRead(_ text: String, _ id: String, capacity: Int) throws -> [Double] {
    let textBytes = Array(text.utf8)
    let idBytes = Array(id.utf8)
    var out = [Double](repeating: 0, count: max(capacity, 1) * 2)
    var count = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(textBytes) { textP in
        withBase(idBytes) { idP in
            out.withUnsafeMutableBytes { outP in
                rm_fluidnetwork_inp_curve_read(textP, textBytes.count, idP, idBytes.count, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), capacity, &count, &detail)
            }
        }
    }
    try check(code, detail)
    return Array(out.prefix(min(count, capacity) * 2))
}

/// Read curve `id` into `out` pairs (capacity `out_len`); `count` gets the number of points.
public func inpCurveReadF32(_ text: String, _ id: String, capacity: Int) throws -> [Float] {
    let textBytes = Array(text.utf8)
    let idBytes = Array(id.utf8)
    var out = [Float](repeating: 0, count: max(capacity, 1) * 2)
    var count = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = withBase(textBytes) { textP in
        withBase(idBytes) { idP in
            out.withUnsafeMutableBytes { outP in
                rm_fluidnetwork_inp_curve_read_f32(textP, textBytes.count, idP, idBytes.count, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), capacity, &count, &detail)
            }
        }
    }
    try check(code, detail)
    return Array(out.prefix(min(count, capacity) * 2))
}

/// Length factor in m per file length unit; flow unit codes 0 through 9.
public func inpLengthFactor(_ units: Int32) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_inp_length_factor(units, &out, &detail)
    try check(code, detail)
    return out
}

/// Length factor in m per file length unit; flow unit codes 0 through 9.
public func inpLengthFactorF32(_ units: Int32) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_inp_length_factor_f32(units, &out, &detail)
    try check(code, detail)
    return out
}

/// Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9.
public func inpDiameterFactor(_ units: Int32) throws -> Double {
    var out: Double = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_inp_diameter_factor(units, &out, &detail)
    try check(code, detail)
    return out
}

/// Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9.
public func inpDiameterFactorF32(_ units: Int32) throws -> Float {
    var out: Float = 0
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluidnetwork_inp_diameter_factor_f32(units, &out, &detail)
    try check(code, detail)
    return out
}

/// Hazen-Williams loss in the rounded form and derivative.
public func hazenWilliamsLossRhw(_ q: Double, _ length: Double, _ diameter: Double, _ c: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_hazen_williams_loss_rhw(q, length, diameter, c, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Hazen-Williams loss in the rounded form and derivative.
public func hazenWilliamsLossRhw(_ q: Float, _ length: Float, _ diameter: Float, _ c: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_hazen_williams_loss_rhw_f32(q, length, diameter, c, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Darcy-Weisbach loss with Colebrook-White and derivative.
public func darcyWeisbachLossCw(_ q: Double, _ length: Double, _ diameter: Double, _ roughness: Double, _ viscosity: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_darcy_weisbach_loss_cw(q, length, diameter, roughness, viscosity, outP.baseAddress!.assumingMemoryBound(to: (Double, Double).self), &detail)
    }
    try check(code, detail)
    return out
}

/// Darcy-Weisbach loss with Colebrook-White and derivative.
public func darcyWeisbachLossCw(_ q: Float, _ length: Float, _ diameter: Float, _ roughness: Float, _ viscosity: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = out.withUnsafeMutableBytes { outP in
        rm_fluidnetwork_darcy_weisbach_loss_cw_f32(q, length, diameter, roughness, viscosity, outP.baseAddress!.assumingMemoryBound(to: (Float, Float).self), &detail)
    }
    try check(code, detail)
    return out
}

/// The C function `rm_fluidnetwork_error_kind`.
public func errorKind(_ code: Int32) -> Int32 {
    rm_fluidnetwork_error_kind(code)
}

/// The C function `rm_fluidnetwork_error_kind_name`.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_fluidnetwork_error_kind_name(code))
}

/// The C function `rm_fluidnetwork_version`.
public func version() -> String {
    String(cString: rm_fluidnetwork_version())
}

/// Returns a static null-terminated text for the note.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_fluid_network_note_text(note))
}
