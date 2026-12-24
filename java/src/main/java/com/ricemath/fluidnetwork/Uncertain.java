package com.ricemath.fluidnetwork;

import java.util.List;

/**
 * The result of a propagation for one output. An available result has a value, a standard deviation, the
 * gradient (one partial derivative for each input) and the warnings. An unavailable result has NaN in value
 * and standard deviation, and reading them through {@link #value()} or {@link #stdDev()} throws.
 */
public final class Uncertain {
    private final String output;
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final List<Warning> warnings;
    private final String reason;

    private Uncertain(String output, double value, double stdDev, double[] gradient, List<Warning> warnings,
            String reason) {
        this.output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.reason = reason;
    }

    /**
     * Makes an available result.
     *
     * @param output the output name
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the partial derivatives, one for each input
     * @param warnings the warnings
     * @return the result
     */
    public static Uncertain available(String output, double value, double stdDev, double[] gradient,
            List<Warning> warnings) {
        return new Uncertain(output, value, stdDev, gradient.clone(), List.copyOf(warnings), null);
    }

    /**
     * Makes an unavailable result.
     *
     * @param output the output name
     * @param reason why the output has no value
     * @return the result
     */
    public static Uncertain unavailable(String output, String reason) {
        return new Uncertain(output, Double.NaN, Double.NaN, new double[0], List.of(), reason);
    }

    /**
     * Tells whether the output has a value and a standard deviation.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return reason == null;
    }

    /**
     * Returns the name of the output.
     *
     * @return the output name
     */
    public String output() {
        return output;
    }

    /**
     * Returns the value.
     *
     * @return the value
     * @throws FluidNetworkException with kind UNAVAILABLE_OUTPUT when the output is unavailable
     */
    public double value() {
        check();
        return value;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     * @throws FluidNetworkException with kind UNAVAILABLE_OUTPUT when the output is unavailable
     */
    public double stdDev() {
        check();
        return stdDev;
    }

    /**
     * Returns the gradient, one partial derivative for each input.
     *
     * @return a copy of the gradient
     * @throws FluidNetworkException with kind UNAVAILABLE_OUTPUT when the output is unavailable
     */
    public double[] gradient() {
        check();
        return gradient.clone();
    }

    /**
     * Returns the warnings.
     *
     * @return the warnings, empty when there are none
     */
    public List<Warning> warnings() {
        return warnings;
    }

    /**
     * Returns the reason that the output is unavailable.
     *
     * @return the reason, or null when the output is available
     */
    public String reason() {
        return reason;
    }

    private void check() {
        if (reason != null) {
            throw FluidNetworkException.unavailable(output, reason);
        }
    }

    @Override
    public String toString() {
        if (reason != null) {
            return "unavailable: " + output + " (" + reason + ")";
        }
        StringBuilder text = new StringBuilder().append(value).append(" +/- ").append(stdDev);
        for (Warning warning : warnings) {
            text.append(" (warning: ").append(warning).append(')');
        }
        return text.toString();
    }
}
