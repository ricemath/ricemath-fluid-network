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
    UNKNOWN_ERROR;

    /**
     * Maps the low byte of a native status code to a kind.
     *
     * @param code the native status code
     * @return the kind
     */
    static ErrorKind fromCode(int code) {
        int kind = code & 0xff;
        ErrorKind[] all = values();
        if (kind >= 1 && kind <= all.length) {
            return all[kind - 1];
        }
        return UNKNOWN_ERROR;
    }
}
