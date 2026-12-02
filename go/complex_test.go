package conv

import (
	"math"
	"testing"
)

// Given Rust's arithmetic examples, when evaluated in Go, then the same values result.
func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.5, -2.0), NewComplex(0.5, 4.0)
	for _, tc := range []struct{ got, want Complex[float64] }{
		{a.Add(b), NewComplex(2.0, 2.0)},
		{a.Sub(b), NewComplex(1.0, -6.0)},
		{a.Mul(b), NewComplex(8.75, 5.0)},
		{a.Neg(), NewComplex(-1.5, 2.0)},
		{a.Conj(), NewComplex(1.5, 2.0)},
		{a.Scale(2), NewComplex(3.0, -4.0)},
		{Complex[float64]{}, NewComplex(0.0, 0.0)},
	} {
		if tc.got != tc.want {
			t.Fatalf("got %v, want %v", tc.got, tc.want)
		}
	}
	z := NewComplex(float32(3), float32(-4))
	if math.Float32bits(z.NormSqr()) != math.Float32bits(25) || math.Float32bits(z.Abs()) != math.Float32bits(5) {
		t.Fatal("incorrect float32 norm")
	}
	if !a.IsFinite() || NewComplex(math.NaN(), 0.0).IsFinite() || NewComplex(float32(0), float32(math.Inf(1))).IsFinite() {
		t.Fatal("incorrect finite flags")
	}
}

// Given IEEE edge values, when norms and products run, then rounding and overflow follow Rust.
func TestComplexRoundingAndRange(t *testing.T) {
	z := NewComplex(3e300, -4e300)
	if math.Abs(z.Abs()/5e300-1) > 2*epsilon[float64]() || !math.IsInf(z.NormSqr(), 1) {
		t.Fatal("hypot must avoid square overflow")
	}
	wide := NewComplex(float32(3e30), float32(-4e30))
	if abs(wide.Abs()/float32(5e30)-1) > 2*epsilon[float32]() {
		t.Fatal("float32 hypot must avoid square overflow")
	}
	a := NewComplex(float32(1+math.Ldexp(1, -23)), float32(1))
	b := NewComplex(float32(1-math.Ldexp(1, -23)), float32(1))
	if math.Float32bits(a.Mul(b).Re) != math.Float32bits(0) {
		t.Fatal("complex product rounding changed")
	}
	if math.Float64bits(NewComplex(0.0, 0.0).Conj().Im) != math.Float64bits(math.Copysign(0, -1)) {
		t.Fatal("conjugation lost negative zero")
	}
}

// Given both component widths, when float helpers run, then constants and conversions match Rust.
func TestComplexFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || mantissaDigits[float32]() != 24 || mantissaDigits[float64]() != 53 {
		t.Fatal("wrong component width")
	}
	type named32 float32
	if !is32[named32]() || epsilon[named32]() != named32(math.Ldexp(1, -23)) {
		t.Fatal("named float width not recognized")
	}
	if epsilon[float64]() != math.Ldexp(1, -52) || minPositive[float32]() != float32(math.Ldexp(1, -126)) || minPositive[float64]() != math.Ldexp(1, -1022) {
		t.Fatal("wrong float constants")
	}
	if math.Float32bits(fromF64[float32](0.1)) != math.Float32bits(0.1) || math.Float64bits(fromF64[float64](0.1)) != math.Float64bits(0.1) {
		t.Fatal("wrong conversion")
	}
}

func TestComplexFloatOperations(t *testing.T) {
	if sqrt(float64(4)) != 2 || sqrt(float32(2.25)) != 1.5 || hypot(float64(3), 4) != 5 || abs(float32(-2.5)) != 2.5 || math.Float64bits(abs(math.Copysign(0, -1))) != 0 {
		t.Fatal("wrong elementary operation")
	}
	if isFinite(nan[float32]()) || isFinite(math.Inf(-1)) || !isFinite(float32(0)) {
		t.Fatal("wrong finite classification")
	}
	for _, n := range []int{0, 12345, 1 << 40, (1 << 52) + 3} {
		if indexF64(n) != float64(n) {
			t.Fatal("wrong index conversion")
		}
	}
}
