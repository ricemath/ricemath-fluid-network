package com.ricemath.fluidnetwork;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** The error of a library call. It carries the error kind and the fields of the native error detail. */
public final class FluidNetworkException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private static final int HAS_EXPECTED = 1;
    private static final int HAS_FOUND = 2;
    private static final int HAS_INDEX = 4;
    private static final int HAS_EXPECTED_VALUE = 8;
    private static final int HAS_FOUND_VALUE = 16;

    /** The classified native error. */
    private final ErrorKind kind;
    /** One-based argument position, or zero. */
    private final int argument;
    /** Bits that indicate which numeric fields are present. */
    private final int set;
    /** Expected count when present. */
    private final long expected;
    /** Observed count when present. */
    private final long found;
    /** Faulty item index when present. */
    private final long index;
    /** Expected real value when present. */
    private final double expectedValue;
    /** Observed real value when present. */
    private final double foundValue;
    /** Name of the faulty field. */
    private final String field;
    /** Native reason text. */
    private final String reason;

    FluidNetworkException(ErrorKind kind, int argument, int set, long[] counts, double[] values,
            String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argument = argument;
        this.set = set;
        this.expected = counts[0];
        this.found = counts[1];
        this.index = counts[2];
        this.expectedValue = values[0];
        this.foundValue = values[1];
        this.field = field;
        this.reason = reason;
    }

    /** Makes the error for a standard deviation that is negative, infinite or NaN. */
    static FluidNetworkException invalidStdDev(String input, double found) {
        return new FluidNetworkException(ErrorKind.INVALID_STD_DEV, 0, HAS_FOUND_VALUE, new long[3],
                new double[] {0.0, found}, "std_dev", "std_dev of " + input + " must be finite and not negative");
    }

    /** Makes the error for an output that has no value. */
    static FluidNetworkException unavailable(String output, String reason) {
        return new FluidNetworkException(ErrorKind.UNAVAILABLE_OUTPUT, 0, 0, new long[3], new double[2],
                output, reason);
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the position of the argument that caused the error, counted from 1.
     *
     * @return the position, or 0 when the error names no argument
     */
    public int argumentPosition() {
        return argument;
    }

    /**
     * Returns the expected count, when the library gives one.
     *
     * @return the expected count
     */
    public OptionalLong expected() {
        return (set & HAS_EXPECTED) != 0 ? OptionalLong.of(expected) : OptionalLong.empty();
    }

    /**
     * Returns the count that was found, when the library gives one.
     *
     * @return the found count
     */
    public OptionalLong found() {
        return (set & HAS_FOUND) != 0 ? OptionalLong.of(found) : OptionalLong.empty();
    }

    /**
     * Returns the index of the faulty item, when the library gives one.
     *
     * @return the index
     */
    public OptionalLong index() {
        return (set & HAS_INDEX) != 0 ? OptionalLong.of(index) : OptionalLong.empty();
    }

    /**
     * Returns the expected value, when the library gives one.
     *
     * @return the expected value
     */
    public OptionalDouble expectedValue() {
        return (set & HAS_EXPECTED_VALUE) != 0 ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
    }

    /**
     * Returns the value that was found, when the library gives one.
     *
     * @return the found value
     */
    public OptionalDouble foundValue() {
        return (set & HAS_FOUND_VALUE) != 0 ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
    }

    /**
     * Returns the name of the faulty field.
     *
     * @return the field name, empty when there is none
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason text of the library.
     *
     * @return the reason, empty when there is none
     */
    public String reason() {
        return reason;
    }
}
