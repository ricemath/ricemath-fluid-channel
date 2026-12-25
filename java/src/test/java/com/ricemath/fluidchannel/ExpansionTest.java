package com.ricemath.fluidchannel;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Checks the parabola, compound and sediment methods against the reference tables of tests/data/. */
public final class ExpansionTest {
    private ExpansionTest() {
    }

    private static double[] numbers(String[] f) {
        double[] v = new double[f.length - 1];
        for (int i = 1; i < f.length; i++) {
            v[i - 1] = f[i].equals("-") ? Double.NaN : Double.parseDouble(f[i]);
        }
        return v;
    }

    private static double shape(String name, double[] v) {
        return switch (name) {
            case "parabola_area" -> FluidChannel.parabolaArea(v[0], v[1]);
            case "parabola_wetted_perimeter" -> FluidChannel.parabolaWettedPerimeter(v[0], v[1]);
            case "parabola_top_width" -> FluidChannel.parabolaTopWidth(v[0], v[1]);
            case "parabola_hydraulic_radius" -> FluidChannel.parabolaHydraulicRadius(v[0], v[1]);
            case "compound_flow_area" -> FluidChannel.compoundFlowArea(v[0], v[1], v[2], v[3], v[4], v[5]);
            case "compound_wetted_perimeter" ->
                FluidChannel.compoundWettedPerimeter(v[0], v[1], v[2], v[3], v[4], v[5]);
            case "compound_top_width" -> FluidChannel.compoundTopWidth(v[0], v[1], v[2], v[3], v[4], v[5]);
            case "compound_hydraulic_radius" ->
                FluidChannel.compoundHydraulicRadius(v[0], v[1], v[2], v[3], v[4], v[5]);
            case "compound_conveyance_dcm" ->
                FluidChannel.compoundConveyanceDcm(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]);
            case "compound_conveyance_scm" ->
                FluidChannel.compoundConveyanceScm(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]);
            default -> throw new IllegalArgumentException(name);
        };
    }

    private static double shape32(String name, double[] v) {
        float[] f = new float[v.length];
        for (int i = 0; i < v.length; i++) {
            f[i] = (float) v[i];
        }
        return switch (name) {
            case "parabola_area" -> FluidChannel.parabolaArea(f[0], f[1]);
            case "parabola_wetted_perimeter" -> FluidChannel.parabolaWettedPerimeter(f[0], f[1]);
            case "parabola_top_width" -> FluidChannel.parabolaTopWidth(f[0], f[1]);
            case "parabola_hydraulic_radius" -> FluidChannel.parabolaHydraulicRadius(f[0], f[1]);
            case "compound_flow_area" -> FluidChannel.compoundFlowArea(f[0], f[1], f[2], f[3], f[4], f[5]);
            case "compound_wetted_perimeter" ->
                FluidChannel.compoundWettedPerimeter(f[0], f[1], f[2], f[3], f[4], f[5]);
            case "compound_top_width" -> FluidChannel.compoundTopWidth(f[0], f[1], f[2], f[3], f[4], f[5]);
            case "compound_hydraulic_radius" ->
                FluidChannel.compoundHydraulicRadius(f[0], f[1], f[2], f[3], f[4], f[5]);
            case "compound_conveyance_dcm" ->
                FluidChannel.compoundConveyanceDcm(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], f[8]);
            case "compound_conveyance_scm" ->
                FluidChannel.compoundConveyanceScm(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], f[8]);
            default -> throw new IllegalArgumentException(name);
        };
    }

    private static double sediment(String name, double[] v) {
        return switch (name) {
            case "shields_parameter" -> FluidChannel.shieldsParameter(v[0], v[2], v[3], v[4], v[5]);
            case "critical_shear_stress" -> FluidChannel.criticalShearStress(v[1], v[2], v[3], v[4], v[5]);
            case "bedload_mpm" -> FluidChannel.bedloadMpm(v[0], v[1], v[2], v[3], v[4], v[5]);
            case "bedload_eb" -> FluidChannel.bedloadEb(v[0], v[1], v[2], v[3], v[4], v[5], v[6]);
            default -> throw new IllegalArgumentException(name);
        };
    }

    private static double sediment32(String name, double[] v) {
        float[] f = new float[v.length];
        for (int i = 0; i < v.length; i++) {
            f[i] = (float) v[i];
        }
        return switch (name) {
            case "shields_parameter" -> FluidChannel.shieldsParameter(f[0], f[2], f[3], f[4], f[5]);
            case "critical_shear_stress" -> FluidChannel.criticalShearStress(f[1], f[2], f[3], f[4], f[5]);
            case "bedload_mpm" -> FluidChannel.bedloadMpm(f[0], f[1], f[2], f[3], f[4], f[5]);
            case "bedload_eb" -> FluidChannel.bedloadEb(f[0], f[1], f[2], f[3], f[4], f[5], f[6]);
            default -> throw new IllegalArgumentException(name);
        };
    }

    private static int replay(String file, int inputs, boolean isShape) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(System.getProperty("data.dir", "tests/data"), file));
        int count = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] f = line.split("\t");
            double[] v = numbers(f);
            double want = v[v.length - 1];
            double got = isShape ? shape(f[0], v) : sediment(f[0], v);
            Check.that(Math.abs(got - want) <= 1e-13 * Math.abs(want), line + ": " + got);
            double got32 = isShape ? shape32(f[0], v) : sediment32(f[0], v);
            Check.that(Math.abs(got32 - want) <= 2e-5 * Math.abs(want), line + " f32: " + got32);
            count++;
        }
        return count;
    }

    private static void rejects(Runnable call, String field) {
        try {
            call.run();
        } catch (FluidChannelException e) {
            Check.that(e.getMessage() != null && !e.getMessage().isEmpty(), "message of " + field);
            return;
        }
        throw new AssertionError(field + ": no exception");
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a table cannot be read
     */
    public static void main(String[] args) throws Exception {
        int shapes = replay("shapes.tsv", 9, true);
        int sed = replay("sediment.tsv", 7, false);
        Check.equal(40, shapes, "shape rows");
        Check.equal(24, sed, "sediment rows");
        rejects(() -> FluidChannel.parabolaArea(1.0, -1.0), "parabola depth");
        rejects(() -> FluidChannel.compoundFlowArea(4.0, 1.0, 1.0, -1.0, 6.0, 1.5), "left width");
        rejects(() -> FluidChannel.bedloadEb(1.0, 0.047, 2650.0, 1000.0, 0.0, 9.81, 1e-6), "grain diameter");
        rejects(() -> FluidChannel.shieldsParameter(1.0f, 2650.0f, 1000.0f, 0.0f, 9.81f), "f32 grain diameter");
        System.out.println("ExpansionTest: " + shapes + " shape rows and " + sed + " sediment rows agree");
    }
}
