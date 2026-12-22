package com.ricemath.conv;

/** Basic executable example and error contract. */
public final class Smoke {
    private Smoke() {}
    /** Runs the checks.
     * @param args unused */
    public static void main(String[] args) throws Exception {
        double[] out = new double[5];
        long n = Conv.convolve(new double[]{1, 2, 3, 4}, new double[]{.5, .25}, 0, out);
        if (n != 5 || !java.util.Arrays.equals(out, new double[]{.5, 1.25, 2, 2.75, 1}))
            throw new AssertionError("example");
        try {
            Conv.outputLen(4, 2, 99);
            throw new AssertionError("missing error");
        } catch (ConvException e) {
            if (e.kind() != ConvException.Kind.INVALID_INPUT || !e.detail().field().equals("mode"))
                throw new AssertionError(e);
        }
        String page = java.nio.file.Files.readString(java.nio.file.Path.of("java/README.md"));
        var example = java.util.regex.Pattern.compile("```java\\n(.*?)```", java.util.regex.Pattern.DOTALL).matcher(page);
        if (!example.find()) throw new AssertionError("missing complete Java example");
        var directory = java.nio.file.Path.of("target/java/example");
        java.nio.file.Files.createDirectories(directory);
        var source = directory.resolve("Example.java");
        java.nio.file.Files.writeString(source, example.group(1));
        int compiled = javax.tools.ToolProvider.getSystemJavaCompiler().run(null, null, null,
            "--release", "22", "-Xlint:all", "-Werror", "-cp", System.getProperty("java.class.path"),
            "-d", directory.toString(), source.toString());
        if (compiled != 0) throw new AssertionError("page example does not compile");
        Process child = new ProcessBuilder(java.nio.file.Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Dricemath.conv.lib=" + System.getProperty("ricemath.conv.lib"),
            "-cp", System.getProperty("java.class.path") + java.io.File.pathSeparator + directory, "Example")
            .redirectErrorStream(true).start();
        if (!child.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) {
            child.destroyForcibly(); throw new AssertionError("page example timed out");
        }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8).replace("\r\n", "\n");
        if (child.exitValue() != 0 || !output.equals("5 [0.5, 1.25, 2.0, 2.75, 1.0]\nINVALID_INPUT mode\nmust be 0, 1 or 2\n"))
            throw new AssertionError("page example output: " + output);
        System.out.println("Java smoke and complete user-page example passed");
    }
}
