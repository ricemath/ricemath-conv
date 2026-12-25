# Methods of the `complex` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## Complex accessors

**What it calculates.** `Complex::new`, `conj`, `scale`, `norm_sqr`, `abs` and `is_finite` of the complex type.

**Equation.** new(re, im) = re + i im; conj = re - i im; scale(s) = (s re, s im); norm_sqr = re^2 + im^2; abs = hypot(re, im); is_finite = both parts finite.

**Steps in the code.** Plain IEEE arithmetic in a fixed order; `abs` goes through the `hypot` of the `Float` trait.

**Range and errors.** No error; `abs` and `norm_sqr` can overflow to infinity.

**Source or derivation.** Definition of complex arithmetic.
