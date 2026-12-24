package com.ricemath.fluidnetwork;

/** The kind of an error that the library reports. */
public enum ErrorKind {
    /** An input value is outside what the function accepts. */
    INVALID_INPUT,
    /** The system of equations has no unique solution. */
    SINGULAR,
    /** The iteration did not reach the tolerance. */
    NO_CONVERGENCE,
    /** The function has no value for these inputs. */
    NO_VALUE,
    /** The text could not be read. */
    PARSE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The native library stopped on an internal fault. */
    PANIC,
    /** The native library reported a kind that this binding does not know. */
    UNKNOWN_ERROR,
    /** A standard deviation is negative, infinite or NaN. Raised by the binding, never by the C library. */
    INVALID_STD_DEV,
    /** An output has no value; the exception names the output and the reason. Raised by the binding. */
    UNAVAILABLE_OUTPUT;

    /** Number of kinds that the C library can report. */
    private static final int NATIVE_KINDS = 8;

    /**
     * Maps the low byte of a native status code to a kind.
     *
     * @param code the native status code
     * @return the kind
     */
    static ErrorKind fromCode(int code) {
        int kind = code & 0xff;
        ErrorKind[] all = values();
        if (kind >= 1 && kind <= NATIVE_KINDS) {
            return all[kind - 1];
        }
        return UNKNOWN_ERROR;
    }
}
