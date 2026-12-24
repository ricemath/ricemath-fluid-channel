package com.ricemath.fluidchannel;

import java.util.function.Supplier;

/** Checks the Measured overloads and Propagate methods of the third part (Given / When / Then in each method). */
public final class PropagateLastTest {
    private static final Section SEC = Section.rectangle(2.0);
    private static final MeasuredSection MSEC = MeasuredSection.rectangle(Measured.exact(2.0));
    private static final Reach REACH = new Reach(1.5, 0.013, 0.001, 1.0, 9.81);
    private static final MeasuredReach MREACH = new MeasuredReach(Measured.exact(1.5), Measured.exact(0.013),
            Measured.exact(0.001), Measured.exact(1.0), Measured.exact(9.81));

    private PropagateLastTest() {
    }

    private static Measured m(double v) {
        return Measured.exact(v);
    }

    // Given exact inputs, When the Measured overload runs, Then the value has the bits of the plain call and the deviation is 0.
    private static void same(String label, UncertainResult r, double plain) {
        Check.that(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(plain), label + " bits");
        Check.that(r.stdDev() == 0.0, label + " exact deviation");
        Check.that(r.gradient().length > 0, label + " gradient");
    }

    private static void plainFunctions() {
        same("manningDischarge", FluidChannel.manningDischarge(MSEC, m(0.8), m(0.013), m(0.001), m(1.0)),
                FluidChannel.manningDischarge(SEC, 0.8, 0.013, 0.001, 1.0));
        same("chezyDischarge", FluidChannel.chezyDischarge(MSEC, m(0.8), m(50.0), m(0.001)),
                FluidChannel.chezyDischarge(SEC, 0.8, 50.0, 0.001));
        same("criticalSlope", FluidChannel.criticalSlope(MSEC, m(1.5), m(0.013), m(1.0), m(9.81)),
                FluidChannel.criticalSlope(SEC, 1.5, 0.013, 1.0, 9.81));
        same("manningRoughness", FluidChannel.manningRoughness(MSEC, m(0.8), m(1.5), m(0.001), m(1.0)),
                FluidChannel.manningRoughness(SEC, 0.8, 1.5, 0.001, 1.0));
        same("chezyCoefficient", FluidChannel.chezyCoefficient(MSEC, m(0.8), m(1.5), m(0.001)),
                FluidChannel.chezyCoefficient(SEC, 0.8, 1.5, 0.001));
        same("meanBoundaryShearStress", FluidChannel.meanBoundaryShearStress(MSEC, m(0.8), m(0.001), m(1000.0), m(9.81)),
                FluidChannel.meanBoundaryShearStress(SEC, 0.8, 0.001, 1000.0, 9.81));
        same("standardStepDepth", FluidChannel.standardStepDepth(MSEC, MREACH, m(0.8), m(-10.0)),
                FluidChannel.standardStepDepth(SEC, REACH, 0.8, -10.0));
    }

    // Given the shape functions without a plain Java method, When the inputs are exact, Then the deviation is 0 and the value is above 0.
    private static void shapes() {
        Measured[] w = {m(5.0), m(1.5), m(1.0), m(10.0), m(10.0), m(2.0)};
        UncertainResult[] c = {
            FluidChannel.compoundFlowArea(w[0], w[1], w[2], w[3], w[4], w[5]),
            FluidChannel.compoundWettedPerimeter(w[0], w[1], w[2], w[3], w[4], w[5]),
            FluidChannel.compoundTopWidth(w[0], w[1], w[2], w[3], w[4], w[5]),
            FluidChannel.compoundHydraulicRadius(w[0], w[1], w[2], w[3], w[4], w[5]),
            FluidChannel.parabolaArea(m(0.5), m(1.2)),
            FluidChannel.parabolaWettedPerimeter(m(0.5), m(1.2)),
            FluidChannel.parabolaTopWidth(m(0.5), m(1.2)),
            FluidChannel.parabolaHydraulicRadius(m(0.5), m(1.2)),
        };
        for (int i = 0; i < c.length; i++) {
            Check.that(c[i].value() > 0.0 && c[i].stdDev() == 0.0, "shape " + i);
        }
        UncertainResult p = FluidChannel.parabolaArea(new Measured(0.5, 0.01), new Measured(1.2, 0.02));
        UncertainResult q = FluidChannel.parabolaAreaPropagate(new double[] {0.5, 1.2}, new double[] {0.01, 0.02}, null);
        Check.that(p.stdDev() > 0.0 && p.value() == q.value() && p.stdDev() == q.stdDev(), "parabola measured equals array");
        UncertainResult s = FluidChannel.standardStepDepth(MSEC, new MeasuredReach(new Measured(1.5, 0.1), m(0.013),
                m(0.001), m(1.0), m(9.81)), new Measured(0.8, 0.01), m(-10.0));
        UncertainResult t = FluidChannel.standardStepDepthPropagate(SEC, REACH, new double[] {0.8, -10.0},
                new double[] {0.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0}, null);
        Check.that(s.stdDev() > 0.0 && s.value() == t.value() && s.stdDev() == t.stdDev(), "step measured equals array");
        Check.equal(9, s.gradient().length, "step gradient length");
    }

