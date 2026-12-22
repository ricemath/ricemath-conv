package com.ricemath.conv;

/** Basic executable example and error contract. */
public final class Smoke {
    private Smoke() {}
    /** Runs the checks.
     * @param args unused */
    public static void main(String[] args) {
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
        System.out.println("Java smoke passed");
    }
}
