// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.activity;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Runs each loader route in a fresh JVM. */
public final class LoaderTest {
    private LoaderTest() {}

    /** A minimal child process to exercise class initialization. */
    public static final class Probe {
        private Probe() {}
        /** Print a version, or a loader error.
         * @param args unused
         */
        public static void main(String[] args) {
            System.out.println(Activity.version());
        }
    }

    private static String run(String classpath, String property, String environment, String libraryPath,
                              boolean success, String... extra) throws Exception {
        var command = new ArrayList<>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + libraryPath));
        if (property != null) command.add("-Dricemath.activity.lib=" + property);
        command.addAll(List.of(extra));
        command.addAll(List.of("-cp", classpath, Probe.class.getName()));
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ACTIVITY_LIB");
        if (environment != null) builder.environment().put("RICEMATH_ACTIVITY_LIB", environment);
        var child = builder.start();
        if (!child.waitFor(10, TimeUnit.SECONDS)) {
            child.destroyForcibly();
            throw new AssertionError("Loader timeout");
        }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ((child.exitValue() == 0) != success) throw new AssertionError(output);
        return output;
    }

    private static void jar(Path output, String library) throws Exception {
        try (var jar = new JarOutputStream(Files.newOutputStream(output));
             var files = Files.walk(Path.of("target/java/classes"))) {
            for (Path path : files.filter(Files::isRegularFile).toList()) {
                jar.putNextEntry(new JarEntry(Path.of("target/java/classes").relativize(path).toString().replace('\\', '/')));
                Files.copy(path, jar);
                jar.closeEntry();
            }
            if (library != null) {
                jar.putNextEntry(new JarEntry("native/" + NativeSupport.platform() + "/" + System.mapLibraryName("ricemath_activity_capi")));
                Files.copy(Path.of(library), jar);
                jar.closeEntry();
            }
        }
    }

    /** Given each loader source, when a fresh JVM loads, then precedence and diagnostics hold.
     * @param args unused
     * @throws Exception on a failed subprocess
     */
    public static void main(String[] args) throws Exception {
        String library = System.getProperty("ricemath.activity.lib");
        String version = Activity.version();
        String classes = Path.of("target/java/classes").toAbsolutePath().toString();
        String none = Path.of("target/java/absent").toAbsolutePath().toString();
        String[] outputs = {
            run(classes, library, none, none, true),
            run(classes, null, library, none, true),
            run(classes, none, library, none, true),
            run(classes, null, null, Path.of(library).getParent().toString(), true)
        };
        for (String output : outputs) if (!output.strip().equals(version)) throw new AssertionError(output);
        Path packed = Path.of("target/java/loader-native.jar");
        jar(packed, library);
        if (!run(packed.toString(), null, null, none, true).strip().equals(version)) {
            throw new AssertionError("Packed native library version differs");
        }
        Path bare = Path.of("target/java/loader-bare.jar");
        jar(bare, null);
        String failure = run(bare.toString(), null, null, none, false);
        if (!failure.contains("ricemath.activity.lib") || !failure.contains(System.mapLibraryName("ricemath_activity_capi"))) {
            throw new AssertionError(failure);
        }
        String missing = run(packed.toString(), null, null, none, false, "-Dos.name=Linux", "-Dos.arch=riscv64");
        if (!missing.contains("linux-riscv64") || !missing.contains("ricemath.activity.lib")) {
            throw new AssertionError(missing);
        }
        System.out.println("LoaderTest: property, environment, jar, system path and missing-library message PASS");
    }
}
