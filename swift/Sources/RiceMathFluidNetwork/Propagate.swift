// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidNetwork

/// Reynolds number with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func reynoldsPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_reynolds_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Reynolds number with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func reynoldsPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_reynolds_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Darcy friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2.
public func darcyFrictionFactorPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 2, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_darcy_friction_factor_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Darcy friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2.
public func darcyFrictionFactorPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 2, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_darcy_friction_factor_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Colebrook factor and derivative with propagated uncertainty (two outputs). Inputs: 2; outputs: 2; out_grad has 2 row(s) of 2.
public func colebrookFrictionFactorPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 2, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_colebrook_friction_factor_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Colebrook factor and derivative with propagated uncertainty (two outputs). Inputs: 2; outputs: 2; out_grad has 2 row(s) of 2.
public func colebrookFrictionFactorPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 2, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_colebrook_friction_factor_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Churchill friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2.
public func churchillFrictionFactorPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 2, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_churchill_friction_factor_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Churchill friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2.
public func churchillFrictionFactorPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 2, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_churchill_friction_factor_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Haaland friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2.
public func haalandFrictionFactorPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 2, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_haaland_friction_factor_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Haaland friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2.
public func haalandFrictionFactorPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 2, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_haaland_friction_factor_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Darcy-Weisbach loss and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func darcyWeisbachLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_darcy_weisbach_loss_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Darcy-Weisbach loss and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func darcyWeisbachLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_darcy_weisbach_loss_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Emitter flow and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3.
public func emitterFlowPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_emitter_flow_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Emitter flow and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3.
public func emitterFlowPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_emitter_flow_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pressure demand and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func pressureDemandPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pressure_demand_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pressure demand and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func pressureDemandPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pressure_demand_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Hazen-Williams resistance with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func hazenWilliamsResistancePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_hazen_williams_resistance_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Hazen-Williams resistance with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func hazenWilliamsResistancePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_hazen_williams_resistance_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Hazen-Williams loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4.
public func hazenWilliamsLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 4, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_hazen_williams_loss_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Hazen-Williams loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4.
public func hazenWilliamsLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 4, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_hazen_williams_loss_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Manning loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4.
public func manningLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 4, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_manning_loss_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Manning loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4.
public func manningLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 4, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_manning_loss_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Minor loss and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3.
public func minorLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_minor_loss_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Minor loss and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3.
public func minorLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_minor_loss_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// One-point pump curve with propagated uncertainty (three outputs). Inputs: 2; outputs: 3; out_grad has 3 row(s) of 2.
public func pumpCurveOnePointPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 2, outputs: 3, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pump_curve_one_point_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// One-point pump curve with propagated uncertainty (three outputs). Inputs: 2; outputs: 3; out_grad has 3 row(s) of 2.
public func pumpCurveOnePointPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 2, outputs: 3, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pump_curve_one_point_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pump gain and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func pumpGainPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pump_gain_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pump gain and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func pumpGainPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pump_gain_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pump flow at a head and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func pumpFlowAtHeadPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pump_flow_at_head_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pump flow at a head and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func pumpFlowAtHeadPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pump_flow_at_head_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Bulk decay with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func bulkDecayPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_bulk_decay_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Bulk decay with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func bulkDecayPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_bulk_decay_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// First-order wall rate with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func wallRateFirstOrderPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_wall_rate_first_order_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// First-order wall rate with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func wallRateFirstOrderPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_wall_rate_first_order_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pipe travel time with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func pipeTravelTimePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pipe_travel_time_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pipe travel time with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3.
public func pipeTravelTimePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 3, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pipe_travel_time_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pipe outlet concentration with propagated uncertainty. Inputs: 5; outputs: 1; out_grad has 1 row(s) of 5.
public func pipeStepOutletLagPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 5, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pipe_step_outlet_lag_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Pipe outlet concentration with propagated uncertainty. Inputs: 5; outputs: 1; out_grad has 1 row(s) of 5.
public func pipeStepOutletLagPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 5, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Complete-mix tank step with propagated uncertainty. Inputs: 6; outputs: 1; out_grad has 1 row(s) of 6.
public func tankCmixStepPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 6, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_tank_cmix_step_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Complete-mix tank step with propagated uncertainty. Inputs: 6; outputs: 1; out_grad has 1 row(s) of 6.
public func tankCmixStepPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 6, outputs: 1, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_tank_cmix_step_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Hazen-Williams loss, RHW variant, with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4.
public func hazenWilliamsLossRhwPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 4, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_hazen_williams_loss_rhw_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Hazen-Williams loss, RHW variant, with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4.
public func hazenWilliamsLossRhwPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 4, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Darcy-Weisbach loss, Colebrook variant, with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func darcyWeisbachLossCwPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_darcy_weisbach_loss_cw_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Darcy-Weisbach loss, Colebrook variant, with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5.
public func darcyWeisbachLossCwPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float> {
    try propagateCall(inputs: 5, outputs: 2, values: values,
                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {
        rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}
