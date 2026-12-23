package com.ricemath.conv;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Isolated JVM checks for the ordered library loader. */
public final class LoaderTest {
    private LoaderTest() {}
    private static void run(String classpath, String property, String environment, String systemPath,
                            boolean success) throws Exception {
        List<String> command = new ArrayList<>(List.of(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + systemPath));
        if (property != null) command.add("-Dricemath.conv.lib=" + property);
        command.addAll(List.of("-cp", classpath, LoaderTest.class.getName(), "probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_CONV_LIB");
        if (environment != null) builder.environment().put("RICEMATH_CONV_LIB", environment);
        Process process = builder.start();
        if (!process.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
            process.destroyForcibly(); throw new AssertionError("loader timed out");
        }
        String text = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ((process.exitValue() == 0) != success || (success && !text.contains("loader probe passed"))
            || (!success && (!text.contains("ricemath.conv.lib") || !text.contains("platform " + Native.platform()) || !text.contains(System.mapLibraryName("ricemath_conv_capi")))))
            throw new AssertionError(command + "\n" + text);
    }
    /** Runs subprocess checks.
     * @param args probe for the child process
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (Conv.outputLen(4, 2, 0) != 5) throw new AssertionError("probe");
            System.out.println("loader probe passed"); return;
        }
        String library = System.getProperty("ricemath.conv.lib");
        String classes = System.getProperty("java.class.path");
        String missing = Path.of("target/java/missing-library").toAbsolutePath().toString();
        run(classes, library, missing, "", true);
        run(classes, null, library, "", true);
        run(classes, missing, library, "", true);
        run(classes, null, null, Path.of(library).getParent().toString(), true);
        run(classes, missing, missing, "", false);
        Path jar = Path.of("target/java/loader-test.jar");
        try (JarOutputStream output = new JarOutputStream(Files.newOutputStream(jar));
             var paths = Files.walk(Path.of(classes))) {
            for (Path file : paths.filter(Files::isRegularFile).toList()) {
                output.putNextEntry(new JarEntry(Path.of(classes).relativize(file).toString().replace('\\', '/')));
                Files.copy(file, output); output.closeEntry();
            }
            output.putNextEntry(new JarEntry("native/" + Native.platform()
                + "/" + System.mapLibraryName("ricemath_conv_capi")));
            Files.copy(Path.of(library), output); output.closeEntry();
        }
        run(jar.toString(), null, null, "", true);
        Path bare = Path.of("target/java/bare-test.jar");
        try (JarOutputStream output = new JarOutputStream(Files.newOutputStream(bare));
             var paths = Files.walk(Path.of(classes))) {
            for (Path file : paths.filter(Files::isRegularFile).toList()) {
                output.putNextEntry(new JarEntry(Path.of(classes).relativize(file).toString().replace('\\', '/')));
                Files.copy(file, output); output.closeEntry();
            }
        }
        run(bare.toString(), null, null, "", false);
        System.out.println("Java loader property, environment, jar, system path and failure checks passed");
    }
}