    private static void rejects(String label, Supplier<UncertainResult> call) {
        try {
            call.get();
        } catch (FluidChannelException e) {
            Check.equal(ErrorKind.INVALID_INPUT, e.kind(), label + " kind");
            return;
        }
        throw new AssertionError(label + ": no exception");
    }

    // Given one invalid input for each function, When the method runs, Then the exception has the kind invalid_input.
    private static void errors() {
        double[] sd = new double[16];
        double[] w = {5.0, 1.5, 1.0, 10.0, 10.0, -2.0};
        rejects("compoundFlowArea", () -> FluidChannel.compoundFlowAreaPropagate(w, sd, null));
        rejects("compoundWettedPerimeter", () -> FluidChannel.compoundWettedPerimeterPropagate(w, sd, null));
        rejects("compoundTopWidth", () -> FluidChannel.compoundTopWidthPropagate(w, sd, null));
        rejects("compoundHydraulicRadius", () -> FluidChannel.compoundHydraulicRadiusPropagate(w, sd, null));
        rejects("parabolaArea", () -> FluidChannel.parabolaAreaPropagate(new double[] {-0.5, 1.2}, sd, null));
        rejects("parabolaWettedPerimeter", () -> FluidChannel.parabolaWettedPerimeterPropagate(new double[] {-0.5, 1.2}, sd, null));
        rejects("parabolaTopWidth", () -> FluidChannel.parabolaTopWidthPropagate(new double[] {-0.5, 1.2}, sd, null));
        rejects("parabolaHydraulicRadius", () -> FluidChannel.parabolaHydraulicRadiusPropagate(new double[] {-0.5, 1.2}, sd, null));
        rejects("standardStepDepth", () -> FluidChannel.standardStepDepthPropagate(SEC, new Reach(1.5, -0.013, 0.001, 1.0, 9.81),
                new double[] {0.8, -10.0}, sd, null));
        rejects("chezyCoefficient", () -> FluidChannel.chezyCoefficientPropagate(SEC, new double[] {0.8, -1.5, 0.001}, sd, null));
        rejects("chezyDischarge", () -> FluidChannel.chezyDischargePropagate(SEC, new double[] {0.8, -50.0, 0.001}, sd, null));
        rejects("criticalSlope", () -> FluidChannel.criticalSlopePropagate(SEC, new double[] {1.5, -0.013, 1.0, 9.81}, sd, null));
        rejects("manningDischarge", () -> FluidChannel.manningDischargePropagate(SEC, new double[] {0.8, -0.013, 0.001, 1.0}, sd, null));
        rejects("manningRoughness", () -> FluidChannel.manningRoughnessPropagate(SEC, new double[] {0.8, -1.5, 0.001, 1.0}, sd, null));
        rejects("meanBoundaryShearStress", () -> FluidChannel.meanBoundaryShearStressPropagate(SEC,
                new double[] {0.8, 0.001, 1000.0, -9.81}, sd, null));
        rejects("wrong std_dev length", () -> FluidChannel.standardStepDepthPropagate(SEC, REACH, new double[] {0.8, -10.0},
                new double[] {0.0, 0.0}, null));
    }

    // Given a depth at the bank height of a compound section, When propagation runs, Then the result has the warning near_limit.
    private static void nearLimit() {
        UncertainResult r = FluidChannel.compoundFlowAreaPropagate(new double[] {5.0, 1.5, 1.0, 10.0, 10.0, 1.0},
                new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.05}, null);
        Check.that(!r.warnings().isEmpty() && r.warnings().get(0).startsWith("near_limit"), "near_limit warning");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        plainFunctions();
        shapes();
        errors();
        nearLimit();
        System.out.println("PropagateLastTest: ok");
    }
}
