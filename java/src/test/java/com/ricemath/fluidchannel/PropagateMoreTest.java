package com.ricemath.fluidchannel;

import java.util.function.Supplier;

/** Checks the Measured overloads and Propagate methods of the second part (Given / When / Then in each method). */
public final class PropagateMoreTest {
    private static final Section SEC = Section.rectangle(2.0);
    private static final Culvert CUL = Culvert.circular(1.0, 30.0, 0.013, 0.5);
    private static final MeasuredSection MSEC = MeasuredSection.rectangle(Measured.exact(2.0));
    private static final MeasuredCulvert MCUL = MeasuredCulvert.circular(Measured.exact(1.0), Measured.exact(30.0),
            Measured.exact(0.013), Measured.exact(0.5));

    private PropagateMoreTest() {
    }

    private static Measured[] exact(double... v) {
        Measured[] m = new Measured[v.length];
        for (int i = 0; i < v.length; i++) {
            m[i] = Measured.exact(v[i]);
        }
        return m;
    }

    // Given exact inputs, When the Measured overload runs, Then the value has the bits of the plain call and the deviation is 0.
    private static void exactMatchesPlain(String label, UncertainResult r, double plain) {
        Check.that(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(plain), label + " bits");
        Check.that(r.stdDev() == 0.0, label + " exact deviation");
        Check.that(r.gradient().length > 0, label + " gradient");
    }

    private static void plainFunctions() {
        Measured[] a = exact(0.8, 1.5, 0.013, 1.0);
        exactMatchesPlain("frictionSlope", FluidChannel.frictionSlope(MSEC, a[0], a[1], a[2], a[3]),
                FluidChannel.frictionSlope(SEC, 0.8, 1.5, 0.013, 1.0));
        Measured[] b = exact(0.8, 1.5, 0.013, 0.001, 1.0, 9.81);
        exactMatchesPlain("gvfSlope", FluidChannel.gvfSlope(MSEC, b[0], b[1], b[2], b[3], b[4], b[5]),
                FluidChannel.gvfSlope(SEC, 0.8, 1.5, 0.013, 0.001, 1.0, 9.81));
        Measured[] c = exact(1.5, 0.013, 0.001, 1.0);
        exactMatchesPlain("normalDepth", FluidChannel.normalDepth(MSEC, c[0], c[1], c[2], c[3]),
                FluidChannel.normalDepth(SEC, 1.5, 0.013, 0.001, 1.0));
        Measured[] d = exact(1.5, 50.0, 0.001);
        exactMatchesPlain("chezyNormalDepth", FluidChannel.chezyNormalDepth(MSEC, d[0], d[1], d[2]),
                FluidChannel.chezyNormalDepth(SEC, 1.5, 50.0, 0.001));
        Measured[] e = exact(1.0, 1.0, 9.81);
        exactMatchesPlain("culvertFullFlowLoss", FluidChannel.culvertFullFlowLoss(MCUL, e[0], e[1], e[2]),
                FluidChannel.culvertFullFlowLoss(CUL, 1.0, 1.0, 9.81));
        Measured[] f = exact(0.5, 1.0, 9.81);
        exactMatchesPlain("culvertFullFlowDischarge", FluidChannel.culvertFullFlowDischarge(MCUL, f[0], f[1], f[2]),
                FluidChannel.culvertFullFlowDischarge(CUL, 0.5, 1.0, 9.81));
        Measured[] g = exact(1.0, 1.0, 9.81, 0.5, 0.01);
        exactMatchesPlain("culvertOutletControlHeadwater",
                FluidChannel.culvertOutletControlHeadwater(MCUL, g[0], g[1], g[2], g[3], g[4]),
                FluidChannel.culvertOutletControlHeadwater(CUL, 1.0, 1.0, 9.81, 0.5, 0.01));
        Measured[] h = exact(2.0, 1.0, 9.81, 0.5, 0.01);
        exactMatchesPlain("culvertOutletControlDischarge",
                FluidChannel.culvertOutletControlDischarge(MCUL, h[0], h[1], h[2], h[3], h[4]),
                FluidChannel.culvertOutletControlDischarge(CUL, 2.0, 1.0, 9.81, 0.5, 0.01));
    }

