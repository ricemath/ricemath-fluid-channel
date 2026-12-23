package com.ricemath.fluidchannel;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Calls the methods from 4 threads at once and compares each result with the single thread result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        Section s = Section.trapezoid(2.0, 1.5);
        double expected = FluidChannel.manningDischarge(s, 0.8, 0.03, 0.001, 1.0);
        double expectedDepth = FluidChannel.normalDepth(s, expected, 0.03, 0.001, 1.0);
        ExecutorService pool = Executors.newFixedThreadPool(4);
        List<Future<Integer>> jobs = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Callable<Integer> job = () -> {
                int bad = 0;
                for (int i = 0; i < 2000; i++) {
                    bad += FluidChannel.manningDischarge(s, 0.8, 0.03, 0.001, 1.0) == expected ? 0 : 1;
                    bad += FluidChannel.normalDepth(s, expected, 0.03, 0.001, 1.0) == expectedDepth ? 0 : 1;
                    try {
                        FluidChannel.flowArea(s, -1.0);
                        bad++;
                    } catch (FluidChannelException e) {
                        bad += e.field().equals("depth") ? 0 : 1;
                    }
                }
                return bad;
            };
            jobs.add(pool.submit(job));
        }
        int bad = 0;
        for (Future<Integer> f : jobs) {
            bad += f.get();
        }
        pool.shutdown();
        Check.equal(0, bad, "wrong results from threads");
        System.out.println("ThreadTest: 4 threads agree");
    }
}
