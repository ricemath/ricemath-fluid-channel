package com.ricemath.fluidchannel;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** The calls into the C library. Each call has its own confined arena, so no memory outlives a call. */
@SuppressWarnings("restricted")
final class Native {
    /** The name of the system property that names the library file. */
    static final String PROPERTY = "ricemath.fluid-channel.lib";
    /** The name of the environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_FLUID_CHANNEL_LIB";
    private static final String LIBRARY = "ricemath_fluid_channel_capi";
    private static final String PREFIX = "rm_fluidchannel_";
    private static final long DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {
    }

    private static SymbolLookup library;

    /** Loads the library on first use; a failed load is tried again on the next call. */
    private static synchronized SymbolLookup lookup() {
        if (library == null) {
            library = load();
        }
        return library;
    }

    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static SymbolLookup open(Path file) {
        return SymbolLookup.libraryLookup(file, Arena.global());
    }

    private static SymbolLookup load() {
        String name = fileName();
        String named = System.getProperty(PROPERTY);
        String source = "the system property " + PROPERTY;
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
            source = "the environment variable " + ENVIRONMENT;
        }
        if (named != null && !named.isEmpty()) {
            try {
                return open(Path.of(named));
            } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
                throw FluidChannelException.of(ErrorKind.LIBRARY_NOT_FOUND,
                        "cannot load " + named + " named by " + source + "; the expected file is " + name);
            }
        }
        SymbolLookup packed = packed(name);
        if (packed != null) {
            return packed;
        }
        try {
            return SymbolLookup.libraryLookup(name, Arena.global());
        } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
            throw FluidChannelException.of(ErrorKind.LIBRARY_NOT_FOUND,
                    "cannot find the library for platform " + platform() + ": " + name
                    + " in the jar or on the system library path; set the system property "
                    + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + name);
        }
    }

    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) {
            os = "windows";
        } else if (os.equals("mac os x") || os.equals("darwin")) {
            os = "macos";
        }
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static void cleanup(Arena arena, Path dir, Path file) {
        try {
            arena.close();
        } finally {
            try {
                Files.deleteIfExists(file);
                Files.deleteIfExists(dir);
            } catch (IOException e) {
                // A file scanner may temporarily hold the file on Windows. Retry at VM exit.
                dir.toFile().deleteOnExit();
                file.toFile().deleteOnExit();
            }
        }
    }

    private static SymbolLookup packed(String name) {
        String resource = "/native/" + platform() + "/" + name;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-fluid-channel-");
            Path file = dir.resolve(name);
            Arena arena = Arena.ofShared();
            try {
                Files.copy(in, file);
                SymbolLookup loaded = SymbolLookup.libraryLookup(file, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> cleanup(arena, dir, file),
                        "fluid-channel-native-cleanup"));
                return loaded;
            } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
                cleanup(arena, dir, file);
                throw e;
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
            throw FluidChannelException.of(ErrorKind.LIBRARY_NOT_FOUND,
                    "cannot load " + resource + " for platform " + platform() + "; set the system property "
                    + PROPERTY + " to a library file: " + e.getMessage());
        }
    }

    private static MethodHandle handle(String name, FunctionDescriptor descriptor, String key) {
        return HANDLES.computeIfAbsent(key, k -> {
            MemorySegment symbol = lookup().find(PREFIX + name).orElseThrow(() -> FluidChannelException.of(
                    ErrorKind.LIBRARY_NOT_FOUND, "the library has no function " + PREFIX + name));
            return LINKER.downcallHandle(symbol, descriptor);
        });
    }

    private static ValueLayout scalar(boolean f32) {
        return f32 ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
    }

    private static Object box(boolean f32, double value) {
        return f32 ? (Object) Float.valueOf((float) value) : (Object) Double.valueOf(value);
    }

    private static MemorySegment[] copyStructs(Arena arena, boolean f32, NativeStruct[] structs) {
        MemorySegment[] out = new MemorySegment[structs.length];
        for (int i = 0; i < structs.length; i++) {
            MemorySegment seg = arena.allocate(structs[i].size(f32), 8);
            structs[i].write(seg, f32);
            out[i] = seg;
        }
        return out;
    }

    private static int invoke(MethodHandle h, List<Object> args) {
        try {
            return (int) h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException("the call into the C library failed", e);
        }
    }

    /**
     * Calls a function that returns one number.
     *
     * @param f32 true for the binary32 function
     * @param name the function name without prefix and without the f32 suffix
     * @param structs the struct arguments in order
     * @param a the number arguments in order
     * @param steps the unsigned step count that follows the numbers, or -1 for none
     * @return the result as a double
     */
    static double call(boolean f32, String name, NativeStruct[] structs, double[] a, int steps) {
        boolean integer = name.equals("profile_class");
        List<MemoryLayout> types = new ArrayList<>();
        for (int i = 0; i < structs.length; i++) {
            types.add(ValueLayout.ADDRESS);
        }
        for (int i = 0; i < a.length; i++) {
            types.add(scalar(f32));
        }
        if (steps >= 0) {
            types.add(ValueLayout.JAVA_INT);
        }
        types.add(ValueLayout.ADDRESS);
        types.add(ValueLayout.ADDRESS);
        String symbol = name + (f32 ? "_f32" : "");
        MethodHandle h = handle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, types.toArray(new MemoryLayout[0])),
                symbol);
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            for (MemorySegment s : copyStructs(arena, f32, structs)) {
                args.add(s);
            }
            for (double v : a) {
                args.add(box(f32, v));
            }
            if (steps >= 0) {
                args.add(steps);
            }
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            args.add(out);
            args.add(detail);
            int code = invoke(h, args);
            if (code != 0) {
                throw error(code, detail);
            }
            if (integer) {
                return out.get(ValueLayout.JAVA_INT, 0);
            }
            return f32 ? out.get(ValueLayout.JAVA_FLOAT, 0) : out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls a _propagate function that returns one output with its uncertainty.
     *
     * @param name the function name without prefix and without the _propagate suffix
     * @param section the section, or null when the function has none
     * @param a the scalar inputs in plain-call order
     * @param names the names of the scalar inputs
     * @param stdDev the standard deviations, section slots first
     * @param corr the correlation matrix, or null for independent inputs
     * @return the result
     */
    static UncertainResult propagate(String name, NativeStruct section, double[] a, String[] names, double[] stdDev,
            double[][] corr) {
        return propagate(name, section, null, a, names, stdDev, corr);
    }

    /**
     * Calls a _propagate function that takes a section and a reach.
     *
     * @param name the function name without prefix and without the _propagate suffix
     * @param section the section
     * @param reach the reach, or null when the function has none
     * @param a the scalar inputs in plain-call order
     * @param names the names of the scalar inputs
     * @param stdDev the standard deviations: section slots, reach fields, then the scalars
     * @param corr the correlation matrix, or null for independent inputs
     * @return the result
     */
    static UncertainResult propagate(String name, NativeStruct section, Reach reach, double[] a, String[] names,
            double[] stdDev, double[][] corr) {
        int slots = section == null ? 0 : section instanceof Culvert ? 5 : 2;
        slots += reach == null ? 0 : 5;
        int n = slots + a.length;
        if (stdDev == null || stdDev.length != n) {
            throw new FluidChannelException(ErrorKind.INVALID_INPUT, "std_dev", "must have one value for each input",
                    -1, (long) n, stdDev == null ? 0L : (long) stdDev.length, null, null, null);
        }
        if (corr != null) {
            boolean square = corr.length == n;
            for (int i = 0; square && i < n; i++) {
                square = corr[i] != null && corr[i].length == n;
            }
            if (!square) {
                throw new FluidChannelException(ErrorKind.INVALID_INPUT, "corr", "must be a square matrix with one row for each input",
                        -1, (long) n, (long) corr.length, null, null, null);
            }
        }
        List<MemoryLayout> types = new ArrayList<>();
        if (section != null) {
            types.add(ValueLayout.ADDRESS);
        }
        if (reach != null) {
            types.add(ValueLayout.ADDRESS);
        }
        for (int i = 0; i < a.length; i++) {
            types.add(ValueLayout.JAVA_DOUBLE);
        }
        for (int i = 0; i < 7; i++) {
            types.add(ValueLayout.ADDRESS);
        }
        String symbol = name + "_propagate";
        MethodHandle h = handle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, types.toArray(new MemoryLayout[0])),
                symbol);
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            if (section != null) {
                args.add(copyStructs(arena, false, new NativeStruct[] {section})[0]);
            }
            if (reach != null) {
                args.add(copyStructs(arena, false, new NativeStruct[] {reach})[0]);
            }
            for (double v : a) {
                args.add(Double.valueOf(v));
            }
            MemorySegment sd = arena.allocate(8L * n, 8);
            MemorySegment matrix = MemorySegment.NULL;
            MemorySegment value = arena.allocate(8, 8);
            MemorySegment deviation = arena.allocate(8, 8);
            MemorySegment note = arena.allocate(4, 4);
            MemorySegment grad = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            for (int i = 0; i < n; i++) {
                sd.setAtIndex(ValueLayout.JAVA_DOUBLE, i, stdDev[i]);
            }
            if (corr != null) {
                matrix = arena.allocate(8L * n * n, 8);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) {
                        matrix.setAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * n + j, corr[i][j]);
                    }
                }
            }
            args.add(sd);
            args.add(matrix);
            args.add(value);
            args.add(deviation);
            args.add(note);
            args.add(grad);
            args.add(detail);
            int code = invoke(h, args);
            if (code != 0) {
                throw error(code, detail);
            }
            int code2 = note.get(ValueLayout.JAVA_INT, 0);
            int kind = code2 & 255;
            int at = (code2 >> 8) - 1;
            String[] all = new String[n];
            for (int i = 0; i < n; i++) {
                all[i] = i >= slots ? names[i - slots] : i >= slots - (reach == null ? 0 : 5)
                        ? new String[] {"discharge", "n", "slope", "k", "g"}[i - (slots - 5)] : sectionSlot(section, i);
            }
            String where = at >= 0 && at < n ? ": " + all[at] : "";
            if (kind == 2) {
                throw new FluidChannelException(ErrorKind.UNAVAILABLE_OUTPUT, name,
                        "the output has no value near a jump" + where, at, null, null, null, null, null);
            }
            double[] g = new double[n];
            for (int i = 0; i < n; i++) {
                g[i] = grad.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
            }
            List<String> warnings = kind == 1 ? List.of("near_limit" + where) : List.of();
            return UncertainResult.available(name, new Measured(value.get(ValueLayout.JAVA_DOUBLE, 0),
                    deviation.get(ValueLayout.JAVA_DOUBLE, 0)), g, warnings);
        }
    }

    private static String sectionSlot(NativeStruct struct, int slot) {
        if (struct instanceof Culvert c) {
            String[] box = {"span", "rise", "length", "n", "entrance_loss"};
            String[] circ = {"diameter", "unused", "length", "n", "entrance_loss"};
            return c.barrel() == Culvert.Barrel.BOX ? box[slot] : circ[slot];
        }
        Section section = (Section) struct;
        String[] pair = switch (section.kind()) {
            case RECTANGULAR -> new String[] {"width", "unused"};
            case TRAPEZOIDAL -> new String[] {"bottom_width", "side_slope"};
            case TRIANGULAR -> new String[] {"side_slope", "unused"};
            case CIRCULAR -> new String[] {"diameter", "unused"};
        };
        return pair[slot];
    }

    /**
     * Calls the standard-step profile function.
     *
     * @param f32 true for the binary32 function
     * @param structs the section and the reach
     * @param depth the start depth
     * @param stations the stations
     * @return the depths at the stations
     */
    static double[] profile(boolean f32, NativeStruct[] structs, double depth, double[] stations) {
        String symbol = "standard_step_profile" + (f32 ? "_f32" : "");
        MethodHandle h = handle(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS,
                ValueLayout.ADDRESS, scalar(f32), ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
                ValueLayout.ADDRESS, ValueLayout.ADDRESS), symbol);
        int width = f32 ? 4 : 8;
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            for (MemorySegment s : copyStructs(arena, f32, structs)) {
                args.add(s);
            }
            args.add(box(f32, depth));
            MemorySegment in = arena.allocate(Math.max(1, stations.length) * (long) width, 8);
            MemorySegment out = arena.allocate(Math.max(1, stations.length) * (long) width, 8);
            for (int i = 0; i < stations.length; i++) {
                if (f32) {
                    in.setAtIndex(ValueLayout.JAVA_FLOAT, i, (float) stations[i]);
                } else {
                    in.setAtIndex(ValueLayout.JAVA_DOUBLE, i, stations[i]);
                }
            }
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
            args.add(in);
            args.add((long) stations.length);
            args.add((long) stations.length);
            args.add(out);
            args.add(detail);
            int code = invoke(h, args);
            if (code != 0) {
                throw error(code, detail);
            }
            double[] result = new double[stations.length];
            for (int i = 0; i < result.length; i++) {
                result[i] = f32 ? out.getAtIndex(ValueLayout.JAVA_FLOAT, i) : out.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
            }
            return result;
        }
    }

    /**
     * Returns the version of the library.
     *
     * @return the version text
     */
    static String version() {
        MethodHandle h = handle("version", FunctionDescriptor.of(ValueLayout.ADDRESS), "version");
        try {
            MemorySegment text = (MemorySegment) h.invokeWithArguments();
            return text.reinterpret(Long.MAX_VALUE).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException("the call into the C library failed", e);
        }
    }

    private static FluidChannelException error(int code, MemorySegment detail) {
        int kindNumber = code & 255;
        int position = (code >> 8) - 1;
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        String field = detail.getString(48);
        String reason = detail.getString(80);
        Long expected = (set & 1) != 0 ? detail.get(ValueLayout.JAVA_LONG, 8) : null;
        Long found = (set & 2) != 0 ? detail.get(ValueLayout.JAVA_LONG, 16) : null;
        Long index = (set & 4) != 0 ? detail.get(ValueLayout.JAVA_LONG, 24) : null;
        Double expectedValue = (set & 8) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 32) : null;
        Double foundValue = (set & 16) != 0 ? detail.get(ValueLayout.JAVA_DOUBLE, 40) : null;
        return new FluidChannelException(ErrorKind.ofNumber(kindNumber), field, reason, position, expected, found,
                index, expectedValue, foundValue);
    }

    /**
     * Widens binary32 numbers.
     *
     * @param a the numbers
     * @return the same numbers as doubles
     */
    static double[] widen(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    /**
     * Narrows doubles that hold binary32 values.
     *
     * @param a the numbers
     * @return the same numbers as floats
     */
    static float[] narrow(double[] a) {
        float[] r = new float[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = (float) a[i];
        }
        return r;
    }
}
