package com.ricemath.fluidchannel;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * A culvert with a full barrel. Use a factory method to make one.
 *
 * @param diameter diameter of a circular barrel
 * @param span span of a box barrel
 * @param rise rise of a box barrel
 * @param length length of the barrel
 * @param n Manning roughness of the barrel
 * @param entranceLoss entrance loss coefficient
 * @param barrel the kind of the barrel
 */
public record Culvert(double diameter, double span, double rise, double length, double n,
        double entranceLoss, Barrel barrel) implements NativeStruct {
    /** The kind of a barrel. */
    public enum Barrel {
        /** A circular barrel: reads the diameter. */
        CIRCULAR,
        /** A box barrel: reads the span and the rise. */
        BOX
    }

    /**
     * Makes a circular culvert.
     *
     * @param diameter the diameter
     * @param length the length
     * @param n Manning roughness
     * @param entranceLoss entrance loss coefficient
     * @return the culvert
     */
    public static Culvert circular(double diameter, double length, double n, double entranceLoss) {
        return new Culvert(diameter, 0, 0, length, n, entranceLoss, Barrel.CIRCULAR);
    }

    /**
     * Makes a box culvert.
     *
     * @param span the span
     * @param rise the rise
     * @param length the length
     * @param n Manning roughness
     * @param entranceLoss entrance loss coefficient
     * @return the culvert
     */
    public static Culvert box(double span, double rise, double length, double n, double entranceLoss) {
        return new Culvert(0, span, rise, length, n, entranceLoss, Barrel.BOX);
    }

    @Override
    public long size(boolean f32) {
        return f32 ? 28 : 56;
    }

    @Override
    public void write(MemorySegment s, boolean f32) {
        double[] v = {diameter, span, rise, length, n, entranceLoss};
        for (int i = 0; i < 6; i++) {
            if (f32) {
                s.set(ValueLayout.JAVA_FLOAT, 4L * i, (float) v[i]);
            } else {
                s.set(ValueLayout.JAVA_DOUBLE, 8L * i, v[i]);
            }
        }
        s.set(ValueLayout.JAVA_INT, f32 ? 24 : 48, barrel.ordinal());
    }
}
