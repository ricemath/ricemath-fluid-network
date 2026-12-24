package com.ricemath.fluidnetwork;

/**
 * A warning that accompanies an available result.
 *
 * @param kind the warning kind, for example "near_limit"
 * @param input the name of the input (or the seam) that causes the warning
 */
public record Warning(String kind, String input) {
    @Override
    public String toString() {
        return kind + ": " + input;
    }
}
