// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidNetwork

/// Reynolds number with measured inputs. Inputs: 3; outputs: 1.
public func reynolds(_ q: Measured, _ diameter: Measured, _ viscosity: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_reynolds_u(q.c, diameter.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_reynolds_f32_u`.
public func reynolds(_ q: MeasuredF32, _ diameter: MeasuredF32, _ viscosity: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_reynolds_f32_u(q.c, diameter.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Darcy friction factor with measured inputs. Inputs: 2; outputs: 1.
public func darcyFrictionFactor(_ re: Measured, _ relRoughness: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_darcy_friction_factor_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_darcy_friction_factor_f32_u`.
public func darcyFrictionFactor(_ re: MeasuredF32, _ relRoughness: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_darcy_friction_factor_f32_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Colebrook factor and derivative with measured inputs. Inputs: 2; outputs: 2.
public func colebrookFrictionFactor(_ re: Measured, _ relRoughness: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_colebrook_friction_factor_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_colebrook_friction_factor_f32_u`.
public func colebrookFrictionFactor(_ re: MeasuredF32, _ relRoughness: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_colebrook_friction_factor_f32_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Churchill friction factor with measured inputs. Inputs: 2; outputs: 1.
public func churchillFrictionFactor(_ re: Measured, _ relRoughness: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_churchill_friction_factor_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_churchill_friction_factor_f32_u`.
public func churchillFrictionFactor(_ re: MeasuredF32, _ relRoughness: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_churchill_friction_factor_f32_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Haaland friction factor with measured inputs. Inputs: 2; outputs: 1.
public func haalandFrictionFactor(_ re: Measured, _ relRoughness: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_haaland_friction_factor_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_haaland_friction_factor_f32_u`.
public func haalandFrictionFactor(_ re: MeasuredF32, _ relRoughness: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_haaland_friction_factor_f32_u(re.c, relRoughness.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Darcy-Weisbach loss and derivative with measured inputs. Inputs: 5; outputs: 2.
public func darcyWeisbachLoss(_ q: Measured, _ length: Measured, _ diameter: Measured, _ roughness: Measured, _ viscosity: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_darcy_weisbach_loss_u(q.c, length.c, diameter.c, roughness.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_darcy_weisbach_loss_f32_u`.
public func darcyWeisbachLoss(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ roughness: MeasuredF32, _ viscosity: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_darcy_weisbach_loss_f32_u(q.c, length.c, diameter.c, roughness.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Emitter flow and derivative with measured inputs. Inputs: 3; outputs: 2.
public func emitterFlow(_ coefficient: Measured, _ exponent: Measured, _ pressure: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_emitter_flow_u(coefficient.c, exponent.c, pressure.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_emitter_flow_f32_u`.
public func emitterFlow(_ coefficient: MeasuredF32, _ exponent: MeasuredF32, _ pressure: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_emitter_flow_f32_u(coefficient.c, exponent.c, pressure.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Pressure demand and derivative with measured inputs. Inputs: 5; outputs: 2.
public func pressureDemand(_ required: Measured, _ pMin: Measured, _ pRequired: Measured, _ pressure: Measured, _ exponent: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pressure_demand_u(required.c, pMin.c, pRequired.c, pressure.c, exponent.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_pressure_demand_f32_u`.
public func pressureDemand(_ required: MeasuredF32, _ pMin: MeasuredF32, _ pRequired: MeasuredF32, _ pressure: MeasuredF32, _ exponent: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pressure_demand_f32_u(required.c, pMin.c, pRequired.c, pressure.c, exponent.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Hazen-Williams resistance with measured inputs. Inputs: 3; outputs: 1.
public func hazenWilliamsResistance(_ length: Measured, _ diameter: Measured, _ c: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_hazen_williams_resistance_u(length.c, diameter.c, c.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_hazen_williams_resistance_f32_u`.
public func hazenWilliamsResistance(_ length: MeasuredF32, _ diameter: MeasuredF32, _ c: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_hazen_williams_resistance_f32_u(length.c, diameter.c, c.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Hazen-Williams loss and derivative with measured inputs. Inputs: 4; outputs: 2.
public func hazenWilliamsLoss(_ q: Measured, _ length: Measured, _ diameter: Measured, _ c: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_hazen_williams_loss_u(q.c, length.c, diameter.c, c.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_hazen_williams_loss_f32_u`.
public func hazenWilliamsLoss(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ c: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_hazen_williams_loss_f32_u(q.c, length.c, diameter.c, c.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Manning loss and derivative with measured inputs. Inputs: 4; outputs: 2.
public func manningLoss(_ q: Measured, _ length: Measured, _ diameter: Measured, _ n: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_manning_loss_u(q.c, length.c, diameter.c, n.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_manning_loss_f32_u`.
public func manningLoss(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ n: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_manning_loss_f32_u(q.c, length.c, diameter.c, n.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Minor loss and derivative with measured inputs. Inputs: 3; outputs: 2.
public func minorLoss(_ q: Measured, _ diameter: Measured, _ k: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_minor_loss_u(q.c, diameter.c, k.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_minor_loss_f32_u`.
public func minorLoss(_ q: MeasuredF32, _ diameter: MeasuredF32, _ k: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_minor_loss_f32_u(q.c, diameter.c, k.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// One-point pump curve with measured inputs. Inputs: 2; outputs: 3.
public func pumpCurveOnePoint(_ flow: Measured, _ head: Measured) throws -> Uncertain3 {
    var out = rm_fluid_network_result3()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pump_curve_one_point_u(flow.c, head.c, &out, &detail)
    try check(code, detail)
    return Uncertain3(out)
}

/// The C function `rm_fluid_network_pump_curve_one_point_f32_u`.
public func pumpCurveOnePoint(_ flow: MeasuredF32, _ head: MeasuredF32) throws -> Uncertain3F32 {
    var out = rm_fluid_network_result3_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pump_curve_one_point_f32_u(flow.c, head.c, &out, &detail)
    try check(code, detail)
    return Uncertain3F32(out)
}

/// Pump gain and slope with measured inputs. Inputs: 5; outputs: 2.
public func pumpGain(_ h0: Measured, _ r: Measured, _ c: Measured, _ speed: Measured, _ q: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pump_gain_u(h0.c, r.c, c.c, speed.c, q.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_pump_gain_f32_u`.
public func pumpGain(_ h0: MeasuredF32, _ r: MeasuredF32, _ c: MeasuredF32, _ speed: MeasuredF32, _ q: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pump_gain_f32_u(h0.c, r.c, c.c, speed.c, q.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Pump flow at a head and slope with measured inputs. Inputs: 5; outputs: 2.
public func pumpFlowAtHead(_ h0: Measured, _ r: Measured, _ c: Measured, _ speed: Measured, _ head: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pump_flow_at_head_u(h0.c, r.c, c.c, speed.c, head.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_pump_flow_at_head_f32_u`.
public func pumpFlowAtHead(_ h0: MeasuredF32, _ r: MeasuredF32, _ c: MeasuredF32, _ speed: MeasuredF32, _ head: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pump_flow_at_head_f32_u(h0.c, r.c, c.c, speed.c, head.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Bulk decay with measured inputs. Inputs: 3; outputs: 1.
public func bulkDecay(_ c0: Measured, _ k: Measured, _ time: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_bulk_decay_u(c0.c, k.c, time.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_bulk_decay_f32_u`.
public func bulkDecay(_ c0: MeasuredF32, _ k: MeasuredF32, _ time: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_bulk_decay_f32_u(c0.c, k.c, time.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// First-order wall rate with measured inputs. Inputs: 3; outputs: 1.
public func wallRateFirstOrder(_ kw: Measured, _ kf: Measured, _ radius: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_wall_rate_first_order_u(kw.c, kf.c, radius.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_wall_rate_first_order_f32_u`.
public func wallRateFirstOrder(_ kw: MeasuredF32, _ kf: MeasuredF32, _ radius: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_wall_rate_first_order_f32_u(kw.c, kf.c, radius.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Pipe travel time with measured inputs. Inputs: 3; outputs: 1.
public func pipeTravelTime(_ length: Measured, _ diameter: Measured, _ flow: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pipe_travel_time_u(length.c, diameter.c, flow.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_pipe_travel_time_f32_u`.
public func pipeTravelTime(_ length: MeasuredF32, _ diameter: MeasuredF32, _ flow: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pipe_travel_time_f32_u(length.c, diameter.c, flow.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Pipe outlet concentration with measured inputs. Inputs: 5; outputs: 1.
public func pipeStepOutletLag(_ cOld: Measured, _ cNew: Measured, _ k: Measured, _ travelTime: Measured, _ time: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pipe_step_outlet_lag_u(cOld.c, cNew.c, k.c, travelTime.c, time.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_pipe_step_outlet_lag_f32_u`.
public func pipeStepOutletLag(_ cOld: MeasuredF32, _ cNew: MeasuredF32, _ k: MeasuredF32, _ travelTime: MeasuredF32, _ time: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_pipe_step_outlet_lag_f32_u(cOld.c, cNew.c, k.c, travelTime.c, time.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Complete-mix tank step with measured inputs. Inputs: 6; outputs: 1.
public func tankCmixStep(_ volume: Measured, _ conc: Measured, _ cIn: Measured, _ inflow: Measured, _ outflow: Measured, _ dt: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_tank_cmix_step_u(volume.c, conc.c, cIn.c, inflow.c, outflow.c, dt.c, &out, &detail)
    try check(code, detail)
    return Uncertain(out)
}

/// The C function `rm_fluid_network_tank_cmix_step_f32_u`.
public func tankCmixStep(_ volume: MeasuredF32, _ conc: MeasuredF32, _ cIn: MeasuredF32, _ inflow: MeasuredF32, _ outflow: MeasuredF32, _ dt: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_tank_cmix_step_f32_u(volume.c, conc.c, cIn.c, inflow.c, outflow.c, dt.c, &out, &detail)
    try check(code, detail)
    return UncertainF32(out)
}

/// Hazen-Williams loss, RHW variant with measured inputs. Inputs: 4; outputs: 2.
public func hazenWilliamsLossRhw(_ q: Measured, _ length: Measured, _ diameter: Measured, _ c: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_hazen_williams_loss_rhw_u(q.c, length.c, diameter.c, c.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_hazen_williams_loss_rhw_f32_u`.
public func hazenWilliamsLossRhw(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ c: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_hazen_williams_loss_rhw_f32_u(q.c, length.c, diameter.c, c.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}

/// Darcy-Weisbach loss, Colebrook variant with measured inputs. Inputs: 5; outputs: 2.
public func darcyWeisbachLossCw(_ q: Measured, _ length: Measured, _ diameter: Measured, _ roughness: Measured, _ viscosity: Measured) throws -> Uncertain2 {
    var out = rm_fluid_network_result2()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_darcy_weisbach_loss_cw_u(q.c, length.c, diameter.c, roughness.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return Uncertain2(out)
}

/// The C function `rm_fluid_network_darcy_weisbach_loss_cw_f32_u`.
public func darcyWeisbachLossCw(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ roughness: MeasuredF32, _ viscosity: MeasuredF32) throws -> Uncertain2F32 {
    var out = rm_fluid_network_result2_f32()
    var detail = RmFluidnetworkErrorDetail()
    let code: Int32 = rm_fluid_network_darcy_weisbach_loss_cw_f32_u(q.c, length.c, diameter.c, roughness.c, viscosity.c, &out, &detail)
    try check(code, detail)
    return Uncertain2F32(out)
}
