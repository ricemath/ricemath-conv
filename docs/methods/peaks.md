# Methods of the `peaks` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## find_peaks_work_len

**What it calculates.** The work length of `find_peaks` for n points.

**Equation.** 2 n.

**Steps in the code.** Checked arithmetic.

**Range and errors.** `NoValue` on overflow.

**Source or derivation.** Definition (the range rule says work >= 2 n).

## find_peaks

**What it calculates.** Peaks of a sampled curve with position, height, prominence, bases, width and area.

**Equation.** Peak: a sample or flat top with a lower sample on each side. Position: vertex of the parabola through three samples. Prominence: height minus the higher of the two lowest values reached before a higher sample. Width: distance between the two linear crossings of the level height - f prominence.

**Steps in the code.** Scan for maxima, filter by height, prominence, distance and width, fill the Peak records.

**Range and errors.** x finite and strictly increasing; y of the length of x; width_fraction in (0, 1]; work at least 2 n.

**Source or derivation.** Algorithm derived from the definitions; the full derivation is not written, so the function stays in the gap list.

## peak_area

**What it calculates.** Trapezoid area under the piecewise-linear curve between lo and hi.

**Equation.** integral of the linear interpolant of y over [lo, hi].

**Steps in the code.** Sum of trapezoids with the end cells cut by linear interpolation.

**Range and errors.** lo >= x[0], hi <= last x, lo < hi.

**Source or derivation.** Definition of the trapezoid rule.

## peak_area_baseline

**What it calculates.** Trapezoid area minus the chord between the curve values at lo and hi.

**Equation.** area - (hi - lo)(y(lo) + y(hi)) / 2.

**Steps in the code.** `peak_area` then the chord.

**Range and errors.** As `peak_area`.

**Source or derivation.** Definition.

## peak_area_u

**What it calculates.** Area and its standard deviation for given std of y.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `peak_area` plus a variance sum.

**Range and errors.** std slices of length 1 or n, finite, not negative.

**Source or derivation.** Not derived here; the function stays in the gap list.

## peak_area_baseline_u

**What it calculates.** Baseline-corrected area and its standard deviation.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `peak_area_baseline` plus a variance sum.

**Range and errors.** As `peak_area_u`.

**Source or derivation.** Not derived here; the function stays in the gap list.

## peak_resolution

**What it calculates.** Resolution of two peaks.

**Equation.** |xb - xa| / mean width.

**Steps in the code.** One expression.

**Range and errors.** Widths above 0.

**Source or derivation.** Definition.

## peak_resolution_u

**What it calculates.** Resolution with its standard deviation.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `peak_resolution` plus propagation.

**Range and errors.** As `peak_resolution`.

**Source or derivation.** Not derived here; the function stays in the gap list.

## noise_std

**What it calculates.** Standard deviation of a noise segment.

**Equation.** The sample standard deviation sqrt(sum (y_i - mean)^2 / (n - 1)).

**Steps in the code.** Mean, then the sum of squared differences, divide by n - 1, square root.

**Range and errors.** `InvalidInput` naming `y` when it has fewer than 2 samples or a non-finite sample.

**Source or derivation.** Definition of the sample standard deviation.

## peak_snr

**What it calculates.** Signal-to-noise ratio of a peak.

**Equation.** prominence / noise.

**Steps in the code.** One division.

**Range and errors.** noise finite and above 0.

**Source or derivation.** Definition.

## peak_snr_u

**What it calculates.** Signal-to-noise ratio with its standard deviation.

**Equation.** See the rustdoc of the function.

**Steps in the code.** As `peak_snr` plus propagation.

**Range and errors.** As `peak_snr`.

**Source or derivation.** Not derived here; the function stays in the gap list.
