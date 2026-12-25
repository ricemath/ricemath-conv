# Methods of the `lcurve` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## tikhonov_lcurve

**What it calculates.** Tikhonov deconvolution with lambda at the corner of the L-curve.

**Equation.** X = conj(K) Y / (|K|^2 + lambda); rho^2 = sum |Y|^2 (lambda/(|K|^2+lambda))^2; eta^2 = sum |Y|^2 |K|^2/(|K|^2+lambda)^2; lambda at the largest curvature of (ln rho, ln eta).

**Steps in the code.** A grid in t = ln lambda, the curvature at each point, a parabola through the best point to refine it, then the filter.

**Range and errors.** y a power of two in length; k not empty; no corner is an error named y.

**Source or derivation.** Algorithm (L-curve rule). The textbook is in the register with `read: none`.

## tikhonov_lcurve_u

**What it calculates.** Output uncertainty of `tikhonov_lcurve` for the fixed lambda.

**Equation.** See the spec of the function: variance propagated through the linear filter at the chosen lambda.

**Steps in the code.** The same lambda search, then the propagation.

**Range and errors.** As `tikhonov_lcurve`.

**Source or derivation.** Algorithm; the propagation is not written out here, so the function stays in the gap list.
