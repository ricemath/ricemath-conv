package com.ricemath.conv;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Parameter;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Executable header coverage, oracle replay, error, and concurrency checks. */
public final class Replay {
    private Replay() {}
    private static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        return b.toString();
    }
    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    private static Method method(String name, boolean f32) {
        String javaName = camel(name);
        if (f32 && Set.of("fft_len", "fft_scratch_len", "oa_block_len", "oa_scratch_len",
                "stream_scratch_len", "wiener_scratch_len", "output_len", "choose_method", "method_cost", "u_work_len", "u3_work_len", "output_len_3d").contains(name))
            javaName += "F32";
        for (Method m : Conv.class.getDeclaredMethods()) {
            if (!m.getName().equals(javaName)) continue;
            boolean single = Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == float[].class || t == float.class);
            boolean floating = Arrays.stream(m.getParameterTypes()).anyMatch(t -> t == double[].class || t == double.class || t == float[].class || t == float.class);
            if (!floating || single == f32) return m;
        }
        throw new AssertionError("Missing method " + javaName);
    }
    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_conv.h"));
        var matcher = Pattern.compile("\\b(rm_conv_[a-z0-9_]+)\\(([^;]+)\\);").matcher(header);
        Set<String> seen = new HashSet<>();
        while (matcher.find()) {
            String symbol = matcher.group(1);
            String name = symbol.substring(8);
            boolean f32 = name.endsWith("_f32");
            if (f32) name = name.substring(0, name.length() - 4);
            Method m = method(name, f32);
            require(java.lang.reflect.Modifier.isPublic(m.getModifiers()), symbol);
            require(m.getReturnType() != void.class, symbol);
            seen.add(symbol);
        }
        require(seen.size() >= 60, "coverage parser saw too few functions");
        require(Conv.version().matches("[0-9]+\\.[0-9]+\\.[0-9]+.*"), "version");
        for (int code = 0; code <= 5; code++) {
            require(Conv.errorKind(code).ordinal() == code, "kind");
            require(!Conv.errorKindName(code).isBlank(), "kind name");
        }
        System.out.println("Java header coverage: " + seen.size() + " functions");
    }
    private static double number(String s) {
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }
    private static double[] values(String s) {
        if (s.equals("empty") || s.equals("-")) return new double[0];
        return Arrays.stream(s.split(",")).mapToDouble(Replay::number).toArray();
    }
    private static Object array(double[] a, boolean f32) {
        if (!f32) return a.clone();
        float[] b = new float[a.length];
        for (int i = 0; i < a.length; i++) b[i] = (float) a[i];
        return b;
    }
    private static int mode(String s) {
        return switch (s) { case "same" -> 1; case "valid" -> 2; default -> 0; };
    }
    private static Object call(Method method, Object[] args) throws Exception {
        try { return method.invoke(null, args); }
        catch (InvocationTargetException e) {
            if (e.getCause() instanceof ConvException c) throw c;
            throw new AssertionError(method.toString(), e.getCause());
        }
    }
    private static void bound(double[] actual, String reference, String tolerance, String scales,
                              boolean f32, String routeX) {
        double[] expected = values(reference), scale = values(scales);
        require(actual.length == expected.length, "result length");
        double eps = Math.scalb(1, f32 ? -23 : -52);
        double tiny = f32 ? Float.MIN_NORMAL : Double.MIN_NORMAL;
        double factor = Double.parseDouble(tolerance.split(":")[1]);
        boolean norm = tolerance.startsWith("norm:");
        double error = 0, divergence = 0;
        double[] x = routeX.equals("-") ? expected : values(routeX);
        for (int i = 0; i < expected.length; i++) {
            if (!Double.isFinite(expected[i])) {
                require(Double.isNaN(expected[i]) ? Double.isNaN(actual[i]) : actual[i] == expected[i], "nonfinite result");
                continue;
            }
            double b = factor * (eps * scale[norm ? 0 : i] + tiny);
            require(Double.isFinite(actual[i]), "finite result");
            double d = Math.abs(actual[i] - expected[i]);
            if (norm) { error = Math.hypot(error, d); divergence = Math.hypot(divergence, expected[i] - x[i]); }
            else {
                require(d <= b, "element bound: " + d + " > " + b);
                require(!Double.isFinite(x[i]) || Math.abs(actual[i] - x[i]) <= b + Math.abs(x[i] - expected[i]), "route X element bound");
            }
        }
        if (norm) {
            double b = factor * (eps * scale[0] + tiny);
            require(error <= b, "norm bound: " + error + " > " + b);
            double dx = 0;
            for (int i = 0; i < expected.length; i++) if (Double.isFinite(expected[i])) dx = Math.hypot(dx, actual[i] - x[i]);
            require(dx <= b + divergence, "route X norm bound");
        }
    }
    private static void replay(boolean f32) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/values" + (f32 ? "_f32" : "") + ".tsv"))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] f = line.split("\t", -1);
            if (!f[2].equals("r")) continue; // The C header exposes real sample inputs only.
            Method m = method(f[0], f32);
            double[] x = values(f[5]), k = values(f[6]);
            int nout = Integer.parseInt(f[7]);
            Object out = array(new double[nout], f32);
            long nscratch = 0;
            try {
                nscratch = f[0].equals("wiener_deconvolve") ? Conv.wienerScratchLen(x.length)
                    : f[0].equals("overlap_save") ? Conv.streamScratchLen(k.length, Long.parseLong(f[4]))
                    : Conv.fftScratchLen(x.length, k.length);
            } catch (ConvException ignored) { /* Invalid fixture input is checked by the function itself. */ }
            Object[] args = new Object[m.getParameterCount()];
            Parameter[] params = m.getParameters();
            for (int i = 0; i < args.length; i++) {
                String p = params[i].getName();
                args[i] = switch (p) {
                    case "x", "y" -> array(x, f32);
                    case "k" -> array(k, f32);
                    case "mode" -> mode(f[3]);
                    case "out" -> out;
                    case "scratch" -> array(new double[Math.toIntExact(2 * nscratch)], f32);
                    case "history" -> array(new double[Math.max(0, k.length - 1)], f32);
                    case "block" -> Long.parseLong(f[4]);
                    case "snr" -> f32 ? (Object)(float)number(f[4]) : number(f[4]);
                    default -> throw new AssertionError("Unexpected parameter " + p);
                };
            }
            try {
                long written = ((Number)call(m, args)).longValue();
                require(f[8].equals("-"), "expected error " + f[8]);
                double[] actual;
                if (out instanceof double[] a) actual = Arrays.copyOf(a, Math.toIntExact(written));
                else {
                    float[] a = (float[])out; actual = new double[Math.toIntExact(written)];
                    for (int i = 0; i < actual.length; i++) actual[i] = a[i];
                }
                bound(actual, f[9], f[10], f[11], f32, f[12]);
            } catch (ConvException e) {
                require(f[8].equals("InvalidInput:" + e.detail().field()) && e.kind() == ConvException.Kind.INVALID_INPUT,
                    "unexpected error " + e);
            } catch (AssertionError e) { throw new AssertionError((f32 ? "f32 " : "f64 ") + f[0] + " " + f[1], e); }
            rows++;
        }
        require(rows > 100, "no replay");
        System.out.println("Java " + (f32 ? "f32" : "f64") + " replay: " + rows + " rows at repository bounds");
    }
    private static void exact() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/exact.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] f = line.split("\t");
            String[] tokens = f[1].split(",");
            for (boolean f32 : new boolean[]{false, true}) {
                Method m = method(f[0], f32);
                Object[] args = new Object[tokens.length];
                Class<?>[] types = m.getParameterTypes();
                for (int i = 0; i < args.length; i++) {
                    String t = tokens[i];
                    long value = switch (t) { case "full", "direct" -> 0; case "same", "fft" -> 1; case "valid", "overlap_add" -> 2; default -> Long.parseUnsignedLong(t); };
                    args[i] = types[i] == int.class ? (Object)(int)value : value;
                }
                try {
                    Number result = (Number)call(m, args);
                    String got = f[0].equals("choose_method") ? new String[]{"direct", "fft", "overlap_add"}[result.intValue()] : Long.toUnsignedString(result.longValue());
                    require(f[2].equals("-") && got.equals(f[3]), line + " got " + got);
                    if (!f[4].equals("-")) require(got.equals(f[4]), "exact route X");
                } catch (ConvException e) {
                    String got = e.kind() == ConvException.Kind.NO_VALUE ? "NoValue" : "InvalidInput:" + e.detail().field();
                    require(f[2].equals(got), line + " got " + e);
                }
                rows++;
            }
        }
        System.out.println("Java exact replay: " + rows + " rows");
    }
    private static void threadsAndErrors() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            var futures = new java.util.ArrayList<java.util.concurrent.Future<?>>();
            for (int thread = 0; thread < 4; thread++) futures.add(pool.submit(() -> {
                for (int i = 0; i < 100; i++) {
                    double[] out = new double[4];
                    Conv.fftconvolve(new double[]{1, 2, 3}, new double[]{1, 1}, 0,
                        new double[(int)Conv.fftScratchLen(3, 2) * 2], out);
                    require(Arrays.equals(out, new double[]{1, 3, 5, 3}), "thread result");
                    double[] untouched = {123};
                    try { Conv.convolve(new double[]{1, 2}, new double[]{1}, 0, untouched); throw new AssertionError("missing error"); }
                    catch (ConvException e) {
                        require(e.kind() == ConvException.Kind.INVALID_INPUT && e.detail().field().equals("out")
                            && !e.detail().reason().isEmpty() && e.position() > 0, "error details");
                        require(untouched[0] == 123, "failed call changed output");
                    }
                }
            }));
            for (var f : futures) f.get();
        }
        System.out.println("Java four-thread and error checks passed");
    }
    /** Runs all checks.
     *
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        coverage(); replay(false); replay(true); exact(); threadsAndErrors();
    }
}
