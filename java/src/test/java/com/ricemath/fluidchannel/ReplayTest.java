package com.ricemath.fluidchannel;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays the rows of the repository fixtures through the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double number(String text) {
        return switch (text) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    private static Section section(String[] v) {
        return switch (v[0]) {
            case "rect" -> Section.rectangle(number(v[1]));
            case "trap" -> Section.trapezoid(number(v[1]), number(v[2]));
            case "tri" -> Section.triangle(number(v[1]));
            case "circ" -> Section.circle(number(v[1]));
            default -> throw new IllegalArgumentException("section " + v[0]);
        };
    }

    private static Culvert culvert(String[] v, String[] a) {
        double length = number(a[1]);
        double n = number(a[2]);
        double loss = number(a[3]);
        return v[0].equals("box") ? Culvert.box(number(v[1]), number(v[2]), length, n, loss)
                : Culvert.circular(number(v[1]), length, n, loss);
    }

    private static Method find(String name, boolean f32) {
        for (Method m : FluidChannel.class.getMethods()) {
            boolean isF32 = false;
            for (Class<?> t : m.getParameterTypes()) {
                isF32 |= t == float.class;
            }
            boolean plain = m.getReturnType() == double.class || m.getReturnType() == float.class
                    || m.getReturnType() == double[].class;
            if (plain && m.getName().equals(name) && isF32 == f32) {
                return m;
            }
        }
        throw new IllegalStateException("no method " + name + (f32 ? " (float)" : ""));
    }

    private static Object convert(Class<?> type, double v) {
        return type == float.class ? (Object) (float) v : (Object) v;
    }

    private static Object[] arguments(Method m, String function, String variant, String[] a) {
        String[] parts = variant.split("@")[0].split("/");
        Class<?>[] types = m.getParameterTypes();
        List<Object> out = new ArrayList<>();
        boolean culvertFunction = function.startsWith("culvert_");
        int next = 0;
        if (culvertFunction) {
            out.add(culvert(parts, a));
            out.add(convert(types[1], number(a[0])));
            next = 4;
            for (int i = 2; i < types.length; i++) {
                out.add(convert(types[i], number(a[next++])));
            }
            return out.toArray();
        }
        for (Class<?> t : types) {
            if (t == Section.class) {
                out.add(section(parts));
            } else if (t == Reach.class) {
                double[] r = new double[5];
                for (int i = 0; i < 5; i++) {
                    r[i] = number(a[next++]);
                }
                out.add(new Reach(r[0], r[1], r[2], r[3], r[4]));
            } else if (t == int.class) {
                out.add(Integer.parseInt(variant.split("@")[1]));
            } else {
                out.add(convert(t, number(a[next++])));
            }
        }
        return out.toArray();
    }

    private static void replay(Path file, boolean f32, int[] counts) throws Exception {
        double eps = f32 ? Math.ulp(1.0f) : Math.ulp(1.0);
        List<String> lines = Files.readAllLines(file);
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] c = line.split("\t");
            String function = c[0];
            String[] a = java.util.Arrays.copyOfRange(c, 2, 10);
            Method m = find(camel(function), f32);
            Object[] args = arguments(m, function, c[1], a);
            String label = file.getFileName() + " " + function + " " + c[1] + " " + String.join(",", a);
            Object result = null;
            FluidChannelException error = null;
            try {
                result = m.invoke(null, args);
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof FluidChannelException f) {
                    error = f;
                } else {
                    throw e;
                }
            }
            if (!c[10].equals("-")) {
                String[] want = c[10].split(":");
                Check.that(error != null, label + ": expected error " + c[10]);
                String kind = want[0].replaceAll("([a-z])([A-Z])", "$1_$2").toUpperCase(java.util.Locale.ROOT);
                Check.equal(kind, error.kind().name(), label + " kind");
                if (want.length > 1) {
                    Check.equal(want[1], error.field(), label + " field");
                }
                counts[1]++;
            } else if (!c[11].equals("-")) {
                Check.that(error == null, label + ": unexpected error " + error);
                double got = ((Number) result).doubleValue();
                double expected = number(c[11]);
                double scale = number(c[13]);
                double tolerance = number(c[14]) * eps * scale;
                Check.that(Math.abs(got - expected) <= tolerance,
                        label + ": got " + got + " expected " + expected + " tolerance " + tolerance);
                counts[0]++;
            }
        }
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a row fails
     */
    public static void main(String[] args) throws Exception {
        Path dir = Path.of(System.getProperty("fixtures.dir", "tests/fixtures"));
        int[] counts = new int[2];
        replay(dir.resolve("values.tsv"), false, counts);
        replay(dir.resolve("values_f32.tsv"), true, counts);
        Check.that(counts[0] > 1000 && counts[1] > 100, "too few rows replayed: " + counts[0] + "/" + counts[1]);
        System.out.println("ReplayTest: " + counts[0] + " values and " + counts[1] + " errors agree");
    }
}
