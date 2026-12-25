# Methods of the `baseline` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## baseline_two_ranges

**What it calculates.** A line fitted to two x ranges, subtracted from the curve.

**Equation.** Least-squares line through the points that lie in the two ranges.

**Steps in the code.** Select the points, fit, write baseline and corrected curve.

**Range and errors.** Finite x and y of equal length; ranges finite with low <= high and at least 2 different x in them.

**Source or derivation.** Derived from the least-squares definition; the full normal-equation derivation is not written, so the function stays in the gap list.

## baseline_polynomial

**What it calculates.** A least-squares polynomial baseline, optionally clipped.

**Equation.** Polynomial of degree p in the Chebyshev basis; with clips > 0 each pass sets y' = min(y, b) and refits.

**Steps in the code.** Scale x to [-1, 1], fit, clip, refit `clips` times.

**Range and errors.** degree <= 8 and < x.len(); x needs at least degree + 1 distinct values.

**Source or derivation.** Derived from the definition; fitted result not derived in full, so the function stays in the gap list.

## baseline_asls_work_len

**What it calculates.** The work length of `baseline_asls` for n points.

**Equation.** A fixed multiple of n set by the banded solver layout.

**Steps in the code.** Checked arithmetic.

**Range and errors.** `NoValue` on overflow.

**Source or derivation.** Definition of this crate's buffer layout.

## baseline_asls

**What it calculates.** Penalized least-squares baseline with asymmetric weights.

**Equation.** (W + lambda D^T D) z = W y with the second-difference matrix D; w = p where y > z and 1 - p elsewhere.

**Steps in the code.** Banded LDL^T solve, update weights, repeat until max|dz| <= tol max|y| or max_iter.

**Range and errors.** lambda finite and positive; p in (0, 1); max_iter >= 1; tol finite and not negative; at least 3 points; no convergence gives `NoValue`.

**Source or derivation.** Algorithm derived from the definition; not derived in full, so the function stays in the gap list.

## baseline_blank

**What it calculates.** Subtract a scaled blank measurement from a curve.

**Equation.** b = scale * blank; corrected = y - b.

**Steps in the code.** One pass.

**Range and errors.** Slices of equal length; finite values.

**Source or derivation.** Definition.

## baseline_blank_u

**What it calculates.** Variance of the blank-corrected curve.

**Equation.** var = std_y^2 + scale^2 std_blank^2.

**Steps in the code.** One pass.

**Range and errors.** std slices of length 1 or y.len(), finite and not negative.

**Source or derivation.** Derivation: corrected = y - scale blank is linear in two independent inputs, so the variances add with the squared coefficient 1 for y and scale^2 for blank. The independence is an assumption of the function.
