package conv

// Sample describes a real or complex sample with component type T and result
// type S. Methods use IEEE arithmetic without validation or returned errors.
// Real[T] and Complex[T] implement it; units follow the method formulas.
type Sample[T Float, S any] interface {
	// Conj returns the conjugate, with unchanged units.
	Conj() S
	// ToComplex returns the complex value, with unchanged units.
	ToComplex() Complex[T]
	// FromComplex returns a sample, discarding Im for real samples; units are unchanged.
	FromComplex(Complex[T]) S
	// Scale multiplies the sample and its unit by a real factor.
	Scale(T) S
	// Modulus returns the absolute value in sample units.
	Modulus() T
	// IsFinite reports whether all parts are finite; the result is unitless.
	IsFinite() bool
}

// Real wraps a real floating-point sample so it can implement Sample. Its zero
// value is zero; Value has the signal's unit. No value is rejected.
type Real[T Float] struct {
	// Value is the real sample in the signal's unit.
	Value T
}

// Conj returns the real sample unchanged, in the same unit, without errors.
func (r Real[T]) Conj() Real[T] { return r }

// ToComplex returns Value + 0i in the same unit, without errors.
func (r Real[T]) ToComplex() Complex[T] { return NewComplex(r.Value, T(0)) }

// FromComplex returns c.Re in c's unit, discarding c.Im, without errors.
func (r Real[T]) FromComplex(c Complex[T]) Real[T] { return Real[T]{Value: c.Re} }

// Scale returns Value*s in product units, without errors.
func (r Real[T]) Scale(s T) Real[T] { return Real[T]{Value: r.Value * s} }

// Modulus returns |Value| in sample units, without errors.
func (r Real[T]) Modulus() T { return abs(r.Value) }

// IsFinite reports whether Value is finite; it is unitless and returns no errors.
func (r Real[T]) IsFinite() bool { return isFinite(r.Value) }

// ToComplex returns z unchanged, in the same unit, without errors.
func (z Complex[T]) ToComplex() Complex[T] { return z }

// FromComplex returns c unchanged, in c's unit, without errors.
func (z Complex[T]) FromComplex(c Complex[T]) Complex[T] { return c }

// Modulus returns |z| in sample units, avoiding square overflow, without errors.
func (z Complex[T]) Modulus() T { return z.Abs() }

func allFinite[S interface{ IsFinite() bool }](v []S) bool {
	for _, s := range v {
		if !s.IsFinite() {
			return false
		}
	}
	return true
}
