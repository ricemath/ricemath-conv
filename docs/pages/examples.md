# Worked examples

Each example below is a task from daily work, with the numbers and units of the task.

## Smooth a voltage trace with a short average

A sensor logs five readings in volts (V). A three-point kernel with weights 0.25, 0.5 and 0.25 smooths the trace. The result keeps the length of the trace.

```rust
use ricemath_conv::{Mode, convolve, output_len};

fn main() -> Result<(), ricemath_conv::Error> {
    let x = [2.0_f64, 3.0, 9.0, 4.0, 5.0];
    let k = [0.25_f64, 0.5, 0.25];
    let n = output_len(x.len(), k.len(), Mode::Same)?;
    let mut out = [0.0_f64; 5];
    let written = convolve(&x, &k, Mode::Same, &mut out)?;
    assert_eq!(written, n);
    println!("{n} {out:?}");
    Ok(())
}
```

```python
from array import array

import pyrmathconv as rc

x = [2.0, 3.0, 9.0, 4.0, 5.0]
k = [0.25, 0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.SAME)
out = array("d", [0.0] * n)
written = rc.convolve(x, k, rc.Mode.SAME, out)
print(written, list(out[:written]))
```

The program prints:

```text
5 [1.75, 4.25, 6.25, 5.5, 3.5]
```

The spike of 9 V falls to 6.25 V, so a single bad reading has less effect on the trace.

## Find the position of a pulse in an echo

A detector records eight samples. A pulse of three weights (1, 3, 1) is searched in the record with a correlation. The position of the largest output value shows where the pulse matches the record.

```rust
use ricemath_conv::{Mode, correlate, output_len};

fn main() -> Result<(), ricemath_conv::Error> {
    let echo = [0.0_f64, 0.0, 1.0, 3.0, 1.0, 0.0, 0.0, 0.0];
    let pulse = [1.0_f64, 3.0, 1.0];
    let n = output_len(echo.len(), pulse.len(), Mode::Full)?;
    let mut out = [0.0_f64; 10];
    let written = correlate(&echo, &pulse, Mode::Full, &mut out)?;
    assert_eq!(written, n);
    let (peak, value) = out[..n]
        .iter()
        .copied()
        .enumerate()
        .fold((0, f64::MIN), |best, (i, v)| if v > best.1 { (i, v) } else { best });
    println!("{peak} {value:?}");
    Ok(())
}
```

```python
from array import array

import pyrmathconv as rc

echo = [0.0, 0.0, 1.0, 3.0, 1.0, 0.0, 0.0, 0.0]
pulse = [1.0, 3.0, 1.0]
n = rc.output_len(len(echo), len(pulse), rc.Mode.FULL)
out = array("d", [0.0] * n)
written = rc.correlate(echo, pulse, rc.Mode.FULL, out)
peak = max(range(written), key=lambda i: out[i])
print(peak, out[peak])
```

The program prints:

```text
4 11.0
```

The largest value is at output position 4, so the pulse matches the echo best at that place.

## Filter a long record of 1000 samples

A logger stores 1000 samples. A five-point average with weights of 0.2 filters the record. The overlap-add method and the direct sum give the same values. The largest difference is about 1e-15, so the two results agree to rounding error.

```rust
use ricemath_conv::{Complex, Mode, convolve, oa_scratch_len, oaconvolve};

fn main() -> Result<(), ricemath_conv::Error> {
    let x: Vec<f64> = (0..1000_u32).map(|i| f64::from(i % 7)).collect();
    let k = [0.2_f64; 5];
    let n = x.len() + k.len() - 1;
    let mut fast = vec![0.0_f64; n];
    let mut slow = vec![0.0_f64; n];
    let mut scratch = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
    let a = oaconvolve(&x, &k, Mode::Full, &mut fast, &mut scratch)?;
    let b = convolve(&x, &k, Mode::Full, &mut slow)?;
    let worst = fast
        .iter()
        .zip(&slow)
        .map(|(p, q)| (p - q).abs())
        .fold(0.0_f64, f64::max);
    println!("{a} {b} {worst:.1e}");
    Ok(())
}
```

```python
from array import array

import pyrmathconv as rc

x = [float(i % 7) for i in range(1000)]
k = [0.2] * 5
n = len(x) + len(k) - 1
fast = array("d", [0.0] * n)
slow = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.oa_scratch_len(len(x), len(k))))
a = rc.oaconvolve(x, k, rc.Mode.FULL, fast, scratch)
b = rc.convolve(x, k, rc.Mode.FULL, slow)
worst = max(abs(p - q) for p, q in zip(fast, slow))
print(a, b, f"{worst:.1e}")
```

The program prints:

```text
1004 1004 1.3e-15
```

Both methods give the same 1004 outputs, so the faster method can replace the direct sum for long records.

## Count the outputs of a valid filter

A record has ten samples. A four-tap moving average needs all four taps inside the record. The valid mode keeps only the outputs where the whole kernel lies inside the record.

```rust
use ricemath_conv::{Mode, output_len};

fn main() -> Result<(), ricemath_conv::Error> {
    let record = [0.0_f64; 10];
    let taps = [0.25_f64; 4];
    let n = output_len(record.len(), taps.len(), Mode::Valid)?;
    println!("{n}");
    Ok(())
}
```

```python
import pyrmathconv as rc

record = [0.0] * 10
taps = [0.25] * 4
n = rc.output_len(len(record), len(taps), rc.Mode.VALID)
print(n)
```

The program prints:

```text
7
```

The filter gives seven values, so the result has seven points for each record of ten samples.
