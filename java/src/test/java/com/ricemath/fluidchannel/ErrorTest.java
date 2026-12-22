package com.ricemath.fluidchannel;

import java.nio.file.Path;
import java.util.List;

/** Checks that rejected input gives a Java exception with the error fields, and that a missing library is named. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void rejected() {
        Section s = Section.rectangle(3.0);
        try {
            FluidChannel.flowArea(s, 0.0);
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "kind");
            Check.equal("depth", e.field(), "field");
            Check.equal(1, e.position(), "position");
            Check.equal("must be greater than 0", e.reason(), "reason");
            Check.that(e.expected() == null && e.foundValue() == null, "unset details are null");
            Check.that(e.getMessage().contains("depth"), "message names the field");
        }
        try {
            FluidChannel.criticalDepth(s, 1.0f, 0.0f);
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal("g", e.field(), "binary32 field");
        }
        try {
            FluidChannel.directStepLength(s, new Reach(1, 0.013, 0.001, 1, 9.80665), 0.5, 0.6, 0);
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "steps kind");
        }
        Check.equal(3.0, FluidChannel.flowArea(s, 1.0), "the process goes on after an error");
    }

    private static void missingLibrary(String file) throws Exception {
        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        ProcessBuilder pb = new ProcessBuilder(List.of(java, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.fluid-channel.lib=/nonexistent/" + file, "-cp", System.getProperty("java.class.path"),
                "com.ricemath.fluidchannel.ErrorTest", "child"));
        pb.redirectErrorStream(true);
        Process p = pb.start();
        String out = new String(p.getInputStream().readAllBytes());
        p.waitFor();
        Check.that(out.contains("ricemath.fluid-channel.lib"), "message names the property: " + out);
        Check.that(out.contains(System.mapLibraryName("ricemath_fluid_channel_capi")), "message names the file: " + out);
        Check.that(out.contains("LIBRARY_NOT_FOUND"), "kind is library not found: " + out);
    }

    /**
     * Runs the test.
     *
     * @param args "child" to only call the library and print the error
     * @throws Exception when the test fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            try {
                FluidChannel.version();
            } catch (FluidChannelException e) {
                System.out.println(e.kind() + " " + e.getMessage());
            }
            return;
        }
        rejected();
        missingLibrary("missing.so");
        System.out.println("ErrorTest: ok");
    }
}
