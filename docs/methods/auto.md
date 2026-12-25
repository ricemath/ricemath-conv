# Methods of the `auto` module

What each function calculates and how the code does it. The sources are in `docs/bibliography/`.

## convolve_auto

**What it calculates.** Linear convolution with the method of the cost model.

**Equation.** m = choose_method(nx, nk, complex, all inputs finite); the result of `convolve`, `fftconvolve` or `oaconvolve` for m.

**Steps in the code.** Check the inputs, find out whether every sample is finite, ask `choose_method`, call the chosen function. The output equals the chosen function bit for bit.

**Range and errors.** As `fftconvolve` (the scratch holds `fft_scratch_len` for every choice, also when the choice is direct).

**Source or derivation.** Algorithm; it only dispatches. It is incomplete because the FFT paths it calls are in the gap list.

## correlate_auto

**What it calculates.** Linear correlation with the method of the cost model.

**Equation.** As `convolve_auto` with the correlation functions.

**Steps in the code.** As `convolve_auto`.

**Range and errors.** As `convolve_auto`.

**Source or derivation.** Algorithm; same state as `convolve_auto`.

## convolve_batch

**What it calculates.** Convolve several signals joined in one slice, each with the same kernel.

**Equation.** Each signal of length lens[i] gives its own `convolve_auto` result.

**Steps in the code.** See `convolve_auto`, once per signal.

**Range and errors.** Errors in the order: empty x; empty or zero `lens` whose sum differs from x.len(); empty k; k longer than a signal for valid; short out; short scratch.

**Source or derivation.** Same-as `convolve_auto`.

## correlate_batch

**What it calculates.** The correlation form of `convolve_batch`.

**Equation.** See `convolve_batch`.

**Steps in the code.** See `correlate_auto`.

**Range and errors.** As `convolve_batch`.

**Source or derivation.** Same-as `correlate_auto`.

## convolve_axis

**What it calculates.** Convolve along one axis of a row-major array.

**Equation.** Each line along the axis is convolved by `convolve_auto`.

**Steps in the code.** See `convolve_auto` per line.

**Range and errors.** See the rustdoc of the function.

**Source or derivation.** Same-as `convolve_auto`.

## correlate_axis

**What it calculates.** The correlation form of `convolve_axis`.

**Equation.** See `convolve_axis`.

**Steps in the code.** See `correlate_auto` per line.

**Range and errors.** See the rustdoc of the function.

**Source or derivation.** Same-as `correlate_auto`.
