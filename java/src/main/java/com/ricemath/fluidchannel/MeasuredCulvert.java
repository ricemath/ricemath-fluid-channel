package com.ricemath.fluidchannel;

/**
 * A full-barrel culvert whose dimensions are measured numbers. A dimension that the barrel does not use is ignored.
 *
 * @param diameter diameter of a circular barrel
 * @param span span of a box barrel
 * @param rise rise of a box barrel
 * @param length length of the barrel
 * @param n Manning roughness of the barrel
 * @param entranceLoss entrance loss coefficient
 * @param barrel the kind of the barrel
 */
public record MeasuredCulvert(Measured diameter, Measured span, Measured rise, Measured length, Measured n,
        Measured entranceLoss, Culvert.Barrel barrel) {
    private static final Measured NONE = Measured.exact(0.0);

    /**
     * Makes a circular culvert.
     *
     * @param diameter the diameter
     * @param length the length
     * @param n Manning roughness
     * @param entranceLoss entrance loss coefficient
     * @return the culvert
     */
    public static MeasuredCulvert circular(Measured diameter, Measured length, Measured n, Measured entranceLoss) {
        return new MeasuredCulvert(diameter, NONE, NONE, length, n, entranceLoss, Culvert.Barrel.CIRCULAR);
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
    public static MeasuredCulvert box(Measured span, Measured rise, Measured length, Measured n,
            Measured entranceLoss) {
        return new MeasuredCulvert(NONE, span, rise, length, n, entranceLoss, Culvert.Barrel.BOX);
    }

    /**
     * Returns the plain culvert made of the values.
     *
     * @return the culvert
     */
    public Culvert culvert() {
        return new Culvert(diameter.value(), span.value(), rise.value(), length.value(), n.value(),
                entranceLoss.value(), barrel);
    }

    /**
     * Returns the standard deviations of the five culvert slots, then the given ones.
     *
     * @param rest the standard deviations of the scalar inputs
     * @return the array for a Propagate method
     */
    public double[] stdDevs(double... rest) {
        double[] all = new double[5 + rest.length];
        if (barrel == Culvert.Barrel.BOX) {
            all[0] = span.stdDev();
            all[1] = rise.stdDev();
        } else {
            all[0] = diameter.stdDev();
        }
        all[2] = length.stdDev();
        all[3] = n.stdDev();
        all[4] = entranceLoss.stdDev();
        System.arraycopy(rest, 0, all, 5, rest.length);
        return all;
    }
}
