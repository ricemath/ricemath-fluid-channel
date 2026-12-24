package com.ricemath.fluidchannel;

/**
 * A channel section whose dimensions are measured numbers. A dimension that the kind does not use is ignored.
 *
 * @param width width of a rectangle
 * @param bottomWidth bottom width of a trapezoid
 * @param sideSlope horizontal distance per vertical distance of a trapezoid or triangle
 * @param diameter diameter of a circle
 * @param kind the kind of the shape
 */
public record MeasuredSection(Measured width, Measured bottomWidth, Measured sideSlope, Measured diameter,
        Section.Kind kind) {
    private static final Measured NONE = Measured.exact(0.0);

    /**
     * Makes a rectangle.
     *
     * @param width the width
     * @return the section
     */
    public static MeasuredSection rectangle(Measured width) {
        return new MeasuredSection(width, NONE, NONE, NONE, Section.Kind.RECTANGULAR);
    }

    /**
     * Makes a trapezoid.
     *
     * @param bottomWidth the bottom width
     * @param sideSlope horizontal distance per vertical distance
     * @return the section
     */
    public static MeasuredSection trapezoid(Measured bottomWidth, Measured sideSlope) {
        return new MeasuredSection(NONE, bottomWidth, sideSlope, NONE, Section.Kind.TRAPEZOIDAL);
    }

    /**
     * Makes a triangle.
     *
     * @param sideSlope horizontal distance per vertical distance
     * @return the section
     */
    public static MeasuredSection triangle(Measured sideSlope) {
        return new MeasuredSection(NONE, NONE, sideSlope, NONE, Section.Kind.TRIANGULAR);
    }

    /**
     * Makes a circle.
     *
     * @param diameter the diameter
     * @return the section
     */
    public static MeasuredSection circle(Measured diameter) {
        return new MeasuredSection(NONE, NONE, NONE, diameter, Section.Kind.CIRCULAR);
    }

    /**
     * Returns the plain section made of the values.
     *
     * @return the section
     */
    public Section section() {
        return new Section(width.value(), bottomWidth.value(), sideSlope.value(), diameter.value(), kind);
    }

    /**
     * Returns the standard deviations of the two dimension slots, then the given ones.
     *
     * @param rest the standard deviations of the scalar inputs
     * @return the array for a Propagate method
     */
    public double[] stdDevs(double... rest) {
        double[] slots = switch (kind) {
            case RECTANGULAR -> new double[] {width.stdDev(), 0.0};
            case TRAPEZOIDAL -> new double[] {bottomWidth.stdDev(), sideSlope.stdDev()};
            case TRIANGULAR -> new double[] {sideSlope.stdDev(), 0.0};
            case CIRCULAR -> new double[] {diameter.stdDev(), 0.0};
        };
        double[] all = new double[2 + rest.length];
        all[0] = slots[0];
        all[1] = slots[1];
        System.arraycopy(rest, 0, all, 2, rest.length);
        return all;
    }
}
