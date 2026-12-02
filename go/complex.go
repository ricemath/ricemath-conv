package conv

// Complex is Re + i Im, with both parts in the sample's unit. It accepts IEEE
// nonfinite values without errors; its zero value is the complex zero.
type Complex[T Float] struct {
	// Re is the real component, in the sample's unit.
	Re T
	// Im is the imaginary component, in the sample's unit.
	Im T
}

// NewComplex returns re + i im in the parts' unit, without validation or errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// Conj returns Re - i Im, preserving units, without errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// Scale returns (Re*s, Im*s), multiplying units by s's unit, without errors.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(z.Re*s, z.Im*s) }

// NormSqr returns Re² + Im² in squared sample units. Overflow yields infinity;
// no error is returned. Explicit conversions prevent fused multiply-add.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im) in sample units, avoiding square overflow, without errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// IsFinite reports whether Re and Im are finite, in that order. It is unitless
// and returns false for NaN or infinity, without errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Add returns componentwise z + w in the same unit, without errors.
func (z Complex[T]) Add(w Complex[T]) Complex[T] { return NewComplex(z.Re+w.Re, z.Im+w.Im) }

// Sub returns componentwise z - w in the same unit, without errors.
func (z Complex[T]) Sub(w Complex[T]) Complex[T] { return NewComplex(z.Re-w.Re, z.Im-w.Im) }

// Mul returns (ac-bd, ad+bc), with product units, without errors or fusion.
func (z Complex[T]) Mul(w Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*w.Re)-T(z.Im*w.Im), T(z.Re*w.Im)+T(z.Im*w.Re))
}

// Neg returns (-Re, -Im) in the same unit, without errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }
