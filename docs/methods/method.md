# Methods of the `method` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## method_cost

**What it calculates.** The stated cost, in weighted operations, of a method for a size.

**Equation.** direct d nx nk (d = 2 real, 8 complex); fft 30 (L/2) log2 L + 6 L; overlap-add (1 + 2 b) 10 (N/2) log2 N + 6 b N with b = ceil(nx / (N - nk + 1)).

**Steps in the code.** Saturating u64 arithmetic in one private function; `method_cost` returns that value as usize, and a cost beyond usize is usize::MAX. `choose_method` compares the u64 costs, so its choice does not depend on the width of usize. In WebAssembly (32-bit usize) the largest cost that `method_cost` can show is 4294967295.

**Range and errors.** nx, nk >= 1; a method whose length is NoValue gives the error.

**Source or derivation.** Definition: the weights are a stated model of this crate, not a measurement.

## choose_method

**What it calculates.** The method of least stated cost.

**Equation.** argmin of method_cost over direct, fft, overlap_add; ties go to the first in that order; direct when an input is not finite.

**Steps in the code.** Compute the three costs, skip a method whose length is NoValue, take the least.

**Range and errors.** As `method_cost`.

**Source or derivation.** Definition: a deterministic rule of this crate.