    // Given the sediment and compound functions, When an input has a deviation, Then the result carries a positive deviation.
    private static void deviations() {
        Measured t = new Measured(2.0, 0.1);
        Measured[] s = {Measured.exact(2650.0), Measured.exact(1000.0), Measured.exact(0.001), Measured.exact(9.81)};
        UncertainResult shields = FluidChannel.shieldsParameter(t, s[0], s[1], s[2], s[3]);
        Check.that(shields.stdDev() > 0.0 && shields.gradient().length == 5, "shields");
        UncertainResult crit = FluidChannel.criticalShearStress(new Measured(0.047, 0.005), s[0], s[1], s[2], s[3]);
        Check.that(crit.stdDev() > 0.0 && crit.gradient().length == 5, "critical shear");
        Measured theta = Measured.exact(0.047);
        UncertainResult mpm = FluidChannel.bedloadMpm(t, theta, s[0], s[1], s[2], s[3]);
        Check.that(mpm.stdDev() > 0.0 && mpm.gradient().length == 6, "mpm");
        UncertainResult eb = FluidChannel.bedloadEb(t, theta, s[0], s[1], s[2], s[3], Measured.exact(1e-6));
        Check.that(eb.stdDev() > 0.0 && eb.gradient().length == 7, "eb");
        Measured[] w = exact(5.0, 1.5, 1.0, 10.0, 10.0, 2.0, 0.03, 0.05, 1.0);
        UncertainResult dcm = FluidChannel.compoundConveyanceDcm(w[0], w[1], w[2], w[3], w[4],
                new Measured(2.0, 0.05), w[6], w[7], w[8]);
        Check.that(dcm.stdDev() > 0.0 && dcm.gradient().length == 9, "dcm");
        UncertainResult scm = FluidChannel.compoundConveyanceScm(w[0], w[1], w[2], w[3], w[4],
                new Measured(2.0, 0.05), w[6], w[7], w[8]);
        Check.that(scm.stdDev() > 0.0 && scm.value() > 0.0, "scm");
    }

