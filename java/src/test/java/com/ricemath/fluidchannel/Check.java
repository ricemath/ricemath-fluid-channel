package com.ricemath.fluidchannel;

/** Small assertion helpers for the plain Java tests. */
final class Check {
    private Check() {
    }

    static void that(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    static void equal(Object expected, Object actual, String message) {
        that(java.util.Objects.equals(expected, actual), message + ": expected " + expected + " but found " + actual);
    }
}
