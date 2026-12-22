package com.ricemath.conv;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.Arrays;

/** Compares the newer header functions with a separately compiled C caller. */
public final class Additional {
    private Additional() {}
    private static Object samples(double[] values, boolean f32) {
        if (!f32) return values.clone();
        float[] a = new float[values.length];
        for (int i = 0; i < a.length; i++) a[i] = (float)values[i];
        return a;
    }
    /** Runs the C-reference comparisons.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        Process process = new ProcessBuilder("target/java/reference").redirectError(ProcessBuilder.Redirect.INHERIT).start();
        String reference = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (process.waitFor() != 0) throw new AssertionError("C reference failed");
        int count = 0;
        for (String row : reference.lines().toList()) {
            String[] fields = row.split("\t");
            boolean f32 = fields[0].endsWith("_f32");
            String name = fields[0].replace("_f32", "");
            String[] parts = name.split("_");
            StringBuilder b = new StringBuilder(parts[0]);
            for (int i = 1; i < parts.length; i++) b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
            Method method = Arrays.stream(Conv.class.getMethods()).filter(m -> m.getName().equals(b.toString())
                && Arrays.asList(m.getParameterTypes()).contains(f32 ? float[].class : double[].class)).findFirst().orElseThrow();
            Object out = samples(new double[4], f32);
            Object[] params = new Object[method.getParameterCount()];
            for (int i = 0; i < params.length; i++) {
                String p = method.getParameters()[i].getName();
                params[i] = switch (p) {
                    case "x", "y" -> samples(new double[]{1, 2, 3, 4}, f32);
                    case "k" -> samples(new double[]{1}, f32);
                    case "out" -> out;
                    case "scratch" -> samples(new double[name.equals("richardson_lucy") ? 16 : 128], f32);
                    case "lane" -> samples(new double[16], f32);
                    case "history" -> samples(new double[0], f32);
                    case "nsr" -> samples(new double[]{1, 1, 1, 1}, f32);
                    case "shape", "lens" -> new long[]{2, 2};
                    case "rows" -> 2L;
                    case "k_rows" -> 1L;
                    case "axis" -> 0L;
                    case "iterations" -> 2L;
                    case "mode" -> 0;
                    case "lambda" -> f32 ? (Object)0.5f : 0.5;
                    default -> throw new AssertionError(p);
                };
            }
            Number result;
            try { result = (Number)method.invoke(null, params); }
            catch (InvocationTargetException e) { throw new AssertionError(name, e.getCause()); }
            int written = name.equals("tikhonov_gcv") ? 1 : result.intValue();
            if (written != fields.length - 1) throw new AssertionError(name + " length");
            for (int i = 0; i < written; i++) {
                double got = name.equals("tikhonov_gcv") ? result.doubleValue() : out instanceof double[] a ? a[i] : ((float[])out)[i];
                if (Double.doubleToLongBits(got) != Double.doubleToLongBits(Double.parseDouble(fields[i + 1])))
                    throw new AssertionError(fields[0] + " value " + i);
            }
            count++;
        }
        if (count != 20) throw new AssertionError("missing C rows");
        System.out.println("Java additional C-reference replay: " + count + " equal-bit rows");
    }
}