    // Given a culvert and a section with deviations, When the Measured overload runs, Then it equals the array form.
    private static void measuredEqualsArray() {
        MeasuredSection ms = MeasuredSection.rectangle(new Measured(2.0, 0.05));
        UncertainResult m = FluidChannel.normalDepth(ms, new Measured(1.5, 0.1), Measured.exact(0.013),
                Measured.exact(0.001), Measured.exact(1.0));
        UncertainResult p = FluidChannel.normalDepthPropagate(SEC, new double[] {1.5, 0.013, 0.001, 1.0},
                new double[] {0.05, 0.0, 0.1, 0.0, 0.0, 0.0}, null);
        Check.that(m.value() == p.value() && m.stdDev() == p.stdDev(), "normal depth measured equals array");
        MeasuredCulvert mc = MeasuredCulvert.circular(new Measured(1.0, 0.01), Measured.exact(30.0),
                new Measured(0.013, 0.001), Measured.exact(0.5));
        UncertainResult c = FluidChannel.culvertFullFlowLoss(mc, new Measured(1.0, 0.05), Measured.exact(1.0),
                Measured.exact(9.81));
        UncertainResult q = FluidChannel.culvertFullFlowLossPropagate(CUL, new double[] {1.0, 1.0, 9.81},
                new double[] {0.01, 0.0, 0.0, 0.001, 0.0, 0.05, 0.0, 0.0}, null);
        Check.that(c.value() == q.value() && c.stdDev() == q.stdDev() && c.stdDev() > 0.0, "culvert measured equals array");
        double[][] r = new double[8][8];
        for (int i = 0; i < 8; i++) {
            r[i][i] = 1.0;
        }
        r[0][3] = 0.5;
        r[3][0] = 0.5;
        UncertainResult corr = FluidChannel.culvertFullFlowLossPropagate(CUL, new double[] {1.0, 1.0, 9.81},
                new double[] {0.01, 0.0, 0.0, 0.001, 0.0, 0.05, 0.0, 0.0}, r);
        Check.that(corr.value() == q.value(), "correlation keeps the value");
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
        rejects("frictionSlope", () -> FluidChannel.frictionSlopePropagate(SEC, new double[] {0.8, 1.5, -0.013, 1.0}, sd, null));
        rejects("gvfSlope", () -> FluidChannel.gvfSlopePropagate(SEC, new double[] {0.8, 1.5, 0.013, 0.001, 1.0, -9.81}, sd, null));
        rejects("normalDepth", () -> FluidChannel.normalDepthPropagate(SEC, new double[] {1.5, -0.013, 0.001, 1.0}, sd, null));
        rejects("chezyNormalDepth", () -> FluidChannel.chezyNormalDepthPropagate(SEC, new double[] {1.5, -50.0, 0.001}, sd, null));
        rejects("culvertFullFlowLoss", () -> FluidChannel.culvertFullFlowLossPropagate(CUL, new double[] {1.0, 1.0, -9.81}, sd, null));
        rejects("culvertFullFlowDischarge", () -> FluidChannel.culvertFullFlowDischargePropagate(CUL, new double[] {0.5, 1.0, -9.81}, sd, null));
        rejects("culvertOutletControlHeadwater", () -> FluidChannel.culvertOutletControlHeadwaterPropagate(CUL,
                new double[] {1.0, 1.0, -9.81, 0.5, 0.01}, sd, null));
        rejects("culvertOutletControlDischarge", () -> FluidChannel.culvertOutletControlDischargePropagate(CUL,
                new double[] {2.0, 1.0, -9.81, 0.5, 0.01}, sd, null));
        rejects("shieldsParameter", () -> FluidChannel.shieldsParameterPropagate(new double[] {2.0, 2650.0, 1000.0, -0.001, 9.81}, sd, null));
        rejects("criticalShearStress", () -> FluidChannel.criticalShearStressPropagate(new double[] {0.047, 2650.0, 1000.0, -0.001, 9.81}, sd, null));
        rejects("bedloadMpm", () -> FluidChannel.bedloadMpmPropagate(new double[] {2.0, 0.047, 2650.0, 1000.0, -0.001, 9.81}, sd, null));
        rejects("bedloadEb", () -> FluidChannel.bedloadEbPropagate(new double[] {2.0, 0.047, 2650.0, 1000.0, -0.001, 9.81, 1e-6}, sd, null));
        rejects("compoundConveyanceDcm", () -> FluidChannel.compoundConveyanceDcmPropagate(
                new double[] {5.0, 1.5, 1.0, 10.0, 10.0, 2.0, -0.03, 0.05, 1.0}, sd, null));
        rejects("compoundConveyanceScm", () -> FluidChannel.compoundConveyanceScmPropagate(
                new double[] {5.0, 1.5, 1.0, 10.0, 10.0, 2.0, -0.03, 0.05, 1.0}, sd, null));
        rejects("wrong std_dev length", () -> FluidChannel.culvertFullFlowLossPropagate(CUL, new double[] {1.0, 1.0, 9.81},
                new double[] {0.0, 0.0}, null));
    }

    // Given a depth at the seam of a compound section, When propagation runs, Then the result has the warning near_limit.
    private static void nearLimit() {
        UncertainResult r = FluidChannel.compoundConveyanceDcmPropagate(
                new double[] {5.0, 1.5, 1.0, 10.0, 10.0, 1.0, 0.03, 0.05, 1.0},
                new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.05, 0.0, 0.0, 0.0}, null);
        Check.that(!r.warnings().isEmpty() && r.warnings().get(0).startsWith("near_limit"), "near_limit warning");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        plainFunctions();
        deviations();
        measuredEqualsArray();
        errors();
        nearLimit();
        System.out.println("PropagateMoreTest: ok");
    }
}
