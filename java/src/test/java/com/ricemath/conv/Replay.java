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
                "stream_scratch_len", "wiener_scratch_len", "output_len", "choose_method", "method_cost", "u_work_len", "u3_work_len", "output_len_3d",
                "upfirdn_len", "resample_poly_len", "kaiser_filter_len", "savgol_coeffs_work_len",
                "savgol_filter_work_len", "baseline_asls_work_len", "find_peaks_work_len").contains(name))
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
            // the forms of this language come with its own task
            if ((symbol.endsWith("_ratio") || symbol.endsWith("_i64"))
                    && header.contains(symbol.replaceFirst("_(ratio|i64)$", "") + "(")) continue;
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
    private static String[][] dataRows(String file, String function) throws Exception {
        return Files.readAllLines(Path.of("tests/data/" + file)).stream()
            .filter(l -> !l.startsWith("#")).map(l -> l.split("\t", -1))
            .filter(c -> c[0].equals(function)).toArray(String[][]::new);
    }
    private static double[] cells(String s) { return s.isEmpty() ? new double[0] : values(s); }
    private static double param(String[] r, int i) { return number(r[2 + i]); }
    /** Given the reference rows, when the Java methods run, then they match within the Rust tolerance (1e-12). */
    private static void baselinePeaks() throws Exception {
        int rows = 0;
        for (String[] r : dataRows("baseline.tsv", "baseline_two_ranges")) {
            double[] x = cells(r[6]), y = cells(r[7]), want = cells(r[8]);
            double[] b = new double[x.length], c = new double[x.length];
            long n = Conv.baselineTwoRanges(x, y, new double[]{param(r, 0), param(r, 1)},
                new double[]{param(r, 2), param(r, 3)}, b, c);
            require(n == x.length, "baseline count");
            for (int i = 0; i < want.length; i++) require(Math.abs(b[i] - want[i]) <= 1e-12, "two ranges " + r[1]);
            rows++;
        }
        for (String[] r : dataRows("peaks.tsv", "find_peaks")) {
            if (r[1].equals("gauss")) continue;
            double[] x = cells(r[6]), y = cells(r[7]), want = cells(r[8]);
            double[] limits = new double[5];
            Arrays.fill(limits, Double.NaN);
            limits[0] = param(r, 3); limits[1] = param(r, 1); limits[2] = param(r, 2); limits[4] = param(r, 0);
            for (int i = 0; i < 5; i++) if (!Double.isFinite(limits[i])) limits[i] = Double.NaN;
            Peak[] peaks = new Peak[x.length];
            long n = Conv.findPeaks(x, y, limits, peaks, new long[8 * x.length + 8]);
            require(n * 10 == want.length, "peak count " + r[1]);
            for (int i = 0; i < n; i++)
                require(peaks[i].index() == (long) want[i * 10] && Math.abs(peaks[i].height() - want[i * 10 + 2]) <= 1e-12, "peak " + r[1]);
            if (n > 0) {
                require(Conv.peakSnr(peaks[0], 2.0) > 0, "snr");
                require(Double.isFinite(Conv.peakArea(x, y, x[0], x[x.length - 1])), "area");
            }
            rows++;
        }
        require(rows > 0, "no baseline or peak rows");
        double[] ax = {0, 1, 2, 3};
        try {
            Conv.baselinePolynomial(ax, ax, 9, 0, new double[4], new double[4]);
            throw new AssertionError("degree 9 accepted");
        } catch (ConvException e) {
            require(e.getMessage() != null && e.getMessage().contains("degree"), "bad degree: " + e.getMessage());
        }
        double[] ex = {0, 1, 2, 3, 4, 5, 6, 7, 8}, ey = {1, 1, 1, 5, 9, 5, 1, 1, 1};
        Peak[] found = new Peak[8];
        long count = Conv.findPeaks(ex, ey, new double[]{3, Double.NaN, Double.NaN, Double.NaN, 0.5}, found,
            new long[(int) Conv.findPeaksWorkLen(9)]);
        String shown = count + " " + found[0].index() + " " + found[0].height() + "\n" + Conv.peakAreaBaseline(ex, ey, 2, 6);
        require(Files.readString(Path.of("java/README.md")).contains("```text\n" + shown + "\n```"), "README example output");
        System.out.println("Java baseline and peaks: " + rows + " rows");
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
    private static void expanded() throws Exception {
        double[] x = {1, -2, 3}, k = {2, -0.5}, sd = {0.1, 0.2, 0.3}, sk = {0.05};
        for (String name : new String[]{"convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate", "circular_convolve", "circular_correlate"}) {
            for (boolean single : new boolean[]{false, true}) {
                Method uncertain = method(name + "_u", single), plain = method(name, single);
                int n = name.startsWith("circular") ? 3 : 4;
                Object output = array(new double[n], single), deviation = array(new double[n], single);
                Object[] args = new Object[uncertain.getParameterCount()];
                for (int i = 0; i < args.length; i++) args[i] = switch (uncertain.getParameters()[i].getName()) {
                    case "x" -> array(x, single); case "k" -> array(k, single);
                    case "stdDev" -> array(sd, single); case "stdDevK" -> array(sk, single);
                    case "mode" -> 0; case "out" -> output; case "outStd" -> deviation;
                    default -> array(new double[64], single);
                };
                require(((Number)call(uncertain, args)).intValue() == n, name);
                Object expected = array(new double[n], single);
                Object[] ordinary = new Object[plain.getParameterCount()];
                for (int i = 0; i < ordinary.length; i++) ordinary[i] = switch (plain.getParameters()[i].getName()) {
                    case "x" -> array(x, single); case "k" -> array(k, single);
                    case "mode" -> 0; case "out" -> expected; default -> array(new double[64], single);
                };
                call(plain, ordinary);
                require(single ? Arrays.equals((float[])output, (float[])expected) : Arrays.equals((double[])output, (double[])expected), name + " value bits");
                for (int t = 0; t < n; t++) {
                    double variance = 0;
                    for (int j = 0; j < k.length; j++) {
                        int index = name.startsWith("circular") ? Math.floorMod(t + (name.endsWith("correlate") ? j : -j), x.length) : t - j;
                        int tap = name.endsWith("correlate") && !name.startsWith("circular") ? k.length - 1 - j : j;
                        if (index >= 0 && index < x.length) variance += Math.pow(sd[index] * k[tap], 2) + Math.pow(x[index] * sk[0], 2) + Math.pow(sd[index] * sk[0], 2);
                    }
                    double u = single ? ((float[])deviation)[t] : ((double[])deviation)[t];
                    require(Math.abs(u * u - variance) < (single ? 1e-6 : 1e-13), name + " direct variance");
                }
                int sdIndex = -1;
                for (int i = 0; i < args.length; i++) if (uncertain.getParameters()[i].getName().equals("stdDev")) sdIndex = i;
                for (double[] invalid : new double[][]{{-1}, {Double.NaN}, {Double.POSITIVE_INFINITY}, {}, {0, 0}}) {
                    args[sdIndex] = array(invalid, single);
                    try { call(uncertain, args); throw new AssertionError("accepted invalid std_dev"); }
                    catch (ConvException e) { require(e.detail().field().equals("std_dev"), name + " error field"); }
                }
                args[sdIndex] = array(new double[]{0}, single);
                for (int i = 0; i < args.length; i++) if (uncertain.getParameters()[i].getName().equals("stdDevK")) args[i] = array(new double[]{0}, single);
                call(uncertain, args);
                for (int i = 0; i < n; i++) require((single ? ((float[])deviation)[i] : ((double[])deviation)[i]) == 0, "zero uncertainty");
            }
        }
        for (int n : new int[]{2, 33}) {
            long[] a = new long[n], b = new long[n]; Arrays.fill(a, Long.MIN_VALUE / 16); Arrays.fill(b, 17);
            long[] low = new long[2 * n - 1], high = new long[low.length];
            require(Conv.convolveExact(a, b, new long[(int)Conv.exactScratchLen(n, n)], low, high) == low.length, "integer count");
            for (int i = 0; i < low.length; i++) {
                var got = java.math.BigInteger.valueOf(high[i]).shiftLeft(64).add(new java.math.BigInteger(Long.toUnsignedString(low[i])));
                var want = java.math.BigInteger.valueOf(a[0]).multiply(java.math.BigInteger.valueOf(17L * Math.min(i + 1, low.length - i)));
                require(got.equals(want), "wide integer result");
            }
        }
        double[] out = new double[6];
        require(Conv.convolve3d(new double[]{1, -2, 3, 0.5}, new long[]{1, 2, 2}, new double[]{0.25, -0.5}, new long[]{1, 1, 2}, 0, out) == 6, "volume count");
        System.out.println("Java expanded: uncertainty bits, direct variances, invalid inputs, zero uncertainty, wide integers and volume passed");
    }
    /** Runs all checks.
     *
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        coverage(); baselinePeaks(); replay(false); replay(true); exact(); threadsAndErrors(); expanded();
    }
}
