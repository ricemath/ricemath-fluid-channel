package com.ricemath.fluidchannel;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * The flow data of a reach.
 *
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 */
public record Reach(double discharge, double n, double slope, double k, double g) implements NativeStruct {
    @Override
    public long size(boolean f32) {
        return f32 ? 20 : 40;
    }

    @Override
    public void write(MemorySegment s, boolean f32) {
        double[] v = {discharge, n, slope, k, g};
        for (int i = 0; i < 5; i++) {
            if (f32) {
                s.set(ValueLayout.JAVA_FLOAT, 4L * i, (float) v[i]);
            } else {
                s.set(ValueLayout.JAVA_DOUBLE, 8L * i, v[i]);
            }
        }
    }
}
