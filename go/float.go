// This file holds the float wrappers matching the Rust Float trait.
// abs and finite classification are exact; fromF64 rounds to nearest, ties to even.
// sqrt is correctly rounded for float64; float32 is computed in float64 then rounded.
// hypot uses Go's algorithm rather than libm (also in float64 for float32).
// These wrappers target agreement with Rust within the fixture tolerances, not
// identical libm bits for every input. Constants match the Rust Float trait.

package conv

import "math"

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

func minPositive[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-126)
	}
	return fromF64[T](0x1p-1022)
}

func mantissaDigits[T Float]() int {
	if is32[T]() {
		return 24
	}
	return 53
}

func fromF64[T Float](v float64) T { return T(v) }
func nan[T Float]() T              { return T(math.NaN()) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func indexF64(j int) float64       { return float64(j) }
