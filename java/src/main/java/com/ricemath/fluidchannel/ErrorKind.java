package com.ricemath.fluidchannel;

/** The kind of a failed call. */
public enum ErrorKind {
    /** An input is not finite or is not allowed. */
    INVALID_INPUT,
    /** A size or depth is outside the range of the method. */
    OUT_OF_RANGE,
    /** There is no finite result. */
    NO_VALUE,
    /** A solver does not converge. */
    NO_CONVERGENCE,
    /** The library receives a null pointer. */
    NULL_POINTER,
    /** The library stops unexpectedly. */
    PANIC,
    /** The library reports a kind that this binding does not know. */
    UNKNOWN_ERROR,
    /** The binding cannot load the C library. */
    LIBRARY_NOT_FOUND,
    /** An output of an uncertainty result is not available. */
    UNAVAILABLE_OUTPUT;

    /**
     * Maps the kind number of the C library to a kind.
     *
     * @param number the kind number, 1 to 7
     * @return the kind
     */
    static ErrorKind ofNumber(int number) {
        return number >= 1 && number <= 6 ? values()[number - 1] : UNKNOWN_ERROR;
    }
}
