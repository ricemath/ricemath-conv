package conv

import "math/bits"

// Mode is the part of the full output that a function returns. The full output
// has nx+nk-1 samples for signal length nx and kernel length nk. Lengths are uint.
type Mode int

// The modes of Mode.
const (
	// ModeFull returns all nx+nk-1 outputs.
	ModeFull Mode = iota
	// ModeSame returns nx outputs: full outputs (nk-1)/2 onward (integer division).
	ModeSame
	// ModeValid returns the nx-nk+1 outputs where the kernel lies inside the
	// signal: full outputs nk-1 onward. It needs nk <= nx.
	ModeValid
)

// String returns the fixture text of the mode: "full", "same" or "valid".
func (m Mode) String() string {
	switch m {
	case ModeFull:
		return "full"
	case ModeSame:
		return "same"
	case ModeValid:
		return "valid"
	}
	return "unknown"
}

// Method is a method of linear convolution.
type Method int

// The methods of Method.
const (
	// MethodDirect uses the direct sums.
	MethodDirect Method = iota
	// MethodFft uses one complex FFT of length FftLen.
	MethodFft
	// MethodOverlapAdd uses overlap-add with FFT length OaBlockLen.
	MethodOverlapAdd
)

// String returns the fixture text of the method: "direct", "fft" or "overlap_add".
func (m Method) String() string {
	switch m {
	case MethodDirect:
		return "direct"
	case MethodFft:
		return "fft"
	case MethodOverlapAdd:
		return "overlap_add"
	}
	return "unknown"
}

func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func tooLarge() error { return &NoValueError{Reason: "a length does not fit in uint"} }

// window returns (start, length): the outputs of mode are full outputs start..start+length.
func window(nx, nk uint, mode Mode) (start, length uint, err error) {
	if nx == 0 {
		return 0, 0, invalid("nx", "must not be 0")
	}
	if nk == 0 {
		return 0, 0, invalid("nk", "must not be 0")
	}
	switch mode {
	case ModeSame:
		return (nk - 1) / 2, nx, nil
	case ModeValid:
		if nk > nx {
			return 0, 0, invalid("nk", "mode valid needs nk <= nx")
		}
		return nk - 1, nx - nk + 1, nil
	case ModeFull:
	}
	full, err := fullLen(nx, nk)
	return 0, full, err
}

// fullLen returns nx+nk-1 (both at least 1), or an error when it overflows uint.
func fullLen(nx, nk uint) (uint, error) {
	sum, carry := bits.Add(nx, nk-1, 0)
	if carry != 0 {
		return 0, tooLarge()
	}
	return sum, nil
}

// pow2 returns the smallest power of two >= n (n at least 1), or an error on overflow.
func pow2(n uint) (uint, error) {
	if n <= 1 {
		return 1, nil
	}
	shift := bits.Len(n - 1)
	if shift >= bits.UintSize {
		return 0, tooLarge()
	}
	return 1 << shift, nil
}

// scratchOf returns 2n + n/2: two buffers of n and n/2 twiddle factors.
func scratchOf(n uint) (uint, error) {
	hi, twice := bits.Mul(n, 2)
	sum, carry := bits.Add(twice, n/2, 0)
	if hi != 0 || carry != 0 {
		return 0, tooLarge()
	}
	return sum, nil
}

// OutputLen returns the number of outputs of mode for signal length nx and
// kernel length nk, in samples: nx+nk-1 (full), nx (same), nx-nk+1 (valid).
// Errors: InvalidInputError for nx or nk equal to 0, or nk for ModeValid with
// nk > nx; NoValueError when nx+nk-1 does not fit in uint.
func OutputLen(nx, nk uint, mode Mode) (uint, error) {
	_, n, err := window(nx, nk, mode)
	return n, err
}

// FftLen returns the FFT length L of MethodFft, in samples: the smallest power
// of two >= nx+nk-1. Errors: InvalidInputError for nx or nk equal to 0;
// NoValueError when L does not fit in uint.
func FftLen(nx, nk uint) (uint, error) {
	_, full, err := window(nx, nk, ModeFull)
	if err != nil {
		return 0, err
	}
	return pow2(full)
}

// FftScratchLen returns the scratch length of the FFT convolution, in complex
// values: 2L + L/2 with L = FftLen(nx, nk). Errors: those of FftLen, and
// NoValueError when the result does not fit in uint.
func FftScratchLen(nx, nk uint) (uint, error) {
	l, err := FftLen(nx, nk)
	if err != nil {
		return 0, err
	}
	return scratchOf(l)
}

// oaTarget returns the smallest power of two >= 8 nk, and false when 8 nk or
// that power does not fit in uint.
func oaTarget(nk uint) (uint, bool) {
	hi, eight := bits.Mul(nk, 8)
	if hi != 0 {
		return 0, false
	}
	p, err := pow2(eight)
	return p, err == nil
}

// OaBlockLen returns the FFT length N of MethodOverlapAdd, in samples:
// min(L, P) with L = FftLen(nx, nk) and P the smallest power of two >= 8 nk
// (L when 8 nk or P does not fit in uint). Errors: those of FftLen.
func OaBlockLen(nx, nk uint) (uint, error) {
	l, err := FftLen(nx, nk)
	if err != nil {
		return 0, err
	}
	if p, ok := oaTarget(nk); ok {
		return min(l, p), nil
	}
	return l, nil
}

// OaScratchLen returns the scratch length of overlap-add, in complex values:
// 2N + N/2 with N = OaBlockLen(nx, nk). Errors: those of FftLen, and
// NoValueError when the result does not fit in uint.
func OaScratchLen(nx, nk uint) (uint, error) {
	n, err := OaBlockLen(nx, nk)
	if err != nil {
		return 0, err
	}
	return scratchOf(n)
}

// StreamScratchLen returns the scratch length of the streaming overlap-save
// object, in complex values: 2N + N/2 with N the smallest power of two >=
// block+nk-1. Errors: InvalidInputError for nk or block equal to 0 (checked in
// this order); NoValueError when a length does not fit in uint.
func StreamScratchLen(nk, block uint) (uint, error) {
	if nk == 0 {
		return 0, invalid("nk", "must not be 0")
	}
	if block == 0 {
		return 0, invalid("block", "must not be 0")
	}
	full, err := fullLen(block, nk)
	if err != nil {
		return 0, err
	}
	n, err := pow2(full)
	if err != nil {
		return 0, err
	}
	return scratchOf(n)
}

// WienerScratchLen returns the scratch length of Wiener deconvolution for an
// observed signal of ny samples, in complex values: 2ny + ny/2. Errors:
// InvalidInputError for ny equal to 0 or not a power of two; NoValueError when
// the result does not fit in uint.
func WienerScratchLen(ny uint) (uint, error) {
	if ny == 0 || ny&(ny-1) != 0 {
		return 0, invalid("ny", "must be a power of two")
	}
	return scratchOf(ny)
}
