package com.ricemath.fluidchannel;

/** Runs the plain and the measured example of java/README.md and compares their nominal bits. */
public final class DocsExampleTest {
    private DocsExampleTest() {
    }

    // Given the README examples, When they run, Then the measured value has the plain bits and the deviation is 0.03.
    /**
     * Runs the check.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double area = FluidChannel.flowArea(Section.rectangle(3.0), 0.5);
        UncertainResult r = FluidChannel.flowArea(MeasuredSection.rectangle(Measured.exact(3.0)),
                new Measured(0.5, 0.01));
        Check.that(Double.doubleToLongBits(area) == Double.doubleToLongBits(r.value()), "nominal bits");
        Check.that(Math.abs(r.stdDev() - 0.03) < 1e-12, "std dev " + r.stdDev());
        float f = FluidChannel.flowArea(Section.rectangle(3.0f), 0.5f);
        Check.that(f == 1.5f, "float call");
        System.out.println("DocsExampleTest: ok");
    }
}
