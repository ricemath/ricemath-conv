package conv

import (
	"math"
	"testing"
)

// Given real samples, when Sample methods run, then conjugation is identity and conversion drops Im.
func TestSampleRealSamples(t *testing.T) {
	testRealSamples[float32](t)
	testRealSamples[float64](t)
}

func testRealSamples[T Float](t *testing.T) {
	t.Helper()
	var s Sample[T, Real[T]] = Real[T]{Value: 2.5}
	if s.Conj().Value != 2.5 || s.ToComplex() != NewComplex(T(2.5), T(0)) || s.FromComplex(NewComplex(T(1), T(9))).Value != 1 {
		t.Fatal("wrong real conversion")
	}
	if (Real[T]{Value: 3}).Scale(0.5).Value != 1.5 || (Real[T]{Value: -3}).Modulus() != 3 || (Real[T]{Value: nan[T]()}).IsFinite() {
		t.Fatal("wrong real operations")
	}
	if (Real[T]{}).Value != 0 || !allFinite([]Real[T]{{Value: 1}}) || allFinite([]Real[T]{{Value: T(math.Inf(1))}}) || !allFinite([]Real[T]{}) {
		t.Fatal("wrong real zero or finite check")
	}
}

// Given complex samples, when Sample methods run, then the full complex value is preserved.
func TestSampleComplexSamples(t *testing.T) {
	testComplexSamples[float32](t)
	testComplexSamples[float64](t)
}

func testComplexSamples[T Float](t *testing.T) {
	t.Helper()
	z := NewComplex(T(3), T(-4))
	var s Sample[T, Complex[T]] = z
	if s.Conj() != NewComplex(T(3), T(4)) || s.ToComplex() != z || s.FromComplex(z) != z || s.Scale(2) != NewComplex(T(6), T(-8)) || s.Modulus() != 5 {
		t.Fatal("wrong complex sample operations")
	}
	if !allFinite([]Complex[T]{z, z}) || NewComplex(nan[T](), nan[T]()).IsFinite() {
		t.Fatal("wrong complex finite check")
	}
}
