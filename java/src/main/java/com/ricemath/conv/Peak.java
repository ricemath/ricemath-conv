package com.ricemath.conv;

/** One peak found in a curve (double precision); positions and widths in x units, heights in y units.
 * @param index sample index of the peak
 * @param position fitted position
 * @param height sample height
 * @param fitHeight height of the fitted top
 * @param prominence height above the higher base
 * @param leftBase index of the left base
 * @param rightBase index of the right base
 * @param width width at the chosen height fraction
 * @param leftX left edge of the width
 * @param rightX right edge of the width
 */
public record Peak(long index, double position, double height, double fitHeight, double prominence,
                   long leftBase, long rightBase, double width, double leftX, double rightX) {
    double[] fields() {
        return new double[]{index, position, height, fitHeight, prominence, leftBase, rightBase, width, leftX, rightX};
    }

    static Peak of(double[] f, int i) {
        int o = i * 10;
        return new Peak((long) f[o], f[o + 1], f[o + 2], f[o + 3], f[o + 4], (long) f[o + 5], (long) f[o + 6],
            f[o + 7], f[o + 8], f[o + 9]);
    }
}
