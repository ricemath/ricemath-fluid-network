package com.ricemath.fluidnetwork;

/**
 * A measured number: a value and its standard deviation.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws FluidNetworkException with kind INVALID_STD_DEV when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!Double.isFinite(stdDev) || stdDev < 0.0) {
            throw FluidNetworkException.invalidStdDev("value", stdDev);
        }
    }

    /**
     * Makes a number with no uncertainty.
     *
     * @param x the value
     * @return the measured number with standard deviation zero
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
