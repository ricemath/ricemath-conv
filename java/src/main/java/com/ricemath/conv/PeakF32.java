package com.ricemath.conv;

/** One peak found in a curve (single precision); positions and widths in x units, heights in y units.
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
public record PeakF32(long index, float position, float height, float fitHeight, float prominence,
                   long leftBase, long rightBase, float width, float leftX, float rightX) {
    double[] fields() {
        return new double[]{index, position, height, fitHeight, prominence, leftBase, rightBase, width, leftX, rightX};
    }

    static PeakF32 of(double[] f, int i) {
        int o = i * 10;
        return new PeakF32((long) f[o], (float) f[o + 1], (float) f[o + 2], (float) f[o + 3], (float) f[o + 4], (long) f[o + 5], (long) f[o + 6],
            (float) f[o + 7], (float) f[o + 8], (float) f[o + 9]);
    }
}
