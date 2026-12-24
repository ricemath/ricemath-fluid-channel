package com.ricemath.fluidchannel;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Checks the Measured overloads and the Propagate methods (Given / When / Then in each method). */
public final class PropagateTest {
    private PropagateTest() {
    }

    private static Section plain(String kind, double p1, double p2) {
        return switch (kind) {
            case "rect" -> Section.rectangle(p1);
            case "trap" -> Section.trapezoid(p1, p2);
            case "tri" -> Section.triangle(p1);
            case "circ" -> Section.circle(p1);
            default -> throw new IllegalArgumentException(kind);
        };
    }

    private static UncertainResult run(String function, Section s, double depth) {
        double[] sd = {1.0, 1.0, 1.0};
        double[] v = {depth};
        return switch (function) {
            case "flow_area" -> FluidChannel.flowAreaPropagate(s, v, sd, null);
            case "wetted_perimeter" -> FluidChannel.wettedPerimeterPropagate(s, v, sd, null);
            case "top_width" -> FluidChannel.topWidthPropagate(s, v, sd, null);
            case "hydraulic_radius" -> FluidChannel.hydraulicRadiusPropagate(s, v, sd, null);
            case "centroid_depth" -> FluidChannel.centroidDepthPropagate(s, v, sd, null);
            default -> null;
        };
    }

    // Given the reference rows, When the array method runs, Then value and gradient agree with the reference.
    private static int replay() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(System.getProperty("reference", "tests/data/uncertain_reference.tsv")))) {
            if (line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t");
            double p1 = Double.parseDouble(c[2]);
            double p2 = Double.parseDouble(c[3]);
            double depth = Double.parseDouble(c[4]);
            UncertainResult r = run(c[0], plain(c[1], p1, p2), depth);
            if (r == null) {
                continue;
            }
            double want = Double.parseDouble(c[8]);
            Check.that(Math.abs(r.value() - want) <= 1e-12 * Math.max(1.0, Math.abs(want)), c[0] + " value");
            double[] g = r.gradient();
            double[] d = {Double.parseDouble(c[5]), Double.parseDouble(c[6]), Double.parseDouble(c[7])};
            for (int i = 0; i < 3; i++) {
                if (i == 1 && (c[1].equals("rect") || c[1].equals("tri") || c[1].equals("circ"))) {
                    Check.that(g[1] == 0.0, c[0] + " unused slot gradient");
                } else {
                    Check.that(Math.abs(g[i] - d[i]) <= 1e-9 * Math.max(1.0, Math.abs(d[i])), c[0] + " gradient " + i);
                }
            }
            double var = 0;
            for (int i = 0; i < 3; i++) {
                var += g[i] * g[i];
            }
            Check.that(Math.abs(r.stdDev() - Math.sqrt(var)) <= 1e-12 * Math.max(1.0, Math.sqrt(var)), c[0] + " stdDev");
            // The Measured overload gives the same numbers as the array method.
            UncertainResult m = switch (c[0]) {
                case "flow_area" -> FluidChannel.flowArea(measured(c[1], p1, p2), new Measured(depth, 1.0));
                default -> null;
            };
            if (m != null) {
                Check.that(m.value() == r.value() && m.stdDev() == r.stdDev(), "measured overload equals array form");
            }
            rows++;
        }
        return rows;
    }

    private static MeasuredSection measured(String kind, double p1, double p2) {
        return switch (kind) {
            case "rect" -> MeasuredSection.rectangle(new Measured(p1, 1.0));
            case "trap" -> MeasuredSection.trapezoid(new Measured(p1, 1.0), new Measured(p2, 1.0));
            case "tri" -> MeasuredSection.triangle(new Measured(p1, 1.0));
            default -> MeasuredSection.circle(new Measured(p1, 1.0));
        };
    }

    // Given a plain call, When the same inputs are exact, Then the nominal bits match and the deviation is zero.
    private static void exactAndPlain() {
        UncertainResult r = FluidChannel.rectangularWeirDischarge(Measured.exact(2.0), Measured.exact(0.3),
                Measured.exact(0.6), Measured.exact(9.81));
        Check.that(Double.doubleToLongBits(r.value())
                == Double.doubleToLongBits(FluidChannel.rectangularWeirDischarge(2.0, 0.3, 0.6, 9.81)), "bits");
        Check.that(r.stdDev() == 0.0, "all exact");
        Check.that(Float.isFinite(FluidChannel.rectangularWeirDischarge(2.0f, 0.3f, 0.6f, 9.81f)), "float caller");
    }

    // Given correlated inputs, When propagation runs, Then the variance is the double sum of g u g u r.
    private static void correlated() {
        double[] sd = {0.1, 0.02, 0.05, 0.0};
        double[][] r = {{1, 0.5, 0, 0}, {0.5, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}};
        UncertainResult res = FluidChannel.rectangularWeirDischargePropagate(new double[] {2.0, 0.3, 0.6, 9.81}, sd, r);
        double[] g = res.gradient();
        double var = 0;
        for (int i = 0; i < 4; i++) {
            for (int j = 0; j < 4; j++) {
                var += g[i] * g[j] * sd[i] * sd[j] * r[i][j];
            }
        }
        Check.that(Math.abs(res.stdDev() - Math.sqrt(var)) <= 1e-12 * Math.sqrt(var), "variance sum");
        UncertainResult indep = FluidChannel.rectangularWeirDischargePropagate(new double[] {2.0, 0.3, 0.6, 9.81}, sd, null);
        UncertainResult ident = FluidChannel.rectangularWeirDischargePropagate(new double[] {2.0, 0.3, 0.6, 9.81}, sd,
                new double[][] {{1, 0, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}});
        Check.that(indep.stdDev() == ident.stdDev(), "omitted correlation is identity");
    }

    // Given invalid inputs, When a method runs, Then the exception names the kind and the input.
    private static void errors() {
        try {
            FluidChannel.rectangularWeirDischargePropagate(new double[] {2.0, 0.3, 0.6, 9.81},
                    new double[] {0.1, -1.0, 0.0, 0.0}, null);
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "kind");
            Check.equal("std_dev", e.field(), "field");
        }
        try {
            FluidChannel.rectangularWeirDischarge(Measured.exact(-2.0), Measured.exact(0.3), Measured.exact(0.6),
                    Measured.exact(9.81));
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "plain range error kind");
        }
        try {
            FluidChannel.flowAreaPropagate(Section.rectangle(1.0), new double[] {1.0}, new double[] {0.1}, null);
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal("std_dev", e.field(), "length check");
        }
    }

    // Given an input whose two-sigma interval crosses its range, When propagation runs, Then near_limit names it.
    private static void nearLimit() {
        UncertainResult r = FluidChannel.rectangularWeirDischargePropagate(new double[] {2.0, 0.01, 0.6, 9.81},
                new double[] {0.0, 0.01, 0.0, 0.0}, null);
        Check.that(r.warnings().size() == 1 && r.warnings().get(0).startsWith("near_limit"), "warning " + r.warnings());
        Check.that(r.toString().contains("head"), "toString names the input " + r);
        Check.that(r.warnings().equals(List.of("near_limit: head")), "warning text");
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        exactAndPlain();
        correlated();
        errors();
        nearLimit();
        int rows = replay();
        Check.that(rows > 30, "too few reference rows: " + rows);
        System.out.println("PropagateTest: " + rows + " reference rows agree");
    }
}
