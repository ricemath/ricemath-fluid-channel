package com.ricemath.fluidchannel;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * The shape of a channel cross section. Use a factory method to make one.
 *
 * @param width width of a rectangle
 * @param bottomWidth bottom width of a trapezoid
 * @param sideSlope horizontal distance per vertical distance of a trapezoid or triangle
 * @param diameter diameter of a circle
 * @param kind the kind of the shape
 */
public record Section(double width, double bottomWidth, double sideSlope, double diameter, Kind kind)
        implements NativeStruct {
    /** The kind of a section. */
    public enum Kind {
        /** A rectangle: reads the width. */
        RECTANGULAR,
        /** A trapezoid: reads the bottom width and the side slope. */
        TRAPEZOIDAL,
        /** A triangle: reads the side slope. */
        TRIANGULAR,
        /** A circle: reads the diameter. */
        CIRCULAR
    }

    /**
     * Makes a rectangle.
     *
     * @param width the width
     * @return the section
     */
    public static Section rectangle(double width) {
        return new Section(width, 0, 0, 0, Kind.RECTANGULAR);
    }

    /**
     * Makes a trapezoid.
     *
     * @param bottomWidth the bottom width
     * @param sideSlope horizontal distance per vertical distance
     * @return the section
     */
    public static Section trapezoid(double bottomWidth, double sideSlope) {
        return new Section(0, bottomWidth, sideSlope, 0, Kind.TRAPEZOIDAL);
    }

    /**
     * Makes a triangle.
     *
     * @param sideSlope horizontal distance per vertical distance
     * @return the section
     */
    public static Section triangle(double sideSlope) {
        return new Section(0, 0, sideSlope, 0, Kind.TRIANGULAR);
    }

    /**
     * Makes a circle.
     *
     * @param diameter the diameter
     * @return the section
     */
    public static Section circle(double diameter) {
        return new Section(0, 0, 0, diameter, Kind.CIRCULAR);
    }

    @Override
    public long size(boolean f32) {
        return f32 ? 20 : 40;
    }

    @Override
    public void write(MemorySegment s, boolean f32) {
        double[] v = {width, bottomWidth, sideSlope, diameter};
        for (int i = 0; i < 4; i++) {
            if (f32) {
                s.set(ValueLayout.JAVA_FLOAT, 4L * i, (float) v[i]);
            } else {
                s.set(ValueLayout.JAVA_DOUBLE, 8L * i, v[i]);
            }
        }
        s.set(ValueLayout.JAVA_INT, f32 ? 16 : 32, kind.ordinal());
    }
}
