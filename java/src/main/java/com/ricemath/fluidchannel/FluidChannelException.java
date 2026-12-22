package com.ricemath.fluidchannel;

/** The error of a failed call, with the fields of the error detail of the C library. */
public final class FluidChannelException extends RuntimeException {
    /** The serial version. */
    private static final long serialVersionUID = 1L;

    /** The kind of the error. */
    private final ErrorKind kind;
    /** The field of the error. */
    private final String field;
    /** The reason of the error. */
    private final String reason;
    /** The position of the error. */
    private final int position;
    /** The expected of the error. */
    private final Long expected;
    /** The found of the error. */
    private final Long found;
    /** The index of the error. */
    private final Long index;
    /** The expectedValue of the error. */
    private final Double expectedValue;
    /** The foundValue of the error. */
    private final Double foundValue;

    FluidChannelException(ErrorKind kind, String field, String reason, int position, Long expected,
            Long found, Long index, Double expectedValue, Double foundValue) {
        super(kind.name().toLowerCase(java.util.Locale.ROOT)
                + (field.isEmpty() ? "" : ": " + field) + (reason.isEmpty() ? "" : " " + reason));
        this.kind = kind;
        this.field = field;
        this.reason = reason;
        this.position = position;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /**
     * Creates an error that has a kind and a message only.
     *
     * @param kind the kind
     * @param message the cause
     * @return the error
     */
    static FluidChannelException of(ErrorKind kind, String message) {
        return new FluidChannelException(kind, "", message, -1, null, null, null, null, null);
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the name of the input that failed.
     *
     * @return the name, or an empty text when no input applies
     */
    public String field() {
        return field;
    }

    /**
     * Returns the cause of the error as text.
     *
     * @return the cause, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the position of the argument that failed.
     *
     * @return the position (the first is 0), or -1 when none applies
     */
    public int position() {
        return position;
    }

    /**
     * Returns the expected count of the detail.
     *
     * @return the number, or null when it is not set
     */
    public Long expected() {
        return expected;
    }

    /**
     * Returns the found count of the detail.
     *
     * @return the number, or null when it is not set
     */
    public Long found() {
        return found;
    }

    /**
     * Returns the index of the detail.
     *
     * @return the index, or null when it is not set
     */
    public Long index() {
        return index;
    }

    /**
     * Returns the expected value of the detail.
     *
     * @return the value, or null when it is not set
     */
    public Double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the found value of the detail.
     *
     * @return the value, or null when it is not set
     */
    public Double foundValue() {
        return foundValue;
    }
}
