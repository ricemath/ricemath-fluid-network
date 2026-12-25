package com.ricemath.fluidnetwork;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.util.Optional;

/**
 * Pipe network functions of the ricemath fluid network library. Each method calls the C library.
 * A method of the single precision form takes {@code float} values and returns {@code float} values;
 * a method without a real argument has the name of the double form plus {@code F32}.
 * A call that the library rejects throws {@link FluidNetworkException}.
 */
public final class FluidNetwork {
    private FluidNetwork() {
    }

    /**
     * A tank with a constant cross section.
     *
     * @param elevation bottom elevation in m
     * @param initLevel start level in m
     * @param minLevel minimum level in m
     * @param maxLevel maximum level in m
     * @param diameter diameter in m
     */
    public record Tank(double elevation, double initLevel, double minLevel, double maxLevel, double diameter) {
    }

    /**
     * A pipe.
     *
     * @param start index of the start node
     * @param end index of the end node
     * @param length length in m
     * @param diameter diameter in m
     * @param roughness roughness for the loss law
     * @param minorLoss minor loss coefficient
     * @param open true when the pipe is open
     */
    public record Pipe(long start, long end, double length, double diameter, double roughness, double minorLoss,
            boolean open) {
    }

    /**
     * A loss law.
     *
     * @param kind 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning
     * @param viscosity kinematic viscosity in m^2/s for Darcy-Weisbach
     */
    public record Law(int kind, double viscosity) {
    }

    /**
     * Section counts of an input text.
     *
     * @param junctions junction count
     * @param reservoirs reservoir count
     * @param tanks tank count
     * @param pipes pipe count
     */
    public record InpCounts(long junctions, long reservoirs, long tanks, long pipes) {
    }

    /**
     * The TIMES section in seconds.
     *
     * @param duration duration in s
     * @param hydraulicStep hydraulic step in s
     * @param patternStep pattern step in s
     */
    public record InpTimes(double duration, double hydraulicStep, double patternStep) {
    }

    /**
     * The result of a sparse solve.
     *
     * @param x the solution
     * @param iterations the iteration count
     */
    public record PcgResult(double[] x, long iterations) {
    }

    /**
     * The result of a sparse solve in single precision.
     *
     * @param x the solution
     * @param iterations the iteration count
     */
    public record PcgResultF32(float[] x, long iterations) {
    }

    private static double[] wide(float[] data) {
        double[] out = new double[data.length];
        for (int i = 0; i < data.length; i++) {
            out[i] = data[i];
        }
        return out;
    }

    private static float[] narrow(double[] data) {
        float[] out = new float[data.length];
        for (int i = 0; i < data.length; i++) {
            out[i] = (float) data[i];
        }
        return out;
    }

    /**
     * Returns the version text of the C library.
     *
     * @return the version
     */
    @SuppressWarnings("restricted") // The C function returns a static NUL-terminated string.
    public static String version() {
        try {
            var handle = Native.handle("rm_fluidnetwork_version",
                    java.lang.foreign.FunctionDescriptor.of(ValueLayout.ADDRESS));
            MemorySegment text = (MemorySegment) handle.invokeWithArguments();
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("call of version failed", error);
        }
    }

