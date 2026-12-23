# Copyright (c) 2026 Kevin J. Rice
"""Print a complex convolution and its component, amplitude and phase uncertainties."""

from array import array

import pyrmathconv as conv

out = array("d", [0.0, 0.0])
result = conv.convolve(
    [2 + 3j],
    [4 + 5j],
    conv.Mode.FULL,
    memoryview(out),
    std_dev={"real": 0.1, "imag": 0.2},
)
assert isinstance(result, tuple)
count, uncertainty = result
assert isinstance(uncertainty, conv.ComplexUncertainty)
value = complex(*out)
amplitude, phase = uncertainty.amplitude_phase([value])
print("count", count, "value", value)
print("component uncertainties", uncertainty.real[0], uncertainty.imag[0])
print("amplitude uncertainty", amplitude[0], "phase uncertainty (rad)", phase[0])
