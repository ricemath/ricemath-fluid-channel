package com.ricemath.fluidchannel;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    /** Functions without a Java method; java/README.md gives the reason of each. */
    private static final Map<String, String> EXCEPTIONS = Map.of(
            "rm_fluidchannel_error_kind", "kind",
            "rm_fluidchannel_error_kind_name", "kind");

    private CoverageTest() {
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    private static boolean hasMethod(String name, boolean f32) {
        for (java.lang.reflect.Method m : FluidChannel.class.getMethods()) {
            if (!m.getName().equals(name)) {
                continue;
            }
            boolean hasFloat = false;
            for (Class<?> t : m.getParameterTypes()) {
                hasFloat |= t == float.class;
            }
            if (hasFloat == f32) {
                return true;
            }
        }
        return false;
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of(System.getProperty("header", "capi/include/ricemath_fluidchannel.h")));
        header += Files.readString(Path.of(System.getProperty("expansion", "capi/include/ricemath_fluidchannel_expansion.h")));
        String readme = Files.readString(Path.of(System.getProperty("readme", "java/README.md")));
        Matcher m = Pattern.compile("^(?:int32_t |const char \\*)(rm_fluidchannel_[a-z0-9_]+)\\(", Pattern.MULTILINE)
                .matcher(header);
        int count = 0;
        while (m.find()) {
            String symbol = m.group(1);
            // The number forms of this language come with their own task.
            if ((symbol.endsWith("_ratio") || symbol.endsWith("_i64"))
                    && hasMethod(camel(symbol.substring("rm_fluidchannel_".length(), symbol.lastIndexOf('_'))), false)) {
                continue;
            }
            count++;
            String base = symbol.substring("rm_fluidchannel_".length());
            boolean f32 = base.endsWith("_f32");
            if (f32) {
                base = base.substring(0, base.length() - 4);
            }
            if (EXCEPTIONS.containsKey(symbol)) {
                Check.that(!hasMethod(camel(base), f32), symbol + " is in the exception list but has a method");
                Check.that(readme.contains("`" + symbol + "`"), symbol + " has no reason in java/README.md");
            } else {
                Check.that(hasMethod(camel(base), f32), symbol + " has no Java method and no exception entry");
            }
        }
        Check.that(count > 80, "the header lists too few functions: " + count);
        List<String> extra = List.of("version");
        for (String name : extra) {
            Check.that(hasMethod(name, false), "no method " + name);
        }
        System.out.println("CoverageTest: " + count + " functions covered");
    }
}