    private static double reynoldsImpl(boolean f32, double q, double diameter, double viscosity) {
        try (Call c = new Call("reynolds", f32)) {
            c.real(q);
            c.real(diameter);
            c.real(viscosity);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Reynolds number.
     *
     * @param q flow in m^3/s
     * @param diameter pipe diameter in m
     * @param viscosity kinematic viscosity in m^2/s
     * @return the Reynolds number
     */
    public static double reynolds(double q, double diameter, double viscosity) {
        return reynoldsImpl(false, q, diameter, viscosity);
    }

    /**
     * Reynolds number. Single precision form.
     *
     * @param q flow in m^3/s
     * @param diameter pipe diameter in m
     * @param viscosity kinematic viscosity in m^2/s
     * @return the Reynolds number
     */
    public static float reynolds(float q, float diameter, float viscosity) {
        return (float) reynoldsImpl(true, q, diameter, viscosity);
    }

    private static double darcyFrictionFactorImpl(boolean f32, double re, double relRoughness) {
        try (Call c = new Call("darcy_friction_factor", f32)) {
            c.real(re);
            c.real(relRoughness);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Darcy friction factor.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return the friction factor
     */
    public static double darcyFrictionFactor(double re, double relRoughness) {
        return darcyFrictionFactorImpl(false, re, relRoughness);
    }

    /**
     * Darcy friction factor. Single precision form.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return the friction factor
     */
    public static float darcyFrictionFactor(float re, float relRoughness) {
        return (float) darcyFrictionFactorImpl(true, re, relRoughness);
    }

    private static double churchillFrictionFactorImpl(boolean f32, double re, double relRoughness) {
        try (Call c = new Call("churchill_friction_factor", f32)) {
            c.real(re);
            c.real(relRoughness);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Churchill friction factor.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return the friction factor
     */
    public static double churchillFrictionFactor(double re, double relRoughness) {
        return churchillFrictionFactorImpl(false, re, relRoughness);
    }

    /**
     * Churchill friction factor. Single precision form.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return the friction factor
     */
    public static float churchillFrictionFactor(float re, float relRoughness) {
        return (float) churchillFrictionFactorImpl(true, re, relRoughness);
    }

    private static double haalandFrictionFactorImpl(boolean f32, double re, double relRoughness) {
        try (Call c = new Call("haaland_friction_factor", f32)) {
            c.real(re);
            c.real(relRoughness);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Haaland friction factor.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return the friction factor
     */
    public static double haalandFrictionFactor(double re, double relRoughness) {
        return haalandFrictionFactorImpl(false, re, relRoughness);
    }

    /**
     * Haaland friction factor. Single precision form.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return the friction factor
     */
    public static float haalandFrictionFactor(float re, float relRoughness) {
        return (float) haalandFrictionFactorImpl(true, re, relRoughness);
    }

    private static double hazenWilliamsResistanceImpl(boolean f32, double length, double diameter, double coefficient) {
        try (Call c = new Call("hazen_williams_resistance", f32)) {
            c.real(length);
            c.real(diameter);
            c.real(coefficient);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Hazen-Williams resistance.
     *
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param c Hazen-Williams coefficient
     * @return the resistance
     */
    public static double hazenWilliamsResistance(double length, double diameter, double c) {
        return hazenWilliamsResistanceImpl(false, length, diameter, c);
    }

    /**
     * Hazen-Williams resistance. Single precision form.
     *
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param c Hazen-Williams coefficient
     * @return the resistance
     */
    public static float hazenWilliamsResistance(float length, float diameter, float c) {
        return (float) hazenWilliamsResistanceImpl(true, length, diameter, c);
    }

    private static double bulkDecayImpl(boolean f32, double c0, double k, double time) {
        try (Call c = new Call("bulk_decay", f32)) {
            c.real(c0);
            c.real(k);
            c.real(time);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Water quality: first-order bulk decay in mg/L.
     *
     * @param c0 start concentration in mg/L
     * @param k rate in 1/s
     * @param time time in s
     * @return the concentration
     */
    public static double bulkDecay(double c0, double k, double time) {
        return bulkDecayImpl(false, c0, k, time);
    }

    /**
     * Water quality: first-order bulk decay in mg/L. Single precision form.
     *
     * @param c0 start concentration in mg/L
     * @param k rate in 1/s
     * @param time time in s
     * @return the concentration
     */
    public static float bulkDecay(float c0, float k, float time) {
        return (float) bulkDecayImpl(true, c0, k, time);
    }

    private static double wallRateFirstOrderImpl(boolean f32, double kw, double kf, double radius) {
        try (Call c = new Call("wall_rate_first_order", f32)) {
            c.real(kw);
            c.real(kf);
            c.real(radius);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Water quality: first-order wall rate with mass transfer, in 1/s.
     *
     * @param kw wall rate
     * @param kf mass transfer rate
     * @param radius pipe radius in m
     * @return the rate in 1/s
     */
    public static double wallRateFirstOrder(double kw, double kf, double radius) {
        return wallRateFirstOrderImpl(false, kw, kf, radius);
    }

    /**
     * Water quality: first-order wall rate with mass transfer, in 1/s. Single precision form.
     *
     * @param kw wall rate
     * @param kf mass transfer rate
     * @param radius pipe radius in m
     * @return the rate in 1/s
     */
    public static float wallRateFirstOrder(float kw, float kf, float radius) {
        return (float) wallRateFirstOrderImpl(true, kw, kf, radius);
    }

    private static double pipeTravelTimeImpl(boolean f32, double length, double diameter, double flow) {
        try (Call c = new Call("pipe_travel_time", f32)) {
            c.real(length);
            c.real(diameter);
            c.real(flow);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Water quality: pipe travel time in s.
     *
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param flow flow in m^3/s
     * @return the time in s
     */
    public static double pipeTravelTime(double length, double diameter, double flow) {
        return pipeTravelTimeImpl(false, length, diameter, flow);
    }

    /**
     * Water quality: pipe travel time in s. Single precision form.
     *
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param flow flow in m^3/s
     * @return the time in s
     */
    public static float pipeTravelTime(float length, float diameter, float flow) {
        return (float) pipeTravelTimeImpl(true, length, diameter, flow);
    }

    private static double pipeStepOutletLagImpl(boolean f32, double cOld, double cNew, double k, double travelTime, double time) {
        try (Call c = new Call("pipe_step_outlet_lag", f32)) {
            c.real(cOld);
            c.real(cNew);
            c.real(k);
            c.real(travelTime);
            c.real(time);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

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
    public static double pipeStepOutletLag(double cOld, double cNew, double k, double travelTime, double time) {
        return pipeStepOutletLagImpl(false, cOld, cNew, k, travelTime, time);
    }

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
    public static float pipeStepOutletLag(float cOld, float cNew, float k, float travelTime, float time) {
        return (float) pipeStepOutletLagImpl(true, cOld, cNew, k, travelTime, time);
    }

    private static double tankCmixStepImpl(boolean f32, double volume, double conc, double cIn, double inflow, double outflow, double dt) {
        try (Call c = new Call("tank_cmix_step", f32)) {
            c.real(volume);
            c.real(conc);
            c.real(cIn);
            c.real(inflow);
            c.real(outflow);
            c.real(dt);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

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
    public static double tankCmixStep(double volume, double conc, double cIn, double inflow, double outflow, double dt) {
        return tankCmixStepImpl(false, volume, conc, cIn, inflow, outflow, dt);
    }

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
    public static float tankCmixStep(float volume, float conc, float cIn, float inflow, float outflow, float dt) {
        return (float) tankCmixStepImpl(true, volume, conc, cIn, inflow, outflow, dt);
    }

    private static double[] emitterFlowImpl(boolean f32, double coefficient, double exponent, double pressure) {
        try (Call c = new Call("emitter_flow", f32)) {
            c.real(coefficient);
            c.real(exponent);
            c.real(pressure);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Emitter flow in m^3/s and derivative per m of pressure head.
     *
     * @param coefficient emitter coefficient
     * @param exponent emitter exponent
     * @param pressure pressure head in m
     * @return flow and derivative
     */
    public static double[] emitterFlow(double coefficient, double exponent, double pressure) {
        return emitterFlowImpl(false, coefficient, exponent, pressure);
    }

    /**
     * Emitter flow in m^3/s and derivative per m of pressure head. Single precision form.
     *
     * @param coefficient emitter coefficient
     * @param exponent emitter exponent
     * @param pressure pressure head in m
     * @return flow and derivative
     */
    public static float[] emitterFlow(float coefficient, float exponent, float pressure) {
        return narrow(emitterFlowImpl(true, coefficient, exponent, pressure));
    }

    private static double[] pressureDemandImpl(boolean f32, double required, double pMin, double pRequired, double pressure, double exponent) {
        try (Call c = new Call("pressure_demand", f32)) {
            c.real(required);
            c.real(pMin);
            c.real(pRequired);
            c.real(pressure);
            c.real(exponent);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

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
    public static double[] pressureDemand(double required, double pMin, double pRequired, double pressure, double exponent) {
        return pressureDemandImpl(false, required, pMin, pRequired, pressure, exponent);
    }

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
    public static float[] pressureDemand(float required, float pMin, float pRequired, float pressure, float exponent) {
        return narrow(pressureDemandImpl(true, required, pMin, pRequired, pressure, exponent));
    }

    private static double[] darcyWeisbachLossImpl(boolean f32, double q, double length, double diameter, double roughness, double viscosity) {
        try (Call c = new Call("darcy_weisbach_loss", f32)) {
            c.real(q);
            c.real(length);
            c.real(diameter);
            c.real(roughness);
            c.real(viscosity);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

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
    public static double[] darcyWeisbachLoss(double q, double length, double diameter, double roughness, double viscosity) {
        return darcyWeisbachLossImpl(false, q, length, diameter, roughness, viscosity);
    }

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
    public static float[] darcyWeisbachLoss(float q, float length, float diameter, float roughness, float viscosity) {
        return narrow(darcyWeisbachLossImpl(true, q, length, diameter, roughness, viscosity));
    }

    private static double[] colebrookFrictionFactorImpl(boolean f32, double re, double relRoughness) {
        try (Call c = new Call("colebrook_friction_factor", f32)) {
            c.real(re);
            c.real(relRoughness);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Colebrook factor and derivative.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return factor and derivative
     */
    public static double[] colebrookFrictionFactor(double re, double relRoughness) {
        return colebrookFrictionFactorImpl(false, re, relRoughness);
    }

    /**
     * Colebrook factor and derivative. Single precision form.
     *
     * @param re Reynolds number
     * @param relRoughness relative roughness
     * @return factor and derivative
     */
    public static float[] colebrookFrictionFactor(float re, float relRoughness) {
        return narrow(colebrookFrictionFactorImpl(true, re, relRoughness));
    }

    private static double[] hazenWilliamsLossImpl(boolean f32, double q, double length, double diameter, double coefficient) {
        try (Call c = new Call("hazen_williams_loss", f32)) {
            c.real(q);
            c.real(length);
            c.real(diameter);
            c.real(coefficient);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Hazen-Williams loss and derivative.
     *
     * @param q flow in m^3/s
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param c Hazen-Williams coefficient
     * @return loss in m and derivative
     */
    public static double[] hazenWilliamsLoss(double q, double length, double diameter, double c) {
        return hazenWilliamsLossImpl(false, q, length, diameter, c);
    }

    /**
     * Hazen-Williams loss and derivative. Single precision form.
     *
     * @param q flow in m^3/s
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param c Hazen-Williams coefficient
     * @return loss in m and derivative
     */
    public static float[] hazenWilliamsLoss(float q, float length, float diameter, float c) {
        return narrow(hazenWilliamsLossImpl(true, q, length, diameter, c));
    }

    private static double[] manningLossImpl(boolean f32, double q, double length, double diameter, double n) {
        try (Call c = new Call("manning_loss", f32)) {
            c.real(q);
            c.real(length);
            c.real(diameter);
            c.real(n);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Manning loss and derivative.
     *
     * @param q flow in m^3/s
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param n Manning coefficient
     * @return loss in m and derivative
     */
    public static double[] manningLoss(double q, double length, double diameter, double n) {
        return manningLossImpl(false, q, length, diameter, n);
    }

    /**
     * Manning loss and derivative. Single precision form.
     *
     * @param q flow in m^3/s
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param n Manning coefficient
     * @return loss in m and derivative
     */
    public static float[] manningLoss(float q, float length, float diameter, float n) {
        return narrow(manningLossImpl(true, q, length, diameter, n));
    }

    private static double[] minorLossImpl(boolean f32, double q, double diameter, double k) {
        try (Call c = new Call("minor_loss", f32)) {
            c.real(q);
            c.real(diameter);
            c.real(k);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Minor loss and derivative.
     *
     * @param q flow in m^3/s
     * @param diameter pipe diameter in m
     * @param k loss coefficient
     * @return loss in m and derivative
     */
    public static double[] minorLoss(double q, double diameter, double k) {
        return minorLossImpl(false, q, diameter, k);
    }

    /**
     * Minor loss and derivative. Single precision form.
     *
     * @param q flow in m^3/s
     * @param diameter pipe diameter in m
     * @param k loss coefficient
     * @return loss in m and derivative
     */
    public static float[] minorLoss(float q, float diameter, float k) {
        return narrow(minorLossImpl(true, q, diameter, k));
    }

    private static double[] hazenWilliamsLossRhwImpl(boolean f32, double q, double length, double diameter, double coefficient) {
        try (Call c = new Call("hazen_williams_loss_rhw", f32)) {
            c.real(q);
            c.real(length);
            c.real(diameter);
            c.real(coefficient);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Hazen-Williams loss in the rounded form and derivative.
     *
     * @param q flow in m^3/s
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param c Hazen-Williams coefficient
     * @return loss in m and derivative
     */
    public static double[] hazenWilliamsLossRhw(double q, double length, double diameter, double c) {
        return hazenWilliamsLossRhwImpl(false, q, length, diameter, c);
    }

    /**
     * Hazen-Williams loss in the rounded form and derivative. Single precision form.
     *
     * @param q flow in m^3/s
     * @param length pipe length in m
     * @param diameter pipe diameter in m
     * @param c Hazen-Williams coefficient
     * @return loss in m and derivative
     */
    public static float[] hazenWilliamsLossRhw(float q, float length, float diameter, float c) {
        return narrow(hazenWilliamsLossRhwImpl(true, q, length, diameter, c));
    }

    private static double[] darcyWeisbachLossCwImpl(boolean f32, double q, double length, double diameter, double roughness, double viscosity) {
        try (Call c = new Call("darcy_weisbach_loss_cw", f32)) {
            c.real(q);
            c.real(length);
            c.real(diameter);
            c.real(roughness);
            c.real(viscosity);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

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
    public static double[] darcyWeisbachLossCw(double q, double length, double diameter, double roughness, double viscosity) {
        return darcyWeisbachLossCwImpl(false, q, length, diameter, roughness, viscosity);
    }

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
    public static float[] darcyWeisbachLossCw(float q, float length, float diameter, float roughness, float viscosity) {
        return narrow(darcyWeisbachLossCwImpl(true, q, length, diameter, roughness, viscosity));
    }

    private static double[] pumpCurveOnePointImpl(boolean f32, double flow, double head) {
        try (Call c = new Call("pump_curve_one_point", f32)) {
            c.real(flow);
            c.real(head);
            MemorySegment o = c.out(3);
            c.run();
            return c.read(o, 3);
        }
    }

    /**
     * Pump curve [h0, r, c] from one point.
     *
     * @param flow flow in m^3/s
     * @param head head in m
     * @return the three curve values
     */
    public static double[] pumpCurveOnePoint(double flow, double head) {
        return pumpCurveOnePointImpl(false, flow, head);
    }

    /**
     * Pump curve [h0, r, c] from one point. Single precision form.
     *
     * @param flow flow in m^3/s
     * @param head head in m
     * @return the three curve values
     */
    public static float[] pumpCurveOnePoint(float flow, float head) {
        return narrow(pumpCurveOnePointImpl(true, flow, head));
    }

    private static double[] pumpCurveThreePointsImpl(boolean f32, double[] points) {
        if (points.length != 6) { throw new IllegalArgumentException("points must hold 6 values"); }
        try (Call c = new Call("pump_curve_three_points", f32)) {
            c.in(points);
            MemorySegment o = c.out(3);
            c.run();
            return c.read(o, 3);
        }
    }

    /**
     * Pump curve [h0, r, c] from three [flow, head] points.
     *
     * @param points six values: flow and head of three points
     * @return the three curve values
     */
    public static double[] pumpCurveThreePoints(double[] points) {
        return pumpCurveThreePointsImpl(false, points);
    }

    /**
     * Pump curve [h0, r, c] from three [flow, head] points. Single precision form.
     *
     * @param points six values: flow and head of three points
     * @return the three curve values
     */
    public static float[] pumpCurveThreePoints(float[] points) {
        return narrow(pumpCurveThreePointsImpl(true, wide(points)));
    }

    private static double[] pumpGainImpl(boolean f32, double[] curve, double speed, double q) {
        if (curve.length != 3) { throw new IllegalArgumentException("curve must hold 3 values"); }
        try (Call c = new Call("pump_gain", f32)) {
            c.in(curve);
            c.real(speed);
            c.real(q);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Pump gain and derivative.
     *
     * @param curve the three curve values
     * @param speed relative speed
     * @param q flow in m^3/s
     * @return gain and derivative
     */
    public static double[] pumpGain(double[] curve, double speed, double q) {
        return pumpGainImpl(false, curve, speed, q);
    }

    /**
     * Pump gain and derivative. Single precision form.
     *
     * @param curve the three curve values
     * @param speed relative speed
     * @param q flow in m^3/s
     * @return gain and derivative
     */
    public static float[] pumpGain(float[] curve, float speed, float q) {
        return narrow(pumpGainImpl(true, wide(curve), speed, q));
    }

    private static double[] pumpFlowAtHeadImpl(boolean f32, double[] curve, double speed, double head) {
        if (curve.length != 3) { throw new IllegalArgumentException("curve must hold 3 values"); }
        try (Call c = new Call("pump_flow_at_head", f32)) {
            c.in(curve);
            c.real(speed);
            c.real(head);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Pump flow at a head and derivative.
     *
     * @param curve the three curve values
     * @param speed relative speed
     * @param head head in m
     * @return flow and derivative
     */
    public static double[] pumpFlowAtHead(double[] curve, double speed, double head) {
        return pumpFlowAtHeadImpl(false, curve, speed, head);
    }

    /**
     * Pump flow at a head and derivative. Single precision form.
     *
     * @param curve the three curve values
     * @param speed relative speed
     * @param head head in m
     * @return flow and derivative
     */
    public static float[] pumpFlowAtHead(float[] curve, float speed, float head) {
        return narrow(pumpFlowAtHeadImpl(true, wide(curve), speed, head));
    }

    private static double tankAreaImpl(boolean f32, Tank tank) {
        try (Call c = new Call("tank_area", f32)) {
            c.in(new double[] {tank.elevation(), tank.initLevel(), tank.minLevel(), tank.maxLevel(), tank.diameter()});
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Tank area in m^2.
     *
     * @param tank the tank
     * @return the area
     */
    public static double tankArea(Tank tank) {
        return tankAreaImpl(false, tank);
    }

    /**
     * Tank area in m^2. Single precision form.
     *
     * @param tank the tank
     * @return the area
     */
    public static float tankAreaF32(Tank tank) {
        return (float) tankAreaImpl(true, tank);
    }

    private static double tankVolumeImpl(boolean f32, Tank tank, double level) {
        try (Call c = new Call("tank_volume", f32)) {
            c.in(new double[] {tank.elevation(), tank.initLevel(), tank.minLevel(), tank.maxLevel(), tank.diameter()});
            c.real(level);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Tank volume in m^3.
     *
     * @param tank the tank
     * @param level water level in m
     * @return the volume
     */
    public static double tankVolume(Tank tank, double level) {
        return tankVolumeImpl(false, tank, level);
    }

    /**
     * Tank volume in m^3. Single precision form.
     *
     * @param tank the tank
     * @param level water level in m
     * @return the volume
     */
    public static float tankVolume(Tank tank, float level) {
        return (float) tankVolumeImpl(true, tank, level);
    }

    private static double tankStepImpl(boolean f32, Tank tank, double level, double inflow, double dt) {
        try (Call c = new Call("tank_step", f32)) {
            c.in(new double[] {tank.elevation(), tank.initLevel(), tank.minLevel(), tank.maxLevel(), tank.diameter()});
            c.real(level);
            c.real(inflow);
            c.real(dt);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Tank level after one step.
     *
     * @param tank the tank
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @param dt step in s
     * @return the new level
     */
    public static double tankStep(Tank tank, double level, double inflow, double dt) {
        return tankStepImpl(false, tank, level, inflow, dt);
    }

    /**
     * Tank level after one step. Single precision form.
     *
     * @param tank the tank
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @param dt step in s
     * @return the new level
     */
    public static float tankStep(Tank tank, float level, float inflow, float dt) {
        return (float) tankStepImpl(true, tank, level, inflow, dt);
    }

    private static double tankFillTimeImpl(boolean f32, Tank tank, double level, double inflow) {
        try (Call c = new Call("tank_fill_time", f32)) {
            c.in(new double[] {tank.elevation(), tank.initLevel(), tank.minLevel(), tank.maxLevel(), tank.diameter()});
            c.real(level);
            c.real(inflow);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Tank fill time in s.
     *
     * @param tank the tank
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @return the time
     */
    public static double tankFillTime(Tank tank, double level, double inflow) {
        return tankFillTimeImpl(false, tank, level, inflow);
    }

    /**
     * Tank fill time in s. Single precision form.
     *
     * @param tank the tank
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @return the time
     */
    public static float tankFillTime(Tank tank, float level, float inflow) {
        return (float) tankFillTimeImpl(true, tank, level, inflow);
    }

    private static double[] tankEventTimeLinImpl(boolean f32, Tank tank, double level, double target, double inflow) {
        try (Call c = new Call("tank_event_time_lin", f32)) {
            c.in(new double[] {tank.elevation(), tank.initLevel(), tank.minLevel(), tank.maxLevel(), tank.diameter()});
            c.real(level);
            c.real(target);
            c.real(inflow);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Time to a level in a tank, LIN.
     *
     * @param tank the tank
     * @param level water level in m
     * @param target target level in m
     * @param inflow inflow in m^3/s
     * @return the time, and 1 when an event exists, else 0
     */
    public static double[] tankEventTimeLin(Tank tank, double level, double target, double inflow) {
        return tankEventTimeLinImpl(false, tank, level, target, inflow);
    }

    /**
     * Time to a level in a tank, LIN. Single precision form.
     *
     * @param tank the tank
     * @param level water level in m
     * @param target target level in m
     * @param inflow inflow in m^3/s
     * @return the time, and 1 when an event exists, else 0
     */
    public static float[] tankEventTimeLin(Tank tank, float level, float target, float inflow) {
        return narrow(tankEventTimeLinImpl(true, tank, level, target, inflow));
    }

    private static double patternFactorImpl(boolean f32, double[] factors, double step, double time) {
        try (Call c = new Call("pattern_factor", f32)) {
            c.in(factors).size(factors.length);
            c.real(step);
            c.real(time);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Pattern factor at a time.
     *
     * @param factors the pattern multipliers
     * @param step pattern step in s
     * @param time time in s
     * @return the factor
     */
    public static double patternFactor(double[] factors, double step, double time) {
        return patternFactorImpl(false, factors, step, time);
    }

    /**
     * Pattern factor at a time. Single precision form.
     *
     * @param factors the pattern multipliers
     * @param step pattern step in s
     * @param time time in s
     * @return the factor
     */
    public static float patternFactor(float[] factors, float step, float time) {
        return (float) patternFactorImpl(true, wide(factors), step, time);
    }

    private static double curveTankVolumeImpl(boolean f32, double[] curve, double level) {
        if (curve.length % 2 != 0) { throw new IllegalArgumentException("curve must hold pairs"); }
        try (Call c = new Call("curve_tank_volume", f32)) {
            c.in(curve).size(curve.length / 2);
            c.real(level);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Volume of a curve tank.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @return the volume
     */
    public static double curveTankVolume(double[] curve, double level) {
        return curveTankVolumeImpl(false, curve, level);
    }

    /**
     * Volume of a curve tank. Single precision form.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @return the volume
     */
    public static float curveTankVolume(float[] curve, float level) {
        return (float) curveTankVolumeImpl(true, wide(curve), level);
    }

    private static double curveTankLevelImpl(boolean f32, double[] curve, double volume) {
        if (curve.length % 2 != 0) { throw new IllegalArgumentException("curve must hold pairs"); }
        try (Call c = new Call("curve_tank_level", f32)) {
            c.in(curve).size(curve.length / 2);
            c.real(volume);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Level of a curve tank.
     *
     * @param curve level and volume pairs, flat
     * @param volume volume in m^3
     * @return the level
     */
    public static double curveTankLevel(double[] curve, double volume) {
        return curveTankLevelImpl(false, curve, volume);
    }

    /**
     * Level of a curve tank. Single precision form.
     *
     * @param curve level and volume pairs, flat
     * @param volume volume in m^3
     * @return the level
     */
    public static float curveTankLevel(float[] curve, float volume) {
        return (float) curveTankLevelImpl(true, wide(curve), volume);
    }

    private static double curveTankFillTimeImpl(boolean f32, double[] curve, double level, double inflow) {
        if (curve.length % 2 != 0) { throw new IllegalArgumentException("curve must hold pairs"); }
        try (Call c = new Call("curve_tank_fill_time", f32)) {
            c.in(curve).size(curve.length / 2);
            c.real(level);
            c.real(inflow);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Curve tank fill time in s.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @return the time
     */
    public static double curveTankFillTime(double[] curve, double level, double inflow) {
        return curveTankFillTimeImpl(false, curve, level, inflow);
    }

    /**
     * Curve tank fill time in s. Single precision form.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @return the time
     */
    public static float curveTankFillTime(float[] curve, float level, float inflow) {
        return (float) curveTankFillTimeImpl(true, wide(curve), level, inflow);
    }

    private static double curveTankStepImpl(boolean f32, double[] curve, double level, double inflow, double dt) {
        if (curve.length % 2 != 0) { throw new IllegalArgumentException("curve must hold pairs"); }
        try (Call c = new Call("curve_tank_step", f32)) {
            c.in(curve).size(curve.length / 2);
            c.real(level);
            c.real(inflow);
            c.real(dt);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Curve tank level after one step.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @param dt step in s
     * @return the new level
     */
    public static double curveTankStep(double[] curve, double level, double inflow, double dt) {
        return curveTankStepImpl(false, curve, level, inflow, dt);
    }

    /**
     * Curve tank level after one step. Single precision form.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @param inflow inflow in m^3/s
     * @param dt step in s
     * @return the new level
     */
    public static float curveTankStep(float[] curve, float level, float inflow, float dt) {
        return (float) curveTankStepImpl(true, wide(curve), level, inflow, dt);
    }

    private static double[] curveTankEventTimeLinImpl(boolean f32, double[] curve, double level, double target, double inflow) {
        if (curve.length % 2 != 0) { throw new IllegalArgumentException("curve must hold pairs"); }
        try (Call c = new Call("curve_tank_event_time_lin", f32)) {
            c.in(curve).size(curve.length / 2);
            c.real(level);
            c.real(target);
            c.real(inflow);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Time to a level in a curve tank, LIN.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @param target target level in m
     * @param inflow inflow in m^3/s
     * @return the time, and 1 when an event exists, else 0
     */
    public static double[] curveTankEventTimeLin(double[] curve, double level, double target, double inflow) {
        return curveTankEventTimeLinImpl(false, curve, level, target, inflow);
    }

    /**
     * Time to a level in a curve tank, LIN. Single precision form.
     *
     * @param curve level and volume pairs, flat
     * @param level water level in m
     * @param target target level in m
     * @param inflow inflow in m^3/s
     * @return the time, and 1 when an event exists, else 0
     */
    public static float[] curveTankEventTimeLin(float[] curve, float level, float target, float inflow) {
        return narrow(curveTankEventTimeLinImpl(true, wide(curve), level, target, inflow));
    }

    private static double eventStepImpl(boolean f32, double dt, double event, boolean hasEvent) {
        try (Call c = new Call("event_step", f32)) {
            c.real(dt);
            c.real(event);
            c.int32(hasEvent ? 1 : 0);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Shortened step.
     *
     * @param dt step in s
     * @param event time to the event in s
     * @param hasEvent true when the event exists
     * @return the step
     */
    public static double eventStep(double dt, double event, boolean hasEvent) {
        return eventStepImpl(false, dt, event, hasEvent);
    }

    /**
     * Shortened step. Single precision form.
     *
     * @param dt step in s
     * @param event time to the event in s
     * @param hasEvent true when the event exists
     * @return the step
     */
    public static float eventStep(float dt, float event, boolean hasEvent) {
        return (float) eventStepImpl(true, dt, event, hasEvent);
    }

    private static double nodeMixImpl(boolean f32, double[] flows, double[] concs) {
        if (flows.length != concs.length) { throw new IllegalArgumentException("arrays differ in length"); }
        try (Call c = new Call("node_mix", f32)) {
            c.in(flows).in(concs).size(flows.length);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Water quality: flow-weighted concentration at a node.
     *
     * @param flows flows
     * @param concs concentrations, as many as flows
     * @return the concentration
     */
    public static double nodeMix(double[] flows, double[] concs) {
        return nodeMixImpl(false, flows, concs);
    }

    /**
     * Water quality: flow-weighted concentration at a node. Single precision form.
     *
     * @param flows flows
     * @param concs concentrations, as many as flows
     * @return the concentration
     */
    public static float nodeMix(float[] flows, float[] concs) {
        return (float) nodeMixImpl(true, wide(flows), wide(concs));
    }

    private static double tankFifoOutflowImpl(boolean f32, double[] volumes, double[] concs, double outVolume) {
        if (volumes.length != concs.length) { throw new IllegalArgumentException("arrays differ in length"); }
        try (Call c = new Call("tank_fifo_outflow", f32)) {
            c.in(volumes).in(concs).size(volumes.length);
            c.real(outVolume);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Water quality: FIFO tank outflow concentration.
     *
     * @param volumes layer volumes
     * @param concs layer concentrations, as many as volumes
     * @param outVolume outflow volume
     * @return the concentration
     */
    public static double tankFifoOutflow(double[] volumes, double[] concs, double outVolume) {
        return tankFifoOutflowImpl(false, volumes, concs, outVolume);
    }

    /**
     * Water quality: FIFO tank outflow concentration. Single precision form.
     *
     * @param volumes layer volumes
     * @param concs layer concentrations, as many as volumes
     * @param outVolume outflow volume
     * @return the concentration
     */
    public static float tankFifoOutflow(float[] volumes, float[] concs, float outVolume) {
        return (float) tankFifoOutflowImpl(true, wide(volumes), wide(concs), outVolume);
    }

    private static double tankLifoOutflowImpl(boolean f32, double[] volumes, double[] concs, double outVolume) {
        if (volumes.length != concs.length) { throw new IllegalArgumentException("arrays differ in length"); }
        try (Call c = new Call("tank_lifo_outflow", f32)) {
            c.in(volumes).in(concs).size(volumes.length);
            c.real(outVolume);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Water quality: LIFO tank outflow concentration.
     *
     * @param volumes layer volumes
     * @param concs layer concentrations, as many as volumes
     * @param outVolume outflow volume
     * @return the concentration
     */
    public static double tankLifoOutflow(double[] volumes, double[] concs, double outVolume) {
        return tankLifoOutflowImpl(false, volumes, concs, outVolume);
    }

    /**
     * Water quality: LIFO tank outflow concentration. Single precision form.
     *
     * @param volumes layer volumes
     * @param concs layer concentrations, as many as volumes
     * @param outVolume outflow volume
     * @return the concentration
     */
    public static float tankLifoOutflow(float[] volumes, float[] concs, float outVolume) {
        return (float) tankLifoOutflowImpl(true, wide(volumes), wide(concs), outVolume);
    }

    private static long workLenImpl(boolean f32, long junctions, long pipes) {
        try (Call c = new Call("work_len", f32)) {
            c.size(junctions);
            c.size(pipes);
            MemorySegment o = c.outSizes(1);
            c.run();
            return o.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Core solve scratch length.
     *
     * @param junctions junction count
     * @param pipes pipe count
     * @return the length
     */
    public static long workLen(long junctions, long pipes) {
        return workLenImpl(false, junctions, pipes);
    }

    /**
     * Core solve scratch length. Single precision form.
     *
     * @param junctions junction count
     * @param pipes pipe count
     * @return the length
     */
    public static long workLenF32(long junctions, long pipes) {
        return workLenImpl(true, junctions, pipes);
    }

    private static double flowUnitFactorImpl(boolean f32, int units) {
        try (Call c = new Call("flow_unit_factor", f32)) {
            c.int32(units);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Flow unit factor in m^3/s per file unit; codes 0 through 9.
     *
     * @param units flow unit code
     * @return the factor
     */
    public static double flowUnitFactor(int units) {
        return flowUnitFactorImpl(false, units);
    }

    /**
     * Flow unit factor in m^3/s per file unit; codes 0 through 9. Single precision form.
     *
     * @param units flow unit code
     * @return the factor
     */
    public static float flowUnitFactorF32(int units) {
        return (float) flowUnitFactorImpl(true, units);
    }

    private static double inpLengthFactorImpl(boolean f32, int units) {
        try (Call c = new Call("inp_length_factor", f32)) {
            c.int32(units);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Length factor in m per file length unit; flow unit codes 0 through 9.
     *
     * @param units flow unit code
     * @return the factor
     */
    public static double inpLengthFactor(int units) {
        return inpLengthFactorImpl(false, units);
    }

    /**
     * Length factor in m per file length unit; flow unit codes 0 through 9. Single precision form.
     *
     * @param units flow unit code
     * @return the factor
     */
    public static float inpLengthFactorF32(int units) {
        return (float) inpLengthFactorImpl(true, units);
    }

    private static double inpDiameterFactorImpl(boolean f32, int units) {
        try (Call c = new Call("inp_diameter_factor", f32)) {
            c.int32(units);
            MemorySegment o = c.out(1);
            c.run();
            return c.get(o, 0);
        }
    }

    /**
     * Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9.
     *
     * @param units flow unit code
     * @return the factor
     */
    public static double inpDiameterFactor(int units) {
        return inpDiameterFactorImpl(false, units);
    }

    /**
     * Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9. Single precision form.
     *
     * @param units flow unit code
     * @return the factor
     */
    public static float inpDiameterFactorF32(int units) {
        return (float) inpDiameterFactorImpl(true, units);
    }

    private static InpCounts inpCountsImpl(boolean f32, String text) {
        try (Call c = new Call("inp_counts", f32)) {
            c.text(text);
            MemorySegment o = c.outSizes(4);
            c.run();
            return new InpCounts(o.getAtIndex(ValueLayout.JAVA_LONG, 0), o.getAtIndex(ValueLayout.JAVA_LONG, 1),
                    o.getAtIndex(ValueLayout.JAVA_LONG, 2), o.getAtIndex(ValueLayout.JAVA_LONG, 3));
        }
    }

    /**
     * Counts the sections of an input text.
     *
     * @param text the input text
     * @return the counts
     */
    public static InpCounts inpCounts(String text) {
        return inpCountsImpl(false, text);
    }

    /**
     * Counts the sections of an input text with the single precision library function.
     *
     * @param text the input text
     * @return the counts
     */
    public static InpCounts inpCountsF32(String text) {
        return inpCountsImpl(true, text);
    }

    private static InpTimes inpTimesImpl(boolean f32, String text) {
        try (Call c = new Call("inp_times_read", f32)) {
            c.text(text);
            MemorySegment o = c.out(3);
            c.run();
            double[] v = c.read(o, 3);
            return new InpTimes(v[0], v[1], v[2]);
        }
    }

    /**
     * Reads the TIMES section in seconds.
     *
     * @param text the input text
     * @return the times
     */
    public static InpTimes inpTimesRead(String text) {
        return inpTimesImpl(false, text);
    }

    /**
     * Reads the TIMES section in seconds with the single precision library function.
     *
     * @param text the input text
     * @return the times
     */
    public static InpTimes inpTimesReadF32(String text) {
        return inpTimesImpl(true, text);
    }

    private static double[] inpListImpl(boolean f32, String base, int width, String text, String id, int capacity) {
        if (capacity < 0) {
            throw new IllegalArgumentException("capacity must not be negative");
        }
        try (Call c = new Call(base, f32)) {
            c.text(text).text(id);
            MemorySegment o = c.out(capacity * width);
            c.size(capacity);
            MemorySegment count = c.outSizes(1);
            c.run();
            int n = (int) Math.min(count.get(ValueLayout.JAVA_LONG, 0), capacity);
            return c.read(o, n * width);
        }
    }

    /**
     * Reads the multipliers of a pattern.
     *
     * @param text the input text
     * @param id the pattern id
     * @param capacity the most values to read
     * @return the multipliers
     */
    public static double[] inpPatternRead(String text, String id, int capacity) {
        return inpListImpl(false, "inp_pattern_read", 1, text, id, capacity);
    }

    /**
     * Reads the multipliers of a pattern with the single precision library function.
     *
     * @param text the input text
     * @param id the pattern id
     * @param capacity the most values to read
     * @return the multipliers
     */
    public static float[] inpPatternReadF32(String text, String id, int capacity) {
        return narrow(inpListImpl(true, "inp_pattern_read", 1, text, id, capacity));
    }

    /**
     * Reads the points of a curve.
     *
     * @param text the input text
     * @param id the curve id
     * @param capacity the most points to read
     * @return the points as a flat array of x and y pairs
     */
    public static double[] inpCurveRead(String text, String id, int capacity) {
        return inpListImpl(false, "inp_curve_read", 2, text, id, capacity);
    }

    /**
     * Reads the points of a curve with the single precision library function.
     *
     * @param text the input text
     * @param id the curve id
     * @param capacity the most points to read
     * @return the points as a flat array of x and y pairs
     */
    public static float[] inpCurveReadF32(String text, String id, int capacity) {
        return narrow(inpListImpl(true, "inp_curve_read", 2, text, id, capacity));
    }

    /**
     * A pump of the PUMPS section. Text fields are copies; the power is meaningful when hasPower is true.
     *
     * @param id pump id
     * @param node1 first node id
     * @param node2 second node id
     * @param curve curve id, empty when none
     * @param hasPower true when the pump has a power value
     * @param power power value of the file
     * @param speed speed ratio
     */
    public record InpPump(String id, String node1, String node2, String curve, boolean hasPower, double power,
            double speed) {
    }

    /**
     * A valve of the VALVES section.
     *
     * @param id valve id
     * @param node1 first node id
     * @param node2 second node id
     * @param diameter diameter in file units
     * @param kind kind code: 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV
     * @param setting setting of the file
     * @param minorLoss minor loss coefficient
     */
    public record InpValve(String id, String node1, String node2, double diameter, int kind, double setting,
            double minorLoss) {
    }

    @SuppressWarnings("restricted") // The text points into the input that the call still owns.
    private static String textAt(MemorySegment record, long offset) {
        long length = record.get(ValueLayout.JAVA_LONG, offset + 8);
        if (length == 0) {
            return "";
        }
        MemorySegment data = record.get(ValueLayout.ADDRESS, offset).reinterpret(length);
        return new String(data.toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
    }

    private static Optional<InpPump> inpPumpImpl(boolean f32, String text, long index) {
        try (Call c = new Call("inp_pump_read", f32)) {
            c.text(text).size(index);
            MemorySegment o = c.arena().allocate(f32 ? 88 : 96, 8);
            c.pointer(o);
            c.run();
            if (o.get(ValueLayout.JAVA_INT, 0) == 0) {
                return Optional.empty();
            }
            boolean has = o.get(ValueLayout.JAVA_INT, 72) != 0;
            double power = f32 ? o.get(ValueLayout.JAVA_FLOAT, 76) : o.get(ValueLayout.JAVA_DOUBLE, 80);
            double speed = f32 ? o.get(ValueLayout.JAVA_FLOAT, 80) : o.get(ValueLayout.JAVA_DOUBLE, 88);
            return Optional.of(new InpPump(textAt(o, 8), textAt(o, 24), textAt(o, 40), textAt(o, 56), has, power,
                    speed));
        }
    }

    /**
     * Reads pump {@code index} of the PUMPS section.
     *
     * @param text the input text
     * @param index the pump index, from 0
     * @return the pump, or empty when the section has no such pump
     */
    public static Optional<InpPump> inpPumpRead(String text, long index) {
        return inpPumpImpl(false, text, index);
    }

    /**
     * Reads pump {@code index} of the PUMPS section with the single precision library function.
     *
     * @param text the input text
     * @param index the pump index, from 0
     * @return the pump, or empty when the section has no such pump
     */
    public static Optional<InpPump> inpPumpReadF32(String text, long index) {
        return inpPumpImpl(true, text, index);
    }

    private static Optional<InpValve> inpValveImpl(boolean f32, String text, long index) {
        try (Call c = new Call("inp_valve_read", f32)) {
            c.text(text).size(index);
            MemorySegment o = c.arena().allocate(f32 ? 72 : 88, 8);
            c.pointer(o);
            c.run();
            if (o.get(ValueLayout.JAVA_INT, 0) == 0) {
                return Optional.empty();
            }
            double diameter = f32 ? o.get(ValueLayout.JAVA_FLOAT, 56) : o.get(ValueLayout.JAVA_DOUBLE, 56);
            int kind = o.get(ValueLayout.JAVA_INT, f32 ? 60 : 64);
            double setting = f32 ? o.get(ValueLayout.JAVA_FLOAT, 64) : o.get(ValueLayout.JAVA_DOUBLE, 72);
            double minor = f32 ? o.get(ValueLayout.JAVA_FLOAT, 68) : o.get(ValueLayout.JAVA_DOUBLE, 80);
            return Optional.of(new InpValve(textAt(o, 8), textAt(o, 24), textAt(o, 40), diameter, kind, setting,
                    minor));
        }
    }

    /**
     * Reads valve {@code index} of the VALVES section.
     *
     * @param text the input text
     * @param index the valve index, from 0
     * @return the valve, or empty when the section has no such valve
     */
    public static Optional<InpValve> inpValveRead(String text, long index) {
        return inpValveImpl(false, text, index);
    }

    /**
     * Reads valve {@code index} of the VALVES section with the single precision library function.
     *
     * @param text the input text
     * @param index the valve index, from 0
     * @return the valve, or empty when the section has no such valve
     */
    public static Optional<InpValve> inpValveReadF32(String text, long index) {
        return inpValveImpl(true, text, index);
    }

    /** Which controls function to call. */
    private enum Controls { TIME, PRESSURE, RULES }

    private static boolean controlsImpl(boolean f32, Controls kind, double[][] model, double[] heads,
            double previous, boolean hasPrevious, double time, double[] links, double[] next) {
        if (links.length % 2 != 0) {
            throw new IllegalArgumentException("links must hold open and setting pairs");
        }
        String base = switch (kind) {
            case TIME -> "controls_apply_time";
            case PRESSURE -> "controls_apply_pressure";
            case RULES -> "controls_apply_rules";
        };
        try (Call c = new Call(base, f32)) {
            long total = links.length;
            for (double[] part : model) {
                c.in(part).size(part.length);
                total += part.length;
            }
            if (kind != Controls.TIME) {
                c.in(heads).size(heads.length);
                total += heads.length;
            }
            if (kind == Controls.TIME) {
                c.real(previous).int32(hasPrevious ? 1 : 0).real(time);
            } else if (kind == Controls.RULES) {
                c.real(time);
            }
            MemorySegment l = c.copy(links);
            c.pointer(l);
            MemorySegment n = null;
            if (kind == Controls.RULES) {
                n = c.copy(next);
                c.pointer(n);
            }
            c.size(links.length / 2);
            long bytes = 1024 + 128 * (total + 1);
            MemoryLayout slice = MemoryLayout.structLayout(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG);
            MemorySegment scratch = c.arena().allocate(slice);
            scratch.set(ValueLayout.ADDRESS, 0, c.arena().allocate(bytes, 8));
            scratch.set(ValueLayout.JAVA_LONG, 8, bytes);
            c.struct(slice, scratch);
            MemorySegment changed = c.outSizes(1);
            c.run();
            double[] result = c.read(kind == Controls.RULES ? n : l, links.length);
            double[] target = kind == Controls.RULES ? next : links;
            System.arraycopy(result, 0, target, 0, links.length);
            return changed.get(ValueLayout.JAVA_LONG, 0) != 0;
        }
    }

    private static double[] widen(float[] data) {
        double[] out = new double[data.length];
        for (int i = 0; i < data.length; i++) {
            out[i] = data[i];
        }
        return out;
    }

    private static void narrowInto(double[] from, float[] to) {
        for (int i = 0; i < to.length; i++) {
            to[i] = (float) from[i];
        }
    }

    private static double[][] widen(float[] a, float[] b, float[] c, float[] d) {
        return new double[][] {widen(a), widen(b), widen(c), widen(d)};
    }

    /**
     * Applies the simple controls and the rules at a time. {@code links} holds an open flag and a setting for
     * each link and changes only when the call succeeds.
     *
     * @param elevations junction elevations
     * @param fixed fixed heads
     * @param simple simple controls, flat
     * @param rules rules, flat
     * @param previous the previous time, used when {@code hasPrevious} is true
     * @param hasPrevious true when {@code previous} is given
     * @param time the time in s
     * @param links the open and setting pairs, changed in place
     * @return true when a link changed
     */
    public static boolean controlsApplyTime(double[] elevations, double[] fixed, double[] simple, double[] rules,
            double previous, boolean hasPrevious, double time, double[] links) {
        return controlsImpl(false, Controls.TIME, new double[][] {elevations, fixed, simple, rules}, null,
                previous, hasPrevious, time, links, null);
    }

    /**
     * Single precision form of {@link #controlsApplyTime(double[], double[], double[], double[], double,
     * boolean, double, double[])}.
     *
     * @param elevations junction elevations
     * @param fixed fixed heads
     * @param simple simple controls, flat
     * @param rules rules, flat
     * @param previous the previous time, used when {@code hasPrevious} is true
     * @param hasPrevious true when {@code previous} is given
     * @param time the time in s
     * @param links the open and setting pairs, changed in place
     * @return true when a link changed
     */
    public static boolean controlsApplyTime(float[] elevations, float[] fixed, float[] simple, float[] rules,
            float previous, boolean hasPrevious, float time, float[] links) {
        double[] wide = widen(links);
        boolean changed = controlsImpl(true, Controls.TIME, widen(elevations, fixed, simple, rules), null, previous,
                hasPrevious, time, wide, null);
        narrowInto(wide, links);
        return changed;
    }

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
    public static boolean controlsApplyPressure(double[] elevations, double[] fixed, double[] simple,
            double[] rules, double[] heads, double[] links) {
        return controlsImpl(false, Controls.PRESSURE, new double[][] {elevations, fixed, simple, rules}, heads, 0,
                false, 0, links, null);
    }

    /**
     * Single precision form of {@link #controlsApplyPressure(double[], double[], double[], double[], double[],
     * double[])}.
     *
     * @param elevations junction elevations
     * @param fixed fixed heads
     * @param simple simple controls, flat
     * @param rules rules, flat
     * @param heads junction heads
     * @param links the open and setting pairs, changed in place
     * @return true when a link changed
     */
    public static boolean controlsApplyPressure(float[] elevations, float[] fixed, float[] simple, float[] rules,
            float[] heads, float[] links) {
        double[] wide = widen(links);
        boolean changed = controlsImpl(true, Controls.PRESSURE, widen(elevations, fixed, simple, rules),
                widen(heads), 0, false, 0, wide, null);
        narrowInto(wide, links);
        return changed;
    }

    /**
     * Applies the rules to the heads and the time. {@code links} is read; {@code next} gets the new pairs.
     *
     * @param elevations junction elevations
     * @param fixed fixed heads
     * @param simple simple controls, flat
     * @param rules rules, flat
     * @param heads junction heads
     * @param time the time in s
     * @param links the present open and setting pairs
     * @param next receives the new open and setting pairs; same length as {@code links}
     * @return true when a link changed
     */
    public static boolean controlsApplyRules(double[] elevations, double[] fixed, double[] simple, double[] rules,
            double[] heads, double time, double[] links, double[] next) {
        if (next.length != links.length) {
            throw new IllegalArgumentException("next and links must have the same length");
        }
        return controlsImpl(false, Controls.RULES, new double[][] {elevations, fixed, simple, rules}, heads, 0,
                false, time, links, next);
    }

    /**
     * Single precision form of {@link #controlsApplyRules(double[], double[], double[], double[], double[],
     * double, double[], double[])}.
     *
     * @param elevations junction elevations
     * @param fixed fixed heads
     * @param simple simple controls, flat
     * @param rules rules, flat
     * @param heads junction heads
     * @param time the time in s
     * @param links the present open and setting pairs
     * @param next receives the new open and setting pairs; same length as {@code links}
     * @return true when a link changed
     */
    public static boolean controlsApplyRules(float[] elevations, float[] fixed, float[] simple, float[] rules,
            float[] heads, float time, float[] links, float[] next) {
        if (next.length != links.length) {
            throw new IllegalArgumentException("next and links must have the same length");
        }
        double[] wide = widen(next);
        boolean changed = controlsImpl(true, Controls.RULES, widen(elevations, fixed, simple, rules), widen(heads),
                0, false, time, widen(links), wide);
        narrowInto(wide, next);
        return changed;
    }

    private static double[] pipeLossImpl(boolean f32, Law law, Pipe pipe, double q) {
        try (Call c = new Call("pipe_loss", f32)) {
            MemorySegment l;
            MemorySegment p;
            MemoryLayout lawLayout;
            if (f32) {
                lawLayout = MemoryLayout.structLayout(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT);
                l = c.arena().allocate(lawLayout);
                l.set(ValueLayout.JAVA_INT, 0, law.kind());
                l.set(ValueLayout.JAVA_FLOAT, 4, (float) law.viscosity());
                p = c.arena().allocate(40, 8);
                p.set(ValueLayout.JAVA_FLOAT, 16, (float) pipe.length());
                p.set(ValueLayout.JAVA_FLOAT, 20, (float) pipe.diameter());
                p.set(ValueLayout.JAVA_FLOAT, 24, (float) pipe.roughness());
                p.set(ValueLayout.JAVA_FLOAT, 28, (float) pipe.minorLoss());
                p.set(ValueLayout.JAVA_INT, 32, pipe.open() ? 1 : 0);
            } else {
                lawLayout = MemoryLayout.structLayout(ValueLayout.JAVA_INT, MemoryLayout.paddingLayout(4),
                        ValueLayout.JAVA_DOUBLE);
                l = c.arena().allocate(lawLayout);
                l.set(ValueLayout.JAVA_INT, 0, law.kind());
                l.set(ValueLayout.JAVA_DOUBLE, 8, law.viscosity());
                p = c.arena().allocate(56, 8);
                p.set(ValueLayout.JAVA_DOUBLE, 16, pipe.length());
                p.set(ValueLayout.JAVA_DOUBLE, 24, pipe.diameter());
                p.set(ValueLayout.JAVA_DOUBLE, 32, pipe.roughness());
                p.set(ValueLayout.JAVA_DOUBLE, 40, pipe.minorLoss());
                p.set(ValueLayout.JAVA_INT, 48, pipe.open() ? 1 : 0);
            }
            p.set(ValueLayout.JAVA_LONG, 0, pipe.start());
            p.set(ValueLayout.JAVA_LONG, 8, pipe.end());
            c.struct(lawLayout, l).pointer(p).real(q);
            MemorySegment o = c.out(2);
            c.run();
            return c.read(o, 2);
        }
    }

    /**
     * Pipe loss and derivative.
     *
     * @param law the loss law
     * @param pipe the pipe
     * @param q flow in m^3/s
     * @return loss in m and derivative
     */
    public static double[] pipeLoss(Law law, Pipe pipe, double q) {
        return pipeLossImpl(false, law, pipe, q);
    }

    /**
     * Pipe loss and derivative, single precision form.
     *
     * @param law the loss law
     * @param pipe the pipe
     * @param q flow in m^3/s
     * @return loss in m and derivative
     */
    public static float[] pipeLoss(Law law, Pipe pipe, float q) {
        return narrow(pipeLossImpl(true, law, pipe, q));
    }

    private static PcgResult pcgImpl(boolean f32, long[] rowPtr, long[] col, double[] val, double[] b, double tol,
            long maxIter) {
        int n = b.length;
        if (rowPtr.length != n + 1 || col.length != val.length) {
            throw new IllegalArgumentException("row pointer, column and value lengths do not fit");
        }
        try (Call c = new Call("sparse_pcg_solve", f32)) {
            c.inSizes(rowPtr).size(rowPtr.length).inSizes(col).in(val).size(val.length).in(b).size(n);
            MemorySegment x = c.out(n);
            c.out(4 * n);
            c.size(4L * n).real(tol).size(maxIter);
            MemorySegment count = c.outSizes(1);
            c.run();
            return new PcgResult(c.read(x, n), count.get(ValueLayout.JAVA_LONG, 0));
        }
    }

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
    public static PcgResult sparsePcgSolve(long[] rowPtr, long[] col, double[] val, double[] b, double tol,
            long maxIter) {
        return pcgImpl(false, rowPtr, col, val, b, tol, maxIter);
    }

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
    public static PcgResultF32 sparsePcgSolve(long[] rowPtr, long[] col, float[] val, float[] b, float tol,
            long maxIter) {
        PcgResult r = pcgImpl(true, rowPtr, col, wide(val), wide(b), tol, maxIter);
        return new PcgResultF32(narrow(r.x()), r.iterations());
    }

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
    public static Uncertain reynolds(Measured q, Measured diameter, Measured viscosity) {
        return reynoldsPropagate(new double[] {q.value(), diameter.value(), viscosity.value()},
                new double[] {q.stdDev(), diameter.stdDev(), viscosity.stdDev()}, null)[0];
    }

    /**
     * Array form of reynolds with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] reynoldsPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("reynolds", new String[] {"q", "diameter", "viscosity"}, new String[] {"reynolds"}, values, stdDevs, corr);
    }

    /**
     * Measured-input form of darcyFrictionFactor, with independent inputs. The standard deviation of each input is in the
     * unit of that input.
     *
     * @param re measured input, same unit as the plain call
     * @param relRoughness measured input, same unit as the plain call
     * @return the result with its standard deviation, gradient and warnings
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain darcyFrictionFactor(Measured re, Measured relRoughness) {
        return darcyFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()},
                new double[] {re.stdDev(), relRoughness.stdDev()}, null)[0];
    }

    /**
     * Array form of darcyFrictionFactor with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] darcyFrictionFactorPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("darcy_friction_factor", new String[] {"re", "rel_roughness"}, new String[] {"friction_factor"}, values, stdDevs, corr);
    }

    /**
     * Measured-input form of colebrookFrictionFactor, with independent inputs. The standard deviation of each input is in the
     * unit of that input.
     *
     * @param re measured input, same unit as the plain call
     * @param relRoughness measured input, same unit as the plain call
     * @return the result with its standard deviation, gradient and warnings
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] colebrookFrictionFactor(Measured re, Measured relRoughness) {
        return colebrookFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()},
                new double[] {re.stdDev(), relRoughness.stdDev()}, null);
    }

    /**
     * Array form of colebrookFrictionFactor with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] colebrookFrictionFactorPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("colebrook_friction_factor", new String[] {"re", "rel_roughness"}, new String[] {"friction_factor", "derivative"}, values, stdDevs, corr);
    }

    /**
     * Measured-input form of churchillFrictionFactor, with independent inputs. The standard deviation of each input is in the
     * unit of that input.
     *
     * @param re measured input, same unit as the plain call
     * @param relRoughness measured input, same unit as the plain call
     * @return the result with its standard deviation, gradient and warnings
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain churchillFrictionFactor(Measured re, Measured relRoughness) {
        return churchillFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()},
                new double[] {re.stdDev(), relRoughness.stdDev()}, null)[0];
    }

    /**
     * Array form of churchillFrictionFactor with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] churchillFrictionFactorPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("churchill_friction_factor", new String[] {"re", "rel_roughness"}, new String[] {"friction_factor"}, values, stdDevs, corr);
    }

    /**
     * Measured-input form of haalandFrictionFactor, with independent inputs. The standard deviation of each input is in the
     * unit of that input.
     *
     * @param re measured input, same unit as the plain call
     * @param relRoughness measured input, same unit as the plain call
     * @return the result with its standard deviation, gradient and warnings
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain haalandFrictionFactor(Measured re, Measured relRoughness) {
        return haalandFrictionFactorPropagate(new double[] {re.value(), relRoughness.value()},
                new double[] {re.stdDev(), relRoughness.stdDev()}, null)[0];
    }

    /**
     * Array form of haalandFrictionFactor with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] haalandFrictionFactorPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("haaland_friction_factor", new String[] {"re", "rel_roughness"}, new String[] {"friction_factor"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] darcyWeisbachLoss(Measured q, Measured length, Measured diameter, Measured roughness, Measured viscosity) {
        return darcyWeisbachLossPropagate(new double[] {q.value(), length.value(), diameter.value(), roughness.value(), viscosity.value()},
                new double[] {q.stdDev(), length.stdDev(), diameter.stdDev(), roughness.stdDev(), viscosity.stdDev()}, null);
    }

    /**
     * Array form of darcyWeisbachLoss with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] darcyWeisbachLossPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("darcy_weisbach_loss", new String[] {"q", "length", "diameter", "roughness", "viscosity"}, new String[] {"loss", "derivative"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] emitterFlow(Measured coefficient, Measured exponent, Measured pressure) {
        return emitterFlowPropagate(new double[] {coefficient.value(), exponent.value(), pressure.value()},
                new double[] {coefficient.stdDev(), exponent.stdDev(), pressure.stdDev()}, null);
    }

    /**
     * Array form of emitterFlow with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] emitterFlowPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("emitter_flow", new String[] {"coefficient", "exponent", "pressure"}, new String[] {"flow", "derivative"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] pressureDemand(Measured required, Measured pMin, Measured pRequired, Measured pressure, Measured exponent) {
        return pressureDemandPropagate(new double[] {required.value(), pMin.value(), pRequired.value(), pressure.value(), exponent.value()},
                new double[] {required.stdDev(), pMin.stdDev(), pRequired.stdDev(), pressure.stdDev(), exponent.stdDev()}, null);
    }

    /**
     * Array form of pressureDemand with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] pressureDemandPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("pressure_demand", new String[] {"required", "p_min", "p_required", "pressure", "exponent"}, new String[] {"demand", "derivative"}, values, stdDevs, corr);
    }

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
    public static Uncertain hazenWilliamsResistance(Measured length, Measured diameter, Measured c) {
        return hazenWilliamsResistancePropagate(new double[] {length.value(), diameter.value(), c.value()},
                new double[] {length.stdDev(), diameter.stdDev(), c.stdDev()}, null)[0];
    }

    /**
     * Array form of hazenWilliamsResistance with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] hazenWilliamsResistancePropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("hazen_williams_resistance", new String[] {"length", "diameter", "c"}, new String[] {"resistance"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] hazenWilliamsLoss(Measured q, Measured length, Measured diameter, Measured c) {
        return hazenWilliamsLossPropagate(new double[] {q.value(), length.value(), diameter.value(), c.value()},
                new double[] {q.stdDev(), length.stdDev(), diameter.stdDev(), c.stdDev()}, null);
    }

    /**
     * Array form of hazenWilliamsLoss with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] hazenWilliamsLossPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("hazen_williams_loss", new String[] {"q", "length", "diameter", "c"}, new String[] {"loss", "derivative"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] manningLoss(Measured q, Measured length, Measured diameter, Measured n) {
        return manningLossPropagate(new double[] {q.value(), length.value(), diameter.value(), n.value()},
                new double[] {q.stdDev(), length.stdDev(), diameter.stdDev(), n.stdDev()}, null);
    }

    /**
     * Array form of manningLoss with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] manningLossPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("manning_loss", new String[] {"q", "length", "diameter", "n"}, new String[] {"loss", "derivative"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] minorLoss(Measured q, Measured diameter, Measured k) {
        return minorLossPropagate(new double[] {q.value(), diameter.value(), k.value()},
                new double[] {q.stdDev(), diameter.stdDev(), k.stdDev()}, null);
    }

    /**
     * Array form of minorLoss with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] minorLossPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("minor_loss", new String[] {"q", "diameter", "k"}, new String[] {"loss", "derivative"}, values, stdDevs, corr);
    }

    /**
     * Measured-input form of pumpCurveOnePoint, with independent inputs. The standard deviation of each input is in the
     * unit of that input.
     *
     * @param flow measured input, same unit as the plain call
     * @param head measured input, same unit as the plain call
     * @return the result with its standard deviation, gradient and warnings
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] pumpCurveOnePoint(Measured flow, Measured head) {
        return pumpCurveOnePointPropagate(new double[] {flow.value(), head.value()},
                new double[] {flow.stdDev(), head.stdDev()}, null);
    }

    /**
     * Array form of pumpCurveOnePoint with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] pumpCurveOnePointPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("pump_curve_one_point", new String[] {"flow", "head"}, new String[] {"h0", "r", "c"}, values, stdDevs, corr);
    }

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
    public static Uncertain bulkDecay(Measured c0, Measured k, Measured time) {
        return bulkDecayPropagate(new double[] {c0.value(), k.value(), time.value()},
                new double[] {c0.stdDev(), k.stdDev(), time.stdDev()}, null)[0];
    }

    /**
     * Array form of bulkDecay with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] bulkDecayPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("bulk_decay", new String[] {"c0", "k", "time"}, new String[] {"concentration"}, values, stdDevs, corr);
    }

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
    public static Uncertain wallRateFirstOrder(Measured kw, Measured kf, Measured radius) {
        return wallRateFirstOrderPropagate(new double[] {kw.value(), kf.value(), radius.value()},
                new double[] {kw.stdDev(), kf.stdDev(), radius.stdDev()}, null)[0];
    }

    /**
     * Array form of wallRateFirstOrder with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] wallRateFirstOrderPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("wall_rate_first_order", new String[] {"kw", "kf", "radius"}, new String[] {"rate"}, values, stdDevs, corr);
    }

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
    public static Uncertain pipeTravelTime(Measured length, Measured diameter, Measured flow) {
        return pipeTravelTimePropagate(new double[] {length.value(), diameter.value(), flow.value()},
                new double[] {length.stdDev(), diameter.stdDev(), flow.stdDev()}, null)[0];
    }

    /**
     * Array form of pipeTravelTime with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] pipeTravelTimePropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("pipe_travel_time", new String[] {"length", "diameter", "flow"}, new String[] {"travel_time"}, values, stdDevs, corr);
    }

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
    public static Uncertain pipeStepOutletLag(Measured cOld, Measured cNew, Measured k, Measured travelTime, Measured time) {
        return pipeStepOutletLagPropagate(new double[] {cOld.value(), cNew.value(), k.value(), travelTime.value(), time.value()},
                new double[] {cOld.stdDev(), cNew.stdDev(), k.stdDev(), travelTime.stdDev(), time.stdDev()}, null)[0];
    }

    /**
     * Array form of pipeStepOutletLag with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] pipeStepOutletLagPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("pipe_step_outlet_lag", new String[] {"c_old", "c_new", "k", "travel_time", "time"}, new String[] {"concentration"}, values, stdDevs, corr);
    }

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
    public static Uncertain tankCmixStep(Measured volume, Measured conc, Measured cIn, Measured inflow, Measured outflow, Measured dt) {
        return tankCmixStepPropagate(new double[] {volume.value(), conc.value(), cIn.value(), inflow.value(), outflow.value(), dt.value()},
                new double[] {volume.stdDev(), conc.stdDev(), cIn.stdDev(), inflow.stdDev(), outflow.stdDev(), dt.stdDev()}, null)[0];
    }

    /**
     * Array form of tankCmixStep with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] tankCmixStepPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("tank_cmix_step", new String[] {"volume", "conc", "c_in", "inflow", "outflow", "dt"}, new String[] {"concentration"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] hazenWilliamsLossRhw(Measured q, Measured length, Measured diameter, Measured c) {
        return hazenWilliamsLossRhwPropagate(new double[] {q.value(), length.value(), diameter.value(), c.value()},
                new double[] {q.stdDev(), length.stdDev(), diameter.stdDev(), c.stdDev()}, null);
    }

    /**
     * Array form of hazenWilliamsLossRhw with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] hazenWilliamsLossRhwPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("hazen_williams_loss_rhw", new String[] {"q", "length", "diameter", "c"}, new String[] {"loss", "derivative"}, values, stdDevs, corr);
    }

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
    public static Uncertain[] darcyWeisbachLossCw(Measured q, Measured length, Measured diameter, Measured roughness, Measured viscosity) {
        return darcyWeisbachLossCwPropagate(new double[] {q.value(), length.value(), diameter.value(), roughness.value(), viscosity.value()},
                new double[] {q.stdDev(), length.stdDev(), diameter.stdDev(), roughness.stdDev(), viscosity.stdDev()}, null);
    }

    /**
     * Array form of darcyWeisbachLossCw with uncertainty. The inputs are in the plain-call order.
     *
     * @param values nominal values
     * @param stdDevs standard deviations, one for each value, each in the unit of its input
     * @param corr correlation matrix (row by row), or null for independent inputs
     * @return one result for each output
     * @throws FluidNetworkException when the library reports an error
     */
    public static Uncertain[] darcyWeisbachLossCwPropagate(double[] values, double[] stdDevs, double[][] corr) {
        return Propagate.run("darcy_weisbach_loss_cw", new String[] {"q", "length", "diameter", "roughness", "viscosity"}, new String[] {"loss", "derivative"}, values, stdDevs, corr);
    }
}
