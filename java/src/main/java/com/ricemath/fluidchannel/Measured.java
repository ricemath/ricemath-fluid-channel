package com.ricemath.fluidchannel;

/**
 * A measured number: a value and its standard deviation.
 *
 * @param value the value, finite
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation and the value. */
    public Measured {
        if (!Double.isFinite(value)) {
            throw new FluidChannelException(ErrorKind.INVALID_INPUT, "value", "must be finite", 0, null, null,
                    null, null, value);
        }
        if (!Double.isFinite(stdDev) || stdDev < 0.0) {
            throw new FluidChannelException(ErrorKind.INVALID_INPUT, "std_dev", "must be finite and not negative",
                    1, null, null, null, null, stdDev);
        }
    }

    /**
     * Makes an exact number: the standard deviation is zero.
     *
     * @param x the value
     * @return the number
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
