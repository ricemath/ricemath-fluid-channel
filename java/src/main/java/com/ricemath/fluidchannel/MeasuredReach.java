package com.ricemath.fluidchannel;

/**
 * The flow data of a reach as measured numbers.
 *
 * @param discharge discharge, in volume per unit of time
 * @param n Manning roughness
 * @param slope bed slope, no unit
 * @param k unit factor of the Manning equation (1 for SI)
 * @param g gravity, in length per time squared
 */
public record MeasuredReach(Measured discharge, Measured n, Measured slope, Measured k, Measured g) {
    /**
     * Returns the plain reach made of the values.
     *
     * @return the reach
     */
    public Reach reach() {
        return new Reach(discharge.value(), n.value(), slope.value(), k.value(), g.value());
    }

    /**
     * Returns the standard deviations of the five reach fields, then the given ones.
     *
     * @param section the standard deviations of the two section slots
     * @param rest the standard deviations of the scalar inputs
     * @return the array for a Propagate method
     */
    public double[] stdDevs(double[] section, double... rest) {
        double[] all = new double[section.length + 5 + rest.length];
        System.arraycopy(section, 0, all, 0, section.length);
        double[] r = {discharge.stdDev(), n.stdDev(), slope.stdDev(), k.stdDev(), g.stdDev()};
        System.arraycopy(r, 0, all, section.length, 5);
        System.arraycopy(rest, 0, all, section.length + 5, rest.length);
        return all;
    }
}
