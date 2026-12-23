package com.ricemath.fluidchannel;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Runs the loader in separate VMs so each check starts without a loaded library. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /** @param args optional child mode
     * @throws Exception if a child VM or filesystem check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("missing")) {
                System.setProperty("os.arch", "missing-architecture");
                try {
                    FluidChannel.version();
                    throw new AssertionError("missing platform loaded");
                } catch (FluidChannelException e) {
                    Check.equal(ErrorKind.LIBRARY_NOT_FOUND, e.kind(), "missing library kind");
                    Check.that(e.getMessage().contains(Native.platform()), "platform in error");
                    Check.that(e.getMessage().contains(Native.PROPERTY), "property in error");
                }
            } else {
                Check.that(!FluidChannel.version().isEmpty(), "packed library version");
                try (var directories = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                    Path extracted = directories.findFirst().orElseThrow();
                    Check.that(Files.isDirectory(extracted), "process extraction directory");
                    if (Files.getFileStore(extracted).supportsFileAttributeView("posix")) {
                        Check.equal(java.nio.file.attribute.PosixFilePermissions.fromString("rwx------"),
                                Files.getPosixFilePermissions(extracted), "private extraction directory");
                    }
                }
            }
            return;
        }
        String originalOs = System.getProperty("os.name");
        String originalArch = System.getProperty("os.arch");
        try {
            for (String[] mapping : List.of(
                    new String[]{"Linux", "amd64", "linux-x86_64"},
                    new String[]{"Linux", "aarch64", "linux-aarch64"},
                    new String[]{"Mac OS X", "x86_64", "macos-x86_64"},
                    new String[]{"Darwin", "arm64", "macos-aarch64"},
                    new String[]{"Windows 11", "amd64", "windows-x86_64"})) {
                System.setProperty("os.name", mapping[0]);
                System.setProperty("os.arch", mapping[1]);
                Check.equal(mapping[2], Native.platform(), "normalized platform");
            }
        } finally {
            System.setProperty("os.name", originalOs);
            System.setProperty("os.arch", originalArch);
        }
        Path temporary = Files.createTempDirectory("fluid-channel-loader-test-");
        try {
            for (String mode : List.of("packed", "missing")) {
                ProcessBuilder builder = new ProcessBuilder(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                        "-Djava.io.tmpdir=" + temporary, "-cp", System.getProperty("java.class.path"),
                        LoaderTest.class.getName(), mode);
                for (String variable : List.of("RICEMATH_FLUID_CHANNEL_LIB", "JAVA_TOOL_OPTIONS",
                        "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
                    builder.environment().remove(variable);
                }
                Process child = builder.inheritIO().start();
                if (!child.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
                    child.destroyForcibly().waitFor();
                    throw new AssertionError("loader child timeout");
                }
                Check.equal(0, child.exitValue(), "loader child " + mode);
                try (var files = Files.list(temporary)) {
                    Check.equal(0L, files.count(), "native extraction removed on shutdown");
                }
            }
        } finally {
            Files.delete(temporary);
        }
        System.out.println("Java loader: packed load, missing platform and cleanup passed");
    }
}
