package com.ricemath.fluidchannel;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function that docs/uncertainty-scope.md marks "in scope" has no Propagate method in FluidChannel.java. */
public final class ScopeTest {
    /** In-scope functions without a Propagate method, each with its reason. */
    private static final Map<String, String> EXCEPTIONS = Map.of(
            "sequent_depth", "the C header has no sequent_depth_propagate entry point");

    private ScopeTest() {
    }

    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    // Given the scope table, When each in-scope function is looked up, Then it has a Propagate method or a named exception.
    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String doc = Files.readString(Path.of(System.getProperty("scope", "docs/uncertainty-scope.md")));
        Matcher m = Pattern.compile("^\\| `[a-z]+/([a-z_0-9]+)` \\| in scope \\|", Pattern.MULTILINE).matcher(doc);
        int count = 0;
        while (m.find()) {
            String name = m.group(1);
            if (name.endsWith("_u") || name.endsWith("_propagate")) {
                continue;
            }
            count++;
            if (EXCEPTIONS.containsKey(name)) {
                continue;
            }
            String method = camel(name) + "Propagate";
            boolean found = false;
            for (java.lang.reflect.Method x : FluidChannel.class.getMethods()) {
                found |= x.getName().equals(method);
            }
            Check.that(found, name + " is in scope and has no " + method + " method");
        }
        Check.that(count >= 50, "the scope table lists too few functions: " + count);
        System.out.println("ScopeTest: " + count + " in-scope functions checked");
    }
}
