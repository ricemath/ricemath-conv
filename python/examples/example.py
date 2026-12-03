# Copyright (c) 2026 Kevin J. Rice
"""Example of the ricemath_conv package: typical calls and one failed call."""

import sys

import ricemath_conv as rc


def show(label: str, values: memoryview, count: int) -> None:
    """Write a label and the first `count` doubles from a byte buffer in the format %.15g."""
    doubles = values.cast("d")
    sys.stdout.write(label + ":" + "".join(" " + format(v, ".15g") for v in doubles[:count]) + "\n")


def main() -> None:
    """Make the same calls as capi/examples/example.c and write the same lines."""
    x = [1.0, 2.0, 3.0, 4.0]
    k = [0.5, 0.25]
    out = memoryview(bytearray(8 * 8))
    outf = memoryview(bytearray(8 * 4))
    scratch = memoryview(bytearray(128 * 8))

    sys.stdout.write(f"version {rc.__version__}\n")
    n = rc.convolve(x, k, 0, out)
    sys.stdout.write("convolve code 0\n")
    show("convolve", out, n)
    n = rc.fftconvolve(x, k, 0, out, scratch)
    sys.stdout.write("fftconvolve code 0\n")
    show("fftconvolve", out, n)
    n = rc.circular_correlate(x, k, out)
    sys.stdout.write("circular_correlate code 0\n")
    show("circular_correlate", out, n)
    rc.convolve_f32([1.5, 2.5, 3.5], [0.5, 0.125], 0, outf)
    singles = "".join(" " + format(v, ".6g") for v in outf.cast("f")[:4])
    sys.stdout.write("convolve_f32 code 0:" + singles + "\n")
    try:
        rc.output_len(4, 2, 99)
    except rc.ConvError as error:
        sys.stdout.write(f"output_len code {error.status}\n")
        sys.stdout.write(f"kind {error.kind} ({error.kind_name}), position {error.position}\n")
        sys.stdout.write(f"field '{error.name}', reason '{error.reason}'\n")


if __name__ == "__main__":
    main()
