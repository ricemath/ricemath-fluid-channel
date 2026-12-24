package com.ricemath.fluidchannel;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Checks Measured and UncertainResult (Given / When / Then in each method). */
public final class MeasuredTest {
    private MeasuredTest() {
    }

    private static void construct() {
        Measured m = new Measured(2.5, 0.1);
        Check.that(m.value() == 2.5 && m.stdDev() == 0.1, "accessors");
        Check.that(Measured.exact(3.0).stdDev() == 0.0, "exact has zero std dev");
    }

    private static void reject() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("no exception");
            } catch (FluidChannelException e) {
                Check.equal("std_dev", e.field(), "field");
                Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "kind");
            }
        }
    }

    private static void available() {
        UncertainResult r = UncertainResult.available("q", new Measured(4.0, 0.5), new double[] {1.0, 2.0},
                List.of());
        Check.that(r.isAvailable(), "available");
        Check.that(r.value() == 4.0 && r.stdDev() == 0.5, "value and std dev");
        Check.that(r.gradient().length == 2 && r.gradient()[1] == 2.0, "gradient");
        Check.that(r.warnings().isEmpty(), "no warnings");
    }

    private static void unavailable() {
        UncertainResult r = UncertainResult.unavailable("depth", "no_value");
        Check.that(!r.isAvailable(), "not available");
        try {
            r.value();
            throw new AssertionError("no exception");
        } catch (FluidChannelException e) {
            Check.equal(ErrorKind.UNAVAILABLE_OUTPUT, e.kind(), "kind");
            Check.equal("depth", e.field(), "output");
            Check.equal("no_value", e.reason(), "reason");
        }
    }

    private static void nearLimit() {
        List<LogRecord> seen = new ArrayList<>();
        Logger jul = Logger.getLogger(UncertainResult.class.getName());
        Handler h = new Handler() {
            @Override
            public void publish(LogRecord r) {
                seen.add(r);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        jul.addHandler(h);
        try {
            UncertainResult r = UncertainResult.available("q", new Measured(1.0, 0.0), new double[0],
                    List.of("near_limit: input"));
            Check.that(r.warnings().get(0).contains("near_limit"), "warnings");
            Check.that(r.toString().contains("near_limit"), "toString");
            long n = seen.stream().filter(x -> x.getLevel() == java.util.logging.Level.WARNING).count();
            Check.equal(1L, n, "one WARNING");
        } finally {
            jul.removeHandler(h);
        }
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        construct();
        reject();
        available();
        unavailable();
        nearLimit();
        System.out.println("MeasuredTest: ok");
    }
}
