package com.ricemath.fluidchannel;

import java.util.List;

/** The result of an uncertainty call: value, standard deviation, gradient and warnings, or a reason. */
public final class UncertainResult {
    private static final System.Logger LOG = System.getLogger(UncertainResult.class.getName());

    private final String output;
    private final Measured measured;
    private final double[] gradient;
    private final List<String> warnings;
    private final String unavailableReason;

    private UncertainResult(String output, Measured measured, double[] gradient, List<String> warnings,
            String unavailableReason) {
        this.output = output;
        this.measured = measured;
        this.gradient = gradient;
        this.warnings = warnings;
        this.unavailableReason = unavailableReason;
    }

    /**
     * Makes an available result. A near_limit warning writes one WARNING to the System.Logger.
     *
     * @param output the name of the output
     * @param measured the value and standard deviation
     * @param gradient the gradient
     * @param warnings the warnings, for example near_limit
     * @return the result
     */
    public static UncertainResult available(String output, Measured measured, double[] gradient,
            List<String> warnings) {
        List<String> w = List.copyOf(warnings);
        UncertainResult r = new UncertainResult(output, measured, gradient.clone(), w, null);
        if (w.stream().anyMatch(t -> t.startsWith("near_limit"))) {
            LOG.log(System.Logger.Level.WARNING, r.toString());
        }
        return r;
    }

    /**
     * Makes a result with no value.
     *
     * @param output the name of the output
     * @param reason the reason
     * @return the result
     */
    public static UncertainResult unavailable(String output, String reason) {
        return new UncertainResult(output, null, new double[0], List.of(), reason);
    }

    /**
     * Tells if the output has a value.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    private Measured need() {
        if (measured == null) {
            throw new FluidChannelException(ErrorKind.UNAVAILABLE_OUTPUT, output, unavailableReason, -1, null, null,
                    null, null, null);
        }
        return measured;
    }

    /**
     * Returns the value.
     *
     * @return the value
     */
    public double value() {
        return need().value();
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     */
    public double stdDev() {
        return need().stdDev();
    }

    /**
     * Returns the gradient.
     *
     * @return a copy of the gradient
     */
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    /**
     * Returns the warnings.
     *
     * @return the warnings
     */
    public List<String> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        if (measured == null) {
            return output + ": unavailable (" + unavailableReason + ")";
        }
        return output + "=" + measured.value() + " +- " + measured.stdDev() + " warnings=" + warnings;
    }
}
