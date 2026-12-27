<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\FluidNetwork;

use FFI;

/** Static methods over the C library, one for each C function. */
final class FluidNetwork
{
    /** Emitter flow in m^3/s and derivative per m of pressure head. */
    public static function emitterFlow(float $coefficient, float $exponent, float $pressure): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_emitter_flow($coefficient, $exponent, $pressure, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_emitter_flow_f32 */
    public static function emitterFlowF32(float $coefficient, float $exponent, float $pressure): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_emitter_flow_f32($coefficient, $exponent, $pressure, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Pressure demand and derivative. */
    public static function pressureDemand(float $required, float $pMin, float $pRequired, float $pressure, float $exponent): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pressure_demand($required, $pMin, $pRequired, $pressure, $exponent, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_pressure_demand_f32 */
    public static function pressureDemandF32(float $required, float $pMin, float $pRequired, float $pressure, float $exponent): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pressure_demand_f32($required, $pMin, $pRequired, $pressure, $exponent, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Reynolds number. */
    public static function reynolds(float $q, float $diameter, float $viscosity): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_reynolds($q, $diameter, $viscosity, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_reynolds_f32 */
    public static function reynoldsF32(float $q, float $diameter, float $viscosity): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_reynolds_f32($q, $diameter, $viscosity, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Darcy friction factor. */
    public static function darcyFrictionFactor(float $re, float $relRoughness): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_darcy_friction_factor($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_darcy_friction_factor_f32 */
    public static function darcyFrictionFactorF32(float $re, float $relRoughness): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_darcy_friction_factor_f32($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Darcy-Weisbach loss and derivative. */
    public static function darcyWeisbachLoss(float $q, float $length, float $diameter, float $roughness, float $viscosity): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_darcy_weisbach_loss($q, $length, $diameter, $roughness, $viscosity, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_darcy_weisbach_loss_f32 */
    public static function darcyWeisbachLossF32(float $q, float $length, float $diameter, float $roughness, float $viscosity): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_darcy_weisbach_loss_f32($q, $length, $diameter, $roughness, $viscosity, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Colebrook factor and derivative. */
    public static function colebrookFrictionFactor(float $re, float $relRoughness): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_colebrook_friction_factor($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_colebrook_friction_factor_f32 */
    public static function colebrookFrictionFactorF32(float $re, float $relRoughness): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_colebrook_friction_factor_f32($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Churchill friction factor. */
    public static function churchillFrictionFactor(float $re, float $relRoughness): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_churchill_friction_factor($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_churchill_friction_factor_f32 */
    public static function churchillFrictionFactorF32(float $re, float $relRoughness): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_churchill_friction_factor_f32($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Haaland friction factor. */
    public static function haalandFrictionFactor(float $re, float $relRoughness): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_haaland_friction_factor($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_haaland_friction_factor_f32 */
    public static function haalandFrictionFactorF32(float $re, float $relRoughness): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_haaland_friction_factor_f32($re, $relRoughness, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Hazen-Williams resistance. */
    public static function hazenWilliamsResistance(float $length, float $diameter, float $c): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_hazen_williams_resistance($length, $diameter, $c, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_hazen_williams_resistance_f32 */
    public static function hazenWilliamsResistanceF32(float $length, float $diameter, float $c): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_hazen_williams_resistance_f32($length, $diameter, $c, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Hazen-Williams loss and derivative. */
    public static function hazenWilliamsLoss(float $q, float $length, float $diameter, float $c): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_hazen_williams_loss($q, $length, $diameter, $c, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_hazen_williams_loss_f32 */
    public static function hazenWilliamsLossF32(float $q, float $length, float $diameter, float $c): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_hazen_williams_loss_f32($q, $length, $diameter, $c, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Core solve scratch length; rejects count overflow. */
    public static function workLen(int $junctions, int $pipes): int
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_work_len($junctions, $pipes, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_work_len_f32 */
    public static function workLenF32(int $junctions, int $pipes): int
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_work_len_f32($junctions, $pipes, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Validate solve slices; net scratch stores converted core models. */
    public static function checkSlices(mixed $net, array $work, array $heads, array $flows): int
    {
        $ffi = Library::ffi();
        $workC = Library::vector($ffi, 'double', $work);
        $headsC = Library::vector($ffi, 'double', $heads);
        $flowsC = Library::vector($ffi, 'double', $flows);
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_check_slices($net, $workC, count($work), $headsC, count($heads), $flowsC, count($flows), FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** rm_fluidnetwork_check_slices_f32 */
    public static function checkSlicesF32(mixed $net, array $work, array $heads, array $flows): int
    {
        $ffi = Library::ffi();
        $workC = Library::vector($ffi, 'float', $work);
        $headsC = Library::vector($ffi, 'float', $heads);
        $flowsC = Library::vector($ffi, 'float', $flows);
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_check_slices_f32($net, $workC, count($work), $headsC, count($heads), $flowsC, count($flows), FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** LDLT solve; scratch stages a and b, which change only on success. */
    public static function ldltSolve(mixed $a, int $aLen, mixed $b, int $bLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_ldlt_solve($a, $aLen, $b, $bLen, $scratch, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** rm_fluidnetwork_ldlt_solve_f32 */
    public static function ldltSolveF32(mixed $a, int $aLen, mixed $b, int $bLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_ldlt_solve_f32($a, $aLen, $b, $bLen, $scratch, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** GGA solve; callback writes two values, NaN is an input error named loss. */
    public static function ggaSolve(mixed $net, \Closure $loss, mixed $ctx, mixed $options, mixed $work, int $workLen, mixed $heads, int $headsLen, mixed $flows, int $flowsLen): mixed
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('RmStats');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_gga_solve($net, $loss, $ctx, $options, $work, $workLen, $heads, $headsLen, $flows, $flowsLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** rm_fluidnetwork_gga_solve_f32 */
    public static function ggaSolveF32(mixed $net, \Closure $loss, mixed $ctx, mixed $options, mixed $work, int $workLen, mixed $heads, int $headsLen, mixed $flows, int $flowsLen): mixed
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('RmStats_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_gga_solve_f32($net, $loss, $ctx, $options, $work, $workLen, $heads, $headsLen, $flows, $flowsLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** Count input sections; text is UTF-8 bytes and length. */
    public static function inpCounts(string $text): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpCounts');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_counts($textC, strlen($text), FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** rm_fluidnetwork_inp_counts_f32 */
    public static function inpCountsF32(string $text): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpCounts');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_counts_f32($textC, strlen($text), FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** Parse input into caller tables; all tables and out change only on success. */
    public static function inpRead(string $text, mixed $tables): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpOptions');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_read($textC, strlen($text), $tables, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** rm_fluidnetwork_inp_read_f32 */
    public static function inpReadF32(string $text, mixed $tables): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpOptions');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_read_f32($textC, strlen($text), $tables, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** Flow unit factor in m^3/s per file unit; codes 0 through 9 follow `FlowUnits`. */
    public static function flowUnitFactor(int $units): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_flow_unit_factor($units, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_flow_unit_factor_f32 */
    public static function flowUnitFactorF32(int $units): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_flow_unit_factor_f32($units, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Manning loss and derivative. */
    public static function manningLoss(float $q, float $length, float $diameter, float $n): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_manning_loss($q, $length, $diameter, $n, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_manning_loss_f32 */
    public static function manningLossF32(float $q, float $length, float $diameter, float $n): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_manning_loss_f32($q, $length, $diameter, $n, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Minor loss and derivative. */
    public static function minorLoss(float $q, float $diameter, float $k): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_minor_loss($q, $diameter, $k, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_minor_loss_f32 */
    public static function minorLossF32(float $q, float $diameter, float $k): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_minor_loss_f32($q, $diameter, $k, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Pipe loss and derivative; law codes 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning. */
    public static function pipeLoss(mixed $law, mixed $pipe, float $q): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pipe_loss($law, $pipe, $q, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_pipe_loss_f32 */
    public static function pipeLossF32(mixed $law, mixed $pipe, float $q): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pipe_loss_f32($law, $pipe, $q, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Pump curve `[h0, r, c]` from one point. */
    public static function pumpCurveOnePoint(float $flow, float $head): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[3]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_curve_one_point($flow, $head, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 3);
    }

    /** rm_fluidnetwork_pump_curve_one_point_f32 */
    public static function pumpCurveOnePointF32(float $flow, float $head): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[3]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_curve_one_point_f32($flow, $head, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 3);
    }

    /** Pump curve `[h0, r, c]` from three `[flow, head]` points. */
    public static function pumpCurveThreePoints(array $points): array
    {
        $ffi = Library::ffi();
        $pointsC = Library::fixed($ffi, 'double[3][2]', $points);
        $o0 = $ffi->new('double[3]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_curve_three_points(FFI::addr($pointsC), FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 3);
    }

    /** rm_fluidnetwork_pump_curve_three_points_f32 */
    public static function pumpCurveThreePointsF32(array $points): array
    {
        $ffi = Library::ffi();
        $pointsC = Library::fixed($ffi, 'float[3][2]', $points);
        $o0 = $ffi->new('float[3]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_curve_three_points_f32(FFI::addr($pointsC), FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 3);
    }

    /** Pump gain and derivative. */
    public static function pumpGain(array $curve, float $speed, float $q): array
    {
        $ffi = Library::ffi();
        $curveC = Library::fixed($ffi, 'double[3]', $curve);
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_gain(FFI::addr($curveC), $speed, $q, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_pump_gain_f32 */
    public static function pumpGainF32(array $curve, float $speed, float $q): array
    {
        $ffi = Library::ffi();
        $curveC = Library::fixed($ffi, 'float[3]', $curve);
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_gain_f32(FFI::addr($curveC), $speed, $q, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Pump flow at a head and derivative. */
    public static function pumpFlowAtHead(array $curve, float $speed, float $head): array
    {
        $ffi = Library::ffi();
        $curveC = Library::fixed($ffi, 'double[3]', $curve);
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_flow_at_head(FFI::addr($curveC), $speed, $head, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_pump_flow_at_head_f32 */
    public static function pumpFlowAtHeadF32(array $curve, float $speed, float $head): array
    {
        $ffi = Library::ffi();
        $curveC = Library::fixed($ffi, 'float[3]', $curve);
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pump_flow_at_head_f32(FFI::addr($curveC), $speed, $head, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Tank area. */
    public static function tankArea(mixed $tank): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_area($tank, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_area_f32 */
    public static function tankAreaF32(mixed $tank): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_area_f32($tank, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Tank volume. */
    public static function tankVolume(mixed $tank, float $level): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_volume($tank, $level, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_volume_f32 */
    public static function tankVolumeF32(mixed $tank, float $level): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_volume_f32($tank, $level, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Tank level after one step. */
    public static function tankStep(mixed $tank, float $level, float $inflow, float $dt): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_step($tank, $level, $inflow, $dt, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_step_f32 */
    public static function tankStepF32(mixed $tank, float $level, float $inflow, float $dt): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_step_f32($tank, $level, $inflow, $dt, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Pattern factor; factors are a pointer and a length. */
    public static function patternFactor(array $factors, float $step, float $time): float
    {
        $ffi = Library::ffi();
        $factorsC = Library::vector($ffi, 'double', $factors);
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pattern_factor($factorsC, count($factors), $step, $time, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_pattern_factor_f32 */
    public static function patternFactorF32(array $factors, float $step, float $time): float
    {
        $ffi = Library::ffi();
        $factorsC = Library::vector($ffi, 'float', $factors);
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pattern_factor_f32($factorsC, count($factors), $step, $time, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Volume of a curve tank; the curve is `[level, volume]` pairs. */
    public static function curveTankVolume(array $curve, float $level): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'double', 2, $curve);
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_volume($ffi->cast('double(*)[2]', $curveC), count($curve), $level, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_curve_tank_volume_f32 */
    public static function curveTankVolumeF32(array $curve, float $level): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'float', 2, $curve);
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_volume_f32($ffi->cast('float(*)[2]', $curveC), count($curve), $level, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Level of a curve tank; the curve is `[level, volume]` pairs. */
    public static function curveTankLevel(array $curve, float $volume): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'double', 2, $curve);
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_level($ffi->cast('double(*)[2]', $curveC), count($curve), $volume, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_curve_tank_level_f32 */
    public static function curveTankLevelF32(array $curve, float $volume): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'float', 2, $curve);
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_level_f32($ffi->cast('float(*)[2]', $curveC), count($curve), $volume, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Tank fill time. */
    public static function tankFillTime(mixed $tank, float $level, float $inflow): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_fill_time($tank, $level, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_fill_time_f32 */
    public static function tankFillTimeF32(mixed $tank, float $level, float $inflow): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_fill_time_f32($tank, $level, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Curve tank fill time. */
    public static function curveTankFillTime(array $curve, float $level, float $inflow): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'double', 2, $curve);
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_fill_time($ffi->cast('double(*)[2]', $curveC), count($curve), $level, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_curve_tank_fill_time_f32 */
    public static function curveTankFillTimeF32(array $curve, float $level, float $inflow): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'float', 2, $curve);
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_fill_time_f32($ffi->cast('float(*)[2]', $curveC), count($curve), $level, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Curve tank level after one step. */
    public static function curveTankStep(array $curve, float $level, float $inflow, float $dt): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'double', 2, $curve);
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_step($ffi->cast('double(*)[2]', $curveC), count($curve), $level, $inflow, $dt, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_curve_tank_step_f32 */
    public static function curveTankStepF32(array $curve, float $level, float $inflow, float $dt): float
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'float', 2, $curve);
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_step_f32($ffi->cast('float(*)[2]', $curveC), count($curve), $level, $inflow, $dt, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Extended-period run; scratch holds model copies, staged results and the junction and fixed buffers; results change only on success, work may change on failure. */
    public static function epsRun(mixed $model, mixed $options, mixed $buffers, mixed $results): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_eps_run($model, $options, $buffers, $results, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** rm_fluidnetwork_eps_run_f32 */
    public static function epsRunF32(mixed $model, mixed $options, mixed $buffers, mixed $results): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_eps_run_f32($model, $options, $buffers, $results, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** Extended-period run with tank volume curves and explicit Euler level steps; curves holds one point count for each tank and all level, volume pairs; scratch also holds the curve copies; results change only on success, work may change on failure. */
    public static function epsRunCurveEuler(mixed $model, mixed $curves, mixed $options, mixed $buffers, mixed $results): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_eps_run_curve_euler($model, $curves, $options, $buffers, $results, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** rm_fluidnetwork_eps_run_curve_euler_f32 */
    public static function epsRunCurveEulerF32(mixed $model, mixed $curves, mixed $options, mixed $buffers, mixed $results): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_eps_run_curve_euler_f32($model, $curves, $options, $buffers, $results, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** Extended-period run with tank volume curves and trapezoidal level steps; arguments as the Euler run; work needs the extra junction and pipe values. */
    public static function epsRunCurveTrap(mixed $model, mixed $curves, mixed $options, mixed $buffers, mixed $results): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_eps_run_curve_trap($model, $curves, $options, $buffers, $results, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** rm_fluidnetwork_eps_run_curve_trap_f32 */
    public static function epsRunCurveTrapF32(mixed $model, mixed $curves, mixed $options, mixed $buffers, mixed $results): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_eps_run_curve_trap_f32($model, $curves, $options, $buffers, $results, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** Controls `apply_time`; previous is used when `has_previous` is 1; links hold open, setting pairs and change only on success; returns the changed flag 0 or 1. */
    public static function controlsApplyTime(array $elevations, array $fixed, array $simple, array $rules, float $previous, int $hasPrevious, float $time, mixed $links, int $linksLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $elevationsC = Library::vector($ffi, 'double', $elevations);
        $fixedC = Library::vector($ffi, 'double', $fixed);
        $simpleC = Library::vector($ffi, 'double', $simple);
        $rulesC = Library::vector($ffi, 'double', $rules);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_controls_apply_time($elevationsC, count($elevations), $fixedC, count($fixed), $simpleC, count($simple), $rulesC, count($rules), $previous, $hasPrevious, $time, $links, $linksLen, $scratch, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_controls_apply_time_f32 */
    public static function controlsApplyTimeF32(array $elevations, array $fixed, array $simple, array $rules, float $previous, int $hasPrevious, float $time, mixed $links, int $linksLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $elevationsC = Library::vector($ffi, 'float', $elevations);
        $fixedC = Library::vector($ffi, 'float', $fixed);
        $simpleC = Library::vector($ffi, 'float', $simple);
        $rulesC = Library::vector($ffi, 'float', $rules);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_controls_apply_time_f32($elevationsC, count($elevations), $fixedC, count($fixed), $simpleC, count($simple), $rulesC, count($rules), $previous, $hasPrevious, $time, $links, $linksLen, $scratch, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Controls `apply_pressure`; heads are the junction heads; links hold open, setting pairs and change only on success; returns the changed flag 0 or 1. */
    public static function controlsApplyPressure(array $elevations, array $fixed, array $simple, array $rules, array $heads, mixed $links, int $linksLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $elevationsC = Library::vector($ffi, 'double', $elevations);
        $fixedC = Library::vector($ffi, 'double', $fixed);
        $simpleC = Library::vector($ffi, 'double', $simple);
        $rulesC = Library::vector($ffi, 'double', $rules);
        $headsC = Library::vector($ffi, 'double', $heads);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_controls_apply_pressure($elevationsC, count($elevations), $fixedC, count($fixed), $simpleC, count($simple), $rulesC, count($rules), $headsC, count($heads), $links, $linksLen, $scratch, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_controls_apply_pressure_f32 */
    public static function controlsApplyPressureF32(array $elevations, array $fixed, array $simple, array $rules, array $heads, mixed $links, int $linksLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $elevationsC = Library::vector($ffi, 'float', $elevations);
        $fixedC = Library::vector($ffi, 'float', $fixed);
        $simpleC = Library::vector($ffi, 'float', $simple);
        $rulesC = Library::vector($ffi, 'float', $rules);
        $headsC = Library::vector($ffi, 'float', $heads);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_controls_apply_pressure_f32($elevationsC, count($elevations), $fixedC, count($fixed), $simpleC, count($simple), $rulesC, count($rules), $headsC, count($heads), $links, $linksLen, $scratch, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Controls `apply_rules`; links are read, next receives the new open, setting pairs only on success; returns the changed flag 0 or 1. */
    public static function controlsApplyRules(array $elevations, array $fixed, array $simple, array $rules, array $heads, float $time, mixed $links, mixed $next, int $linksLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $elevationsC = Library::vector($ffi, 'double', $elevations);
        $fixedC = Library::vector($ffi, 'double', $fixed);
        $simpleC = Library::vector($ffi, 'double', $simple);
        $rulesC = Library::vector($ffi, 'double', $rules);
        $headsC = Library::vector($ffi, 'double', $heads);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_controls_apply_rules($elevationsC, count($elevations), $fixedC, count($fixed), $simpleC, count($simple), $rulesC, count($rules), $headsC, count($heads), $time, $links, $next, $linksLen, $scratch, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_controls_apply_rules_f32 */
    public static function controlsApplyRulesF32(array $elevations, array $fixed, array $simple, array $rules, array $heads, float $time, mixed $links, mixed $next, int $linksLen, mixed $scratch): int
    {
        $ffi = Library::ffi();
        $elevationsC = Library::vector($ffi, 'float', $elevations);
        $fixedC = Library::vector($ffi, 'float', $fixed);
        $simpleC = Library::vector($ffi, 'float', $simple);
        $rulesC = Library::vector($ffi, 'float', $rules);
        $headsC = Library::vector($ffi, 'float', $heads);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_controls_apply_rules_f32($elevationsC, count($elevations), $fixedC, count($fixed), $simpleC, count($simple), $rulesC, count($rules), $headsC, count($heads), $time, $links, $next, $linksLen, $scratch, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: first-order bulk decay, mg/L. */
    public static function bulkDecay(float $c0, float $k, float $time): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_bulk_decay($c0, $k, $time, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_bulk_decay_f32 */
    public static function bulkDecayF32(float $c0, float $k, float $time): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_bulk_decay_f32($c0, $k, $time, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: first-order wall rate with mass transfer, 1/s. */
    public static function wallRateFirstOrder(float $kw, float $kf, float $radius): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_wall_rate_first_order($kw, $kf, $radius, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_wall_rate_first_order_f32 */
    public static function wallRateFirstOrderF32(float $kw, float $kf, float $radius): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_wall_rate_first_order_f32($kw, $kf, $radius, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: flow-weighted concentration at a node; flows and concs share one length. */
    public static function nodeMix(mixed $flows, mixed $concs, int $len): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_node_mix($flows, $concs, $len, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_node_mix_f32 */
    public static function nodeMixF32(mixed $flows, mixed $concs, int $len): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_node_mix_f32($flows, $concs, $len, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: pipe travel time in s. */
    public static function pipeTravelTime(float $length, float $diameter, float $flow): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pipe_travel_time($length, $diameter, $flow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_pipe_travel_time_f32 */
    public static function pipeTravelTimeF32(float $length, float $diameter, float $flow): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pipe_travel_time_f32($length, $diameter, $flow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: pipe outlet concentration after a step change, LAG. */
    public static function pipeStepOutletLag(float $cOld, float $cNew, float $k, float $travelTime, float $time): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pipe_step_outlet_lag($cOld, $cNew, $k, $travelTime, $time, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_pipe_step_outlet_lag_f32 */
    public static function pipeStepOutletLagF32(float $cOld, float $cNew, float $k, float $travelTime, float $time): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_pipe_step_outlet_lag_f32($cOld, $cNew, $k, $travelTime, $time, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: complete-mix tank step, exact. */
    public static function tankCmixStep(float $volume, float $conc, float $cIn, float $inflow, float $outflow, float $dt): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_cmix_step($volume, $conc, $cIn, $inflow, $outflow, $dt, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_cmix_step_f32 */
    public static function tankCmixStepF32(float $volume, float $conc, float $cIn, float $inflow, float $outflow, float $dt): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_cmix_step_f32($volume, $conc, $cIn, $inflow, $outflow, $dt, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: FIFO tank outflow concentration; volumes and concs share one length. */
    public static function tankFifoOutflow(mixed $volumes, mixed $concs, int $len, float $outVolume): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_fifo_outflow($volumes, $concs, $len, $outVolume, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_fifo_outflow_f32 */
    public static function tankFifoOutflowF32(mixed $volumes, mixed $concs, int $len, float $outVolume): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_fifo_outflow_f32($volumes, $concs, $len, $outVolume, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Water quality: LIFO tank outflow concentration; volumes and concs share one length. */
    public static function tankLifoOutflow(mixed $volumes, mixed $concs, int $len, float $outVolume): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_lifo_outflow($volumes, $concs, $len, $outVolume, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_tank_lifo_outflow_f32 */
    public static function tankLifoOutflowF32(mixed $volumes, mixed $concs, int $len, float $outVolume): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_lifo_outflow_f32($volumes, $concs, $len, $outVolume, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Time to a level in a tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0. */
    public static function tankEventTimeLin(mixed $tank, float $level, float $target, float $inflow): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_event_time_lin($tank, $level, $target, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_tank_event_time_lin_f32 */
    public static function tankEventTimeLinF32(mixed $tank, float $level, float $target, float $inflow): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_tank_event_time_lin_f32($tank, $level, $target, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Time to a level in a curve tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0. */
    public static function curveTankEventTimeLin(array $curve, float $level, float $target, float $inflow): array
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'double', 2, $curve);
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_event_time_lin($ffi->cast('double(*)[2]', $curveC), count($curve), $level, $target, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_curve_tank_event_time_lin_f32 */
    public static function curveTankEventTimeLinF32(array $curve, float $level, float $target, float $inflow): array
    {
        $ffi = Library::ffi();
        $curveC = Library::table($ffi, 'float', 2, $curve);
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_curve_tank_event_time_lin_f32($ffi->cast('float(*)[2]', $curveC), count($curve), $level, $target, $inflow, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Shortened step; `has_event` is 0 or 1 and event is ignored when 0. */
    public static function eventStep(float $dt, float $event, int $hasEvent): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_event_step($dt, $event, $hasEvent, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_event_step_f32 */
    public static function eventStepF32(float $dt, float $event, int $hasEvent): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_event_step_f32($dt, $event, $hasEvent, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Read pattern `id` into `out` (capacity `out_len`); `count` gets the number of multipliers. */
    public static function inpPatternRead(string $text, string $id, mixed $out, int $outLen): int
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $idC = Library::bytes($ffi, $id);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_pattern_read($textC, strlen($text), $idC, strlen($id), $out, $outLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_inp_pattern_read_f32 */
    public static function inpPatternReadF32(string $text, string $id, mixed $out, int $outLen): int
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $idC = Library::bytes($ffi, $id);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_pattern_read_f32($textC, strlen($text), $idC, strlen($id), $out, $outLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Read curve `id` into `out` pairs (capacity `out_len`); `count` gets the number of points. */
    public static function inpCurveRead(string $text, string $id, mixed $out, int $outLen): int
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $idC = Library::bytes($ffi, $id);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_curve_read($textC, strlen($text), $idC, strlen($id), $out, $outLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_inp_curve_read_f32 */
    public static function inpCurveReadF32(string $text, string $id, mixed $out, int $outLen): int
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $idC = Library::bytes($ffi, $id);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_curve_read_f32($textC, strlen($text), $idC, strlen($id), $out, $outLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Read pump `index` of PUMPS; `out.found` is 0 when absent. Text fields point into the input. */
    public static function inpPumpRead(string $text, int $index): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpPump');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_pump_read($textC, strlen($text), $index, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** rm_fluidnetwork_inp_pump_read_f32 */
    public static function inpPumpReadF32(string $text, int $index): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpPump_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_pump_read_f32($textC, strlen($text), $index, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** Read valve `index` of VALVES; kind codes 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV. */
    public static function inpValveRead(string $text, int $index): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpValve');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_valve_read($textC, strlen($text), $index, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** rm_fluidnetwork_inp_valve_read_f32 */
    public static function inpValveReadF32(string $text, int $index): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpValve_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_valve_read_f32($textC, strlen($text), $index, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** Read TIMES in seconds. */
    public static function inpTimesRead(string $text): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpTimes');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_times_read($textC, strlen($text), FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** rm_fluidnetwork_inp_times_read_f32 */
    public static function inpTimesReadF32(string $text): mixed
    {
        $ffi = Library::ffi();
        $textC = Library::bytes($ffi, $text);
        $o0 = $ffi->new('RmInpTimes_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_times_read_f32($textC, strlen($text), FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0;
    }

    /** Length factor in m per file length unit; flow unit codes 0 through 9. */
    public static function inpLengthFactor(int $units): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_length_factor($units, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_inp_length_factor_f32 */
    public static function inpLengthFactorF32(int $units): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_length_factor_f32($units, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9. */
    public static function inpDiameterFactor(int $units): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_diameter_factor($units, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_inp_diameter_factor_f32 */
    public static function inpDiameterFactorF32(int $units): float
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_diameter_factor_f32($units, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Convert whole tables to SI in place; scratch is as for `inp_read`. */
    public static function inpConvertSi(int $units, mixed $tables): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_convert_si($units, $tables, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** rm_fluidnetwork_inp_convert_si_f32 */
    public static function inpConvertSiF32(int $units, mixed $tables): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_convert_si_f32($units, $tables, FFI::addr($detail));
        Library::check($code, $detail);
        return $code;
    }

    /** Write the six core sections as text; `written` gets the byte count. */
    public static function inpWrite(mixed $options, mixed $tables, mixed $out, int $outLen): int
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_write($options, $tables, $out, $outLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_inp_write_f32 */
    public static function inpWriteF32(mixed $options, mixed $tables, mixed $out, int $outLen): int
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_inp_write_f32($options, $tables, $out, $outLen, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** Hazen-Williams loss in the rounded form and derivative. */
    public static function hazenWilliamsLossRhw(float $q, float $length, float $diameter, float $c): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_hazen_williams_loss_rhw($q, $length, $diameter, $c, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_hazen_williams_loss_rhw_f32 */
    public static function hazenWilliamsLossRhwF32(float $q, float $length, float $diameter, float $c): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_hazen_williams_loss_rhw_f32($q, $length, $diameter, $c, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Darcy-Weisbach loss with Colebrook-White and derivative. */
    public static function darcyWeisbachLossCw(float $q, float $length, float $diameter, float $roughness, float $viscosity): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('double[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_darcy_weisbach_loss_cw($q, $length, $diameter, $roughness, $viscosity, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** rm_fluidnetwork_darcy_weisbach_loss_cw_f32 */
    public static function darcyWeisbachLossCwF32(float $q, float $length, float $diameter, float $roughness, float $viscosity): array
    {
        $ffi = Library::ffi();
        $o0 = $ffi->new('float[2]');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_darcy_weisbach_loss_cw_f32($q, $length, $diameter, $roughness, $viscosity, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::items($o0, 2);
    }

    /** Sparse PCG solve of A x = b (CSR, SPD, Jacobi); n is the length of b and x; work holds 4 n values at least; x and work may change on failure; out gets the iterations. */
    public static function sparsePcgSolve(array $rowPtr, mixed $col, mixed $val, int $nnz, mixed $b, int $n, mixed $x, mixed $work, int $workLen, float $tol, int $maxIter): int
    {
        $ffi = Library::ffi();
        $rowPtrC = Library::vector($ffi, 'size_t', $rowPtr);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_sparse_pcg_solve($rowPtrC, count($rowPtr), $col, $val, $nnz, $b, $n, $x, $work, $workLen, $tol, $maxIter, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_sparse_pcg_solve_f32 */
    public static function sparsePcgSolveF32(array $rowPtr, mixed $col, mixed $val, int $nnz, mixed $b, int $n, mixed $x, mixed $work, int $workLen, float $tol, int $maxIter): int
    {
        $ffi = Library::ffi();
        $rowPtrC = Library::vector($ffi, 'size_t', $rowPtr);
        $o0 = $ffi->new('size_t');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluidnetwork_sparse_pcg_solve_f32($rowPtrC, count($rowPtr), $col, $val, $nnz, $b, $n, $x, $work, $workLen, $tol, $maxIter, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return $o0->cdata;
    }

    /** rm_fluidnetwork_error_kind */
    public static function errorKind(int $code): int
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_fluidnetwork_error_kind($code);
        return $value;
    }

    /** rm_fluidnetwork_error_kind_name */
    public static function errorKindName(int $code): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_fluidnetwork_error_kind_name($code);
        return $value;
    }

    /** rm_fluidnetwork_version */
    public static function version(): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_fluidnetwork_version();
        return $value;
    }

    /** Returns a static null-terminated text for the note. */
    public static function noteText(int $note): string
    {
        $ffi = Library::ffi();
        $value = $ffi->rm_fluid_network_note_text($note);
        return $value;
    }

    /** Reynolds number with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
    public static function reynoldsPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_reynolds_propagate', 'double', [3, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_reynolds_propagate_f32 */
    public static function reynoldsPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_reynolds_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Darcy friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2. */
    public static function darcyFrictionFactorPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_darcy_friction_factor_propagate', 'double', [2, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_darcy_friction_factor_propagate_f32 */
    public static function darcyFrictionFactorPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_darcy_friction_factor_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Colebrook factor and derivative with propagated uncertainty (two outputs). Inputs: 2; outputs: 2; out_grad has 2 row(s) of 2. */
    public static function colebrookFrictionFactorPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_colebrook_friction_factor_propagate', 'double', [2, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_colebrook_friction_factor_propagate_f32 */
    public static function colebrookFrictionFactorPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_colebrook_friction_factor_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Churchill friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2. */
    public static function churchillFrictionFactorPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_churchill_friction_factor_propagate', 'double', [2, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_churchill_friction_factor_propagate_f32 */
    public static function churchillFrictionFactorPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_churchill_friction_factor_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Haaland friction factor with propagated uncertainty. Inputs: 2; outputs: 1; out_grad has 1 row(s) of 2. */
    public static function haalandFrictionFactorPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_haaland_friction_factor_propagate', 'double', [2, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_haaland_friction_factor_propagate_f32 */
    public static function haalandFrictionFactorPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_haaland_friction_factor_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Darcy-Weisbach loss and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
    public static function darcyWeisbachLossPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_darcy_weisbach_loss_propagate', 'double', [5, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_darcy_weisbach_loss_propagate_f32 */
    public static function darcyWeisbachLossPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_darcy_weisbach_loss_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Emitter flow and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3. */
    public static function emitterFlowPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_emitter_flow_propagate', 'double', [3, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_emitter_flow_propagate_f32 */
    public static function emitterFlowPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_emitter_flow_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Pressure demand and derivative with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
    public static function pressureDemandPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pressure_demand_propagate', 'double', [5, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_pressure_demand_propagate_f32 */
    public static function pressureDemandPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pressure_demand_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Hazen-Williams resistance with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
    public static function hazenWilliamsResistancePropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_hazen_williams_resistance_propagate', 'double', [3, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_hazen_williams_resistance_propagate_f32 */
    public static function hazenWilliamsResistancePropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_hazen_williams_resistance_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Hazen-Williams loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4. */
    public static function hazenWilliamsLossPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_hazen_williams_loss_propagate', 'double', [4, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_hazen_williams_loss_propagate_f32 */
    public static function hazenWilliamsLossPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_hazen_williams_loss_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Manning loss and derivative with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4. */
    public static function manningLossPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_manning_loss_propagate', 'double', [4, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_manning_loss_propagate_f32 */
    public static function manningLossPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_manning_loss_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Minor loss and derivative with propagated uncertainty (two outputs). Inputs: 3; outputs: 2; out_grad has 2 row(s) of 3. */
    public static function minorLossPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_minor_loss_propagate', 'double', [3, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_minor_loss_propagate_f32 */
    public static function minorLossPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_minor_loss_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** One-point pump curve with propagated uncertainty (three outputs). Inputs: 2; outputs: 3; out_grad has 3 row(s) of 2. */
    public static function pumpCurveOnePointPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pump_curve_one_point_propagate', 'double', [2, 3], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_pump_curve_one_point_propagate_f32 */
    public static function pumpCurveOnePointPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pump_curve_one_point_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Pump gain and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
    public static function pumpGainPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pump_gain_propagate', 'double', [5, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_pump_gain_propagate_f32 */
    public static function pumpGainPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pump_gain_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Pump flow at a head and slope with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
    public static function pumpFlowAtHeadPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pump_flow_at_head_propagate', 'double', [5, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_pump_flow_at_head_propagate_f32 */
    public static function pumpFlowAtHeadPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pump_flow_at_head_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Bulk decay with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
    public static function bulkDecayPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_bulk_decay_propagate', 'double', [3, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_bulk_decay_propagate_f32 */
    public static function bulkDecayPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_bulk_decay_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** First-order wall rate with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
    public static function wallRateFirstOrderPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_wall_rate_first_order_propagate', 'double', [3, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_wall_rate_first_order_propagate_f32 */
    public static function wallRateFirstOrderPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_wall_rate_first_order_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Pipe travel time with propagated uncertainty. Inputs: 3; outputs: 1; out_grad has 1 row(s) of 3. */
    public static function pipeTravelTimePropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pipe_travel_time_propagate', 'double', [3, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_pipe_travel_time_propagate_f32 */
    public static function pipeTravelTimePropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pipe_travel_time_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Pipe outlet concentration with propagated uncertainty. Inputs: 5; outputs: 1; out_grad has 1 row(s) of 5. */
    public static function pipeStepOutletLagPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pipe_step_outlet_lag_propagate', 'double', [5, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32 */
    public static function pipeStepOutletLagPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Complete-mix tank step with propagated uncertainty. Inputs: 6; outputs: 1; out_grad has 1 row(s) of 6. */
    public static function tankCmixStepPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_tank_cmix_step_propagate', 'double', [6, 1], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_tank_cmix_step_propagate_f32 */
    public static function tankCmixStepPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_tank_cmix_step_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Hazen-Williams loss, RHW variant, with propagated uncertainty (two outputs). Inputs: 4; outputs: 2; out_grad has 2 row(s) of 4. */
    public static function hazenWilliamsLossRhwPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_hazen_williams_loss_rhw_propagate', 'double', [4, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32 */
    public static function hazenWilliamsLossRhwPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Darcy-Weisbach loss, Colebrook variant, with propagated uncertainty (two outputs). Inputs: 5; outputs: 2; out_grad has 2 row(s) of 5. */
    public static function darcyWeisbachLossCwPropagate(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_darcy_weisbach_loss_cw_propagate', 'double', [5, 2], $value, $stdDev, $corr, $gradient);
    }

    /** rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32 */
    public static function darcyWeisbachLossCwPropagateF32(array $value, array $stdDev, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Library::propagate('rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32', 'float', [0, 0], $value, $stdDev, $corr, $gradient);
    }

    /** Reynolds number with measured inputs. Inputs: 3; outputs: 1. */
    public static function reynoldsU(Measured $q, Measured $diameter, Measured $viscosity): MeasuredOut
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $viscosityC = Library::measuredIn($ffi, 'rm_measured', $viscosity);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_reynolds_u($qC, $diameterC, $viscosityC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_reynolds_f32_u */
    public static function reynoldsF32U(Measured $q, Measured $diameter, Measured $viscosity): MeasuredOut
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $viscosityC = Library::measuredIn($ffi, 'rm_measured_f32', $viscosity);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_reynolds_f32_u($qC, $diameterC, $viscosityC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Darcy friction factor with measured inputs. Inputs: 2; outputs: 1. */
    public static function darcyFrictionFactorU(Measured $re, Measured $relRoughness): MeasuredOut
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured', $relRoughness);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_darcy_friction_factor_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_darcy_friction_factor_f32_u */
    public static function darcyFrictionFactorF32U(Measured $re, Measured $relRoughness): MeasuredOut
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured_f32', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured_f32', $relRoughness);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_darcy_friction_factor_f32_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Colebrook factor and derivative with measured inputs. Inputs: 2; outputs: 2. */
    public static function colebrookFrictionFactorU(Measured $re, Measured $relRoughness): array
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured', $relRoughness);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_colebrook_friction_factor_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_colebrook_friction_factor_f32_u */
    public static function colebrookFrictionFactorF32U(Measured $re, Measured $relRoughness): array
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured_f32', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured_f32', $relRoughness);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_colebrook_friction_factor_f32_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Churchill friction factor with measured inputs. Inputs: 2; outputs: 1. */
    public static function churchillFrictionFactorU(Measured $re, Measured $relRoughness): MeasuredOut
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured', $relRoughness);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_churchill_friction_factor_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_churchill_friction_factor_f32_u */
    public static function churchillFrictionFactorF32U(Measured $re, Measured $relRoughness): MeasuredOut
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured_f32', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured_f32', $relRoughness);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_churchill_friction_factor_f32_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Haaland friction factor with measured inputs. Inputs: 2; outputs: 1. */
    public static function haalandFrictionFactorU(Measured $re, Measured $relRoughness): MeasuredOut
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured', $relRoughness);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_haaland_friction_factor_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_haaland_friction_factor_f32_u */
    public static function haalandFrictionFactorF32U(Measured $re, Measured $relRoughness): MeasuredOut
    {
        $ffi = Library::ffi();
        $reC = Library::measuredIn($ffi, 'rm_measured_f32', $re);
        $relRoughnessC = Library::measuredIn($ffi, 'rm_measured_f32', $relRoughness);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_haaland_friction_factor_f32_u($reC, $relRoughnessC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Darcy-Weisbach loss and derivative with measured inputs. Inputs: 5; outputs: 2. */
    public static function darcyWeisbachLossU(Measured $q, Measured $length, Measured $diameter, Measured $roughness, Measured $viscosity): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $roughnessC = Library::measuredIn($ffi, 'rm_measured', $roughness);
        $viscosityC = Library::measuredIn($ffi, 'rm_measured', $viscosity);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_darcy_weisbach_loss_u($qC, $lengthC, $diameterC, $roughnessC, $viscosityC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_darcy_weisbach_loss_f32_u */
    public static function darcyWeisbachLossF32U(Measured $q, Measured $length, Measured $diameter, Measured $roughness, Measured $viscosity): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $roughnessC = Library::measuredIn($ffi, 'rm_measured_f32', $roughness);
        $viscosityC = Library::measuredIn($ffi, 'rm_measured_f32', $viscosity);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_darcy_weisbach_loss_f32_u($qC, $lengthC, $diameterC, $roughnessC, $viscosityC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Emitter flow and derivative with measured inputs. Inputs: 3; outputs: 2. */
    public static function emitterFlowU(Measured $coefficient, Measured $exponent, Measured $pressure): array
    {
        $ffi = Library::ffi();
        $coefficientC = Library::measuredIn($ffi, 'rm_measured', $coefficient);
        $exponentC = Library::measuredIn($ffi, 'rm_measured', $exponent);
        $pressureC = Library::measuredIn($ffi, 'rm_measured', $pressure);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_emitter_flow_u($coefficientC, $exponentC, $pressureC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_emitter_flow_f32_u */
    public static function emitterFlowF32U(Measured $coefficient, Measured $exponent, Measured $pressure): array
    {
        $ffi = Library::ffi();
        $coefficientC = Library::measuredIn($ffi, 'rm_measured_f32', $coefficient);
        $exponentC = Library::measuredIn($ffi, 'rm_measured_f32', $exponent);
        $pressureC = Library::measuredIn($ffi, 'rm_measured_f32', $pressure);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_emitter_flow_f32_u($coefficientC, $exponentC, $pressureC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Pressure demand and derivative with measured inputs. Inputs: 5; outputs: 2. */
    public static function pressureDemandU(Measured $required, Measured $pMin, Measured $pRequired, Measured $pressure, Measured $exponent): array
    {
        $ffi = Library::ffi();
        $requiredC = Library::measuredIn($ffi, 'rm_measured', $required);
        $pMinC = Library::measuredIn($ffi, 'rm_measured', $pMin);
        $pRequiredC = Library::measuredIn($ffi, 'rm_measured', $pRequired);
        $pressureC = Library::measuredIn($ffi, 'rm_measured', $pressure);
        $exponentC = Library::measuredIn($ffi, 'rm_measured', $exponent);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pressure_demand_u($requiredC, $pMinC, $pRequiredC, $pressureC, $exponentC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_pressure_demand_f32_u */
    public static function pressureDemandF32U(Measured $required, Measured $pMin, Measured $pRequired, Measured $pressure, Measured $exponent): array
    {
        $ffi = Library::ffi();
        $requiredC = Library::measuredIn($ffi, 'rm_measured_f32', $required);
        $pMinC = Library::measuredIn($ffi, 'rm_measured_f32', $pMin);
        $pRequiredC = Library::measuredIn($ffi, 'rm_measured_f32', $pRequired);
        $pressureC = Library::measuredIn($ffi, 'rm_measured_f32', $pressure);
        $exponentC = Library::measuredIn($ffi, 'rm_measured_f32', $exponent);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pressure_demand_f32_u($requiredC, $pMinC, $pRequiredC, $pressureC, $exponentC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Hazen-Williams resistance with measured inputs. Inputs: 3; outputs: 1. */
    public static function hazenWilliamsResistanceU(Measured $length, Measured $diameter, Measured $c): MeasuredOut
    {
        $ffi = Library::ffi();
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $cC = Library::measuredIn($ffi, 'rm_measured', $c);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_hazen_williams_resistance_u($lengthC, $diameterC, $cC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_hazen_williams_resistance_f32_u */
    public static function hazenWilliamsResistanceF32U(Measured $length, Measured $diameter, Measured $c): MeasuredOut
    {
        $ffi = Library::ffi();
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $cC = Library::measuredIn($ffi, 'rm_measured_f32', $c);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_hazen_williams_resistance_f32_u($lengthC, $diameterC, $cC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Hazen-Williams loss and derivative with measured inputs. Inputs: 4; outputs: 2. */
    public static function hazenWilliamsLossU(Measured $q, Measured $length, Measured $diameter, Measured $c): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $cC = Library::measuredIn($ffi, 'rm_measured', $c);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_hazen_williams_loss_u($qC, $lengthC, $diameterC, $cC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_hazen_williams_loss_f32_u */
    public static function hazenWilliamsLossF32U(Measured $q, Measured $length, Measured $diameter, Measured $c): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $cC = Library::measuredIn($ffi, 'rm_measured_f32', $c);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_hazen_williams_loss_f32_u($qC, $lengthC, $diameterC, $cC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Manning loss and derivative with measured inputs. Inputs: 4; outputs: 2. */
    public static function manningLossU(Measured $q, Measured $length, Measured $diameter, Measured $n): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $nC = Library::measuredIn($ffi, 'rm_measured', $n);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_manning_loss_u($qC, $lengthC, $diameterC, $nC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_manning_loss_f32_u */
    public static function manningLossF32U(Measured $q, Measured $length, Measured $diameter, Measured $n): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $nC = Library::measuredIn($ffi, 'rm_measured_f32', $n);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_manning_loss_f32_u($qC, $lengthC, $diameterC, $nC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Minor loss and derivative with measured inputs. Inputs: 3; outputs: 2. */
    public static function minorLossU(Measured $q, Measured $diameter, Measured $k): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $kC = Library::measuredIn($ffi, 'rm_measured', $k);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_minor_loss_u($qC, $diameterC, $kC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_minor_loss_f32_u */
    public static function minorLossF32U(Measured $q, Measured $diameter, Measured $k): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $kC = Library::measuredIn($ffi, 'rm_measured_f32', $k);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_minor_loss_f32_u($qC, $diameterC, $kC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** One-point pump curve with measured inputs. Inputs: 2; outputs: 3. */
    public static function pumpCurveOnePointU(Measured $flow, Measured $head): array
    {
        $ffi = Library::ffi();
        $flowC = Library::measuredIn($ffi, 'rm_measured', $flow);
        $headC = Library::measuredIn($ffi, 'rm_measured', $head);
        $o0 = $ffi->new('rm_fluid_network_result3');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pump_curve_one_point_u($flowC, $headC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second), Library::measured($o0->third)];
    }

    /** rm_fluid_network_pump_curve_one_point_f32_u */
    public static function pumpCurveOnePointF32U(Measured $flow, Measured $head): array
    {
        $ffi = Library::ffi();
        $flowC = Library::measuredIn($ffi, 'rm_measured_f32', $flow);
        $headC = Library::measuredIn($ffi, 'rm_measured_f32', $head);
        $o0 = $ffi->new('rm_fluid_network_result3_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pump_curve_one_point_f32_u($flowC, $headC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second), Library::measured($o0->third)];
    }

    /** Pump gain and slope with measured inputs. Inputs: 5; outputs: 2. */
    public static function pumpGainU(Measured $h0, Measured $r, Measured $c, Measured $speed, Measured $q): array
    {
        $ffi = Library::ffi();
        $h0C = Library::measuredIn($ffi, 'rm_measured', $h0);
        $rC = Library::measuredIn($ffi, 'rm_measured', $r);
        $cC = Library::measuredIn($ffi, 'rm_measured', $c);
        $speedC = Library::measuredIn($ffi, 'rm_measured', $speed);
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pump_gain_u($h0C, $rC, $cC, $speedC, $qC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_pump_gain_f32_u */
    public static function pumpGainF32U(Measured $h0, Measured $r, Measured $c, Measured $speed, Measured $q): array
    {
        $ffi = Library::ffi();
        $h0C = Library::measuredIn($ffi, 'rm_measured_f32', $h0);
        $rC = Library::measuredIn($ffi, 'rm_measured_f32', $r);
        $cC = Library::measuredIn($ffi, 'rm_measured_f32', $c);
        $speedC = Library::measuredIn($ffi, 'rm_measured_f32', $speed);
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pump_gain_f32_u($h0C, $rC, $cC, $speedC, $qC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Pump flow at a head and slope with measured inputs. Inputs: 5; outputs: 2. */
    public static function pumpFlowAtHeadU(Measured $h0, Measured $r, Measured $c, Measured $speed, Measured $head): array
    {
        $ffi = Library::ffi();
        $h0C = Library::measuredIn($ffi, 'rm_measured', $h0);
        $rC = Library::measuredIn($ffi, 'rm_measured', $r);
        $cC = Library::measuredIn($ffi, 'rm_measured', $c);
        $speedC = Library::measuredIn($ffi, 'rm_measured', $speed);
        $headC = Library::measuredIn($ffi, 'rm_measured', $head);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pump_flow_at_head_u($h0C, $rC, $cC, $speedC, $headC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_pump_flow_at_head_f32_u */
    public static function pumpFlowAtHeadF32U(Measured $h0, Measured $r, Measured $c, Measured $speed, Measured $head): array
    {
        $ffi = Library::ffi();
        $h0C = Library::measuredIn($ffi, 'rm_measured_f32', $h0);
        $rC = Library::measuredIn($ffi, 'rm_measured_f32', $r);
        $cC = Library::measuredIn($ffi, 'rm_measured_f32', $c);
        $speedC = Library::measuredIn($ffi, 'rm_measured_f32', $speed);
        $headC = Library::measuredIn($ffi, 'rm_measured_f32', $head);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pump_flow_at_head_f32_u($h0C, $rC, $cC, $speedC, $headC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Bulk decay with measured inputs. Inputs: 3; outputs: 1. */
    public static function bulkDecayU(Measured $c0, Measured $k, Measured $time): MeasuredOut
    {
        $ffi = Library::ffi();
        $c0C = Library::measuredIn($ffi, 'rm_measured', $c0);
        $kC = Library::measuredIn($ffi, 'rm_measured', $k);
        $timeC = Library::measuredIn($ffi, 'rm_measured', $time);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_bulk_decay_u($c0C, $kC, $timeC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_bulk_decay_f32_u */
    public static function bulkDecayF32U(Measured $c0, Measured $k, Measured $time): MeasuredOut
    {
        $ffi = Library::ffi();
        $c0C = Library::measuredIn($ffi, 'rm_measured_f32', $c0);
        $kC = Library::measuredIn($ffi, 'rm_measured_f32', $k);
        $timeC = Library::measuredIn($ffi, 'rm_measured_f32', $time);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_bulk_decay_f32_u($c0C, $kC, $timeC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** First-order wall rate with measured inputs. Inputs: 3; outputs: 1. */
    public static function wallRateFirstOrderU(Measured $kw, Measured $kf, Measured $radius): MeasuredOut
    {
        $ffi = Library::ffi();
        $kwC = Library::measuredIn($ffi, 'rm_measured', $kw);
        $kfC = Library::measuredIn($ffi, 'rm_measured', $kf);
        $radiusC = Library::measuredIn($ffi, 'rm_measured', $radius);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_wall_rate_first_order_u($kwC, $kfC, $radiusC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_wall_rate_first_order_f32_u */
    public static function wallRateFirstOrderF32U(Measured $kw, Measured $kf, Measured $radius): MeasuredOut
    {
        $ffi = Library::ffi();
        $kwC = Library::measuredIn($ffi, 'rm_measured_f32', $kw);
        $kfC = Library::measuredIn($ffi, 'rm_measured_f32', $kf);
        $radiusC = Library::measuredIn($ffi, 'rm_measured_f32', $radius);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_wall_rate_first_order_f32_u($kwC, $kfC, $radiusC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Pipe travel time with measured inputs. Inputs: 3; outputs: 1. */
    public static function pipeTravelTimeU(Measured $length, Measured $diameter, Measured $flow): MeasuredOut
    {
        $ffi = Library::ffi();
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $flowC = Library::measuredIn($ffi, 'rm_measured', $flow);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pipe_travel_time_u($lengthC, $diameterC, $flowC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_pipe_travel_time_f32_u */
    public static function pipeTravelTimeF32U(Measured $length, Measured $diameter, Measured $flow): MeasuredOut
    {
        $ffi = Library::ffi();
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $flowC = Library::measuredIn($ffi, 'rm_measured_f32', $flow);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pipe_travel_time_f32_u($lengthC, $diameterC, $flowC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Pipe outlet concentration with measured inputs. Inputs: 5; outputs: 1. */
    public static function pipeStepOutletLagU(Measured $cOld, Measured $cNew, Measured $k, Measured $travelTime, Measured $time): MeasuredOut
    {
        $ffi = Library::ffi();
        $cOldC = Library::measuredIn($ffi, 'rm_measured', $cOld);
        $cNewC = Library::measuredIn($ffi, 'rm_measured', $cNew);
        $kC = Library::measuredIn($ffi, 'rm_measured', $k);
        $travelTimeC = Library::measuredIn($ffi, 'rm_measured', $travelTime);
        $timeC = Library::measuredIn($ffi, 'rm_measured', $time);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pipe_step_outlet_lag_u($cOldC, $cNewC, $kC, $travelTimeC, $timeC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_pipe_step_outlet_lag_f32_u */
    public static function pipeStepOutletLagF32U(Measured $cOld, Measured $cNew, Measured $k, Measured $travelTime, Measured $time): MeasuredOut
    {
        $ffi = Library::ffi();
        $cOldC = Library::measuredIn($ffi, 'rm_measured_f32', $cOld);
        $cNewC = Library::measuredIn($ffi, 'rm_measured_f32', $cNew);
        $kC = Library::measuredIn($ffi, 'rm_measured_f32', $k);
        $travelTimeC = Library::measuredIn($ffi, 'rm_measured_f32', $travelTime);
        $timeC = Library::measuredIn($ffi, 'rm_measured_f32', $time);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_pipe_step_outlet_lag_f32_u($cOldC, $cNewC, $kC, $travelTimeC, $timeC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Complete-mix tank step with measured inputs. Inputs: 6; outputs: 1. */
    public static function tankCmixStepU(Measured $volume, Measured $conc, Measured $cIn, Measured $inflow, Measured $outflow, Measured $dt): MeasuredOut
    {
        $ffi = Library::ffi();
        $volumeC = Library::measuredIn($ffi, 'rm_measured', $volume);
        $concC = Library::measuredIn($ffi, 'rm_measured', $conc);
        $cInC = Library::measuredIn($ffi, 'rm_measured', $cIn);
        $inflowC = Library::measuredIn($ffi, 'rm_measured', $inflow);
        $outflowC = Library::measuredIn($ffi, 'rm_measured', $outflow);
        $dtC = Library::measuredIn($ffi, 'rm_measured', $dt);
        $o0 = $ffi->new('rm_measured_out');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_tank_cmix_step_u($volumeC, $concC, $cInC, $inflowC, $outflowC, $dtC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** rm_fluid_network_tank_cmix_step_f32_u */
    public static function tankCmixStepF32U(Measured $volume, Measured $conc, Measured $cIn, Measured $inflow, Measured $outflow, Measured $dt): MeasuredOut
    {
        $ffi = Library::ffi();
        $volumeC = Library::measuredIn($ffi, 'rm_measured_f32', $volume);
        $concC = Library::measuredIn($ffi, 'rm_measured_f32', $conc);
        $cInC = Library::measuredIn($ffi, 'rm_measured_f32', $cIn);
        $inflowC = Library::measuredIn($ffi, 'rm_measured_f32', $inflow);
        $outflowC = Library::measuredIn($ffi, 'rm_measured_f32', $outflow);
        $dtC = Library::measuredIn($ffi, 'rm_measured_f32', $dt);
        $o0 = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_tank_cmix_step_f32_u($volumeC, $concC, $cInC, $inflowC, $outflowC, $dtC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return Library::measured($o0);
    }

    /** Hazen-Williams loss, RHW variant with measured inputs. Inputs: 4; outputs: 2. */
    public static function hazenWilliamsLossRhwU(Measured $q, Measured $length, Measured $diameter, Measured $c): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $cC = Library::measuredIn($ffi, 'rm_measured', $c);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_hazen_williams_loss_rhw_u($qC, $lengthC, $diameterC, $cC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_hazen_williams_loss_rhw_f32_u */
    public static function hazenWilliamsLossRhwF32U(Measured $q, Measured $length, Measured $diameter, Measured $c): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $cC = Library::measuredIn($ffi, 'rm_measured_f32', $c);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_hazen_williams_loss_rhw_f32_u($qC, $lengthC, $diameterC, $cC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** Darcy-Weisbach loss, Colebrook variant with measured inputs. Inputs: 5; outputs: 2. */
    public static function darcyWeisbachLossCwU(Measured $q, Measured $length, Measured $diameter, Measured $roughness, Measured $viscosity): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured', $diameter);
        $roughnessC = Library::measuredIn($ffi, 'rm_measured', $roughness);
        $viscosityC = Library::measuredIn($ffi, 'rm_measured', $viscosity);
        $o0 = $ffi->new('rm_fluid_network_result2');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_darcy_weisbach_loss_cw_u($qC, $lengthC, $diameterC, $roughnessC, $viscosityC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }

    /** rm_fluid_network_darcy_weisbach_loss_cw_f32_u */
    public static function darcyWeisbachLossCwF32U(Measured $q, Measured $length, Measured $diameter, Measured $roughness, Measured $viscosity): array
    {
        $ffi = Library::ffi();
        $qC = Library::measuredIn($ffi, 'rm_measured_f32', $q);
        $lengthC = Library::measuredIn($ffi, 'rm_measured_f32', $length);
        $diameterC = Library::measuredIn($ffi, 'rm_measured_f32', $diameter);
        $roughnessC = Library::measuredIn($ffi, 'rm_measured_f32', $roughness);
        $viscosityC = Library::measuredIn($ffi, 'rm_measured_f32', $viscosity);
        $o0 = $ffi->new('rm_fluid_network_result2_f32');
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->rm_fluid_network_darcy_weisbach_loss_cw_f32_u($qC, $lengthC, $diameterC, $roughnessC, $viscosityC, FFI::addr($o0), FFI::addr($detail));
        Library::check($code, $detail);
        return [Library::measured($o0->first), Library::measured($o0->second)];
    }
}
