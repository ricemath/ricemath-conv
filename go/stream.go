package conv

// OverlapSave filters history ++ input by FFT, retaining len(k)-1 input
// samples. Outputs have units of input times kernel. Use NewOverlapSave;
// construction and methods return InvalidInputError or NoValueError as documented.
type OverlapSave[T Float, S Sample[T, S]] struct {
	nk                      int
	block                   uint
	spectrum, work, twiddle []Complex[T]
	history                 []S
}

// NewOverlapSave prepares FFT(k) for N=nextpow2(block+len(k)-1), in samples.
// It borrows scratch (2N+N/2 complex values), zeros history (len(k)-1 samples),
// and produces outputs in input times kernel units. Errors in order:
// InvalidInputError for empty k, zero block, short scratch, wrong history;
// NoValueError when the FFT or scratch length overflows uint.
func NewOverlapSave[T Float, S Sample[T, S]](k []S, block uint, scratch []Complex[T], history []S) (*OverlapSave[T, S], error) {
	if err := notEmpty("k", len(k)); err != nil {
		return nil, err
	}
	if block == 0 {
		return nil, invalid("block", "must not be 0")
	}
	full, err := fullLen(block, uint(len(k)))
	if err != nil {
		return nil, err
	}
	n, err := pow2(full)
	if err != nil {
		return nil, err
	}
	need, err := scratchOf(n)
	if err != nil {
		return nil, err
	}
	if uint(len(scratch)) < need {
		return nil, invalid("scratch", "too short")
	}
	spectrum, work, w, err := splitScratch(scratch, int(n))
	if err != nil {
		return nil, err
	}
	if len(history) != len(k)-1 {
		return nil, invalid("history", "the length must be nk - 1")
	}
	clear(history)
	load[T](spectrum, k, false)
	if err = fft(spectrum, w, false); err != nil {
		return nil, err
	}
	return &OverlapSave[T, S]{nk: len(k), block: block, spectrum: spectrum, work: work, twiddle: w, history: history}, nil
}

func (s *OverlapSave[T, S]) transform(input, output []S) error {
	clear(s.work)
	for i, v := range s.history {
		s.work[i] = v.ToComplex()
	}
	for i, v := range input {
		s.work[len(s.history)+i] = v.ToComplex()
	}
	if err := fft(s.work, s.twiddle, false); err != nil {
		return err
	}
	for i := range s.work {
		s.work[i] = s.work[i].Mul(s.spectrum[i])
	}
	if err := fft(s.work, s.twiddle, true); err != nil {
		return err
	}
	inv := fromF64[T](1.0 / indexF64(len(s.work)))
	var zero S
	for i := range min(len(output), len(s.work)-len(s.history)) {
		output[i] = zero.FromComplex(s.work[len(s.history)+i].Scale(inv))
	}
	return nil
}

func (s *OverlapSave[T, S]) shift(m int, tail []S) {
	t := min(m, len(s.history))
	copy(s.history, s.history[t:])
	end := s.history[len(s.history)-t:]
	if tail == nil {
		clear(end)
	} else {
		copy(end, tail[len(tail)-t:])
	}
}

// Process filters history ++ input by FFT multiplication and inverse scaling
// by 1/N; returns len(input) samples in input times kernel units.
// InvalidInputError checks input empty or longer than block, then short output.
// Nonfinite samples are not checked and propagate through their FFT window.
func (s *OverlapSave[T, S]) Process(input, output []S) (uint, error) {
	if err := notEmpty("input", len(input)); err != nil {
		return 0, err
	}
	if uint(len(input)) > s.block {
		return 0, invalid("input", "longer than block")
	}
	if err := atLeast("output", len(output), len(input)); err != nil {
		return 0, err
	}
	if err := s.transform(input, output); err != nil {
		return 0, err
	}
	s.shift(len(input), input)
	return uint(len(input)), nil
}

// Flush feeds len(k)-1 zeros in blocks, writing the convolution tail in input
// times kernel units, returning its length in samples and resetting history.
// InvalidInputError names output when shorter than len(k)-1.
func (s *OverlapSave[T, S]) Flush(output []S) (uint, error) {
	total := s.nk - 1
	if err := atLeast("output", len(output), total); err != nil {
		return 0, err
	}
	for at := 0; at < total; {
		b := int(min(s.block, uint(total-at)))
		// transform reads the zero-padded work after the history when input is nil.
		if err := s.transform(nil, output[at:at+b]); err != nil {
			return 0, err
		}
		s.shift(b, nil)
		at += b
	}
	clear(s.history)
	return uint(total), nil
}

// ComputeOverlapSave writes sum_j k[j]*x[t-j] for nx+nk-1 samples by blocks;
// units are input times kernel. scratch needs StreamScratchLen complex values,
// history exactly len(k)-1 samples. No nonfinite check is performed.
// Errors in order: InvalidInputError for x, k, block, scratch, history, out;
// NoValueError when a length overflows uint.
func ComputeOverlapSave[T Float, S Sample[T, S]](x, k []S, block uint, out []S, scratch []Complex[T], history []S) (uint, error) {
	if err := notEmpty("x", len(x)); err != nil {
		return 0, err
	}
	s, err := NewOverlapSave(k, block, scratch, history)
	if err != nil {
		return 0, err
	}
	total, err := fullLen(uint(len(x)), uint(len(k)))
	if err != nil {
		return 0, err
	}
	if uint(len(out)) < total {
		return 0, invalid("out", "too short")
	}
	for at := 0; at < len(x); {
		m := int(min(block, uint(len(x)-at)))
		if _, err = s.Process(x[at:at+m], out[at:at+m]); err != nil {
			return 0, err
		}
		at += m
	}
	if _, err = s.Flush(out[len(x):]); err != nil {
		return 0, err
	}
	return total, nil
}

// DirectFir computes sum_j k[j]*x[t-j] in ascending kernel order, with
// newest-first caller history and zero latency. Units are input times kernel.
// Use NewDirectFir; methods report InvalidInputError for invalid buffers.
type DirectFir[T Float, S Sample[T, S]] struct {
	k, history []S
	seen       int
}

func checkFirHistory[S any](k, history []S) error {
	if err := notEmpty("k", len(k)); err != nil {
		return err
	}
	if len(history) != len(k)-1 {
		return invalid("history", "the length must be nk - 1")
	}
	return nil
}

// NewDirectFir borrows k and zeros len(k)-1 history samples for
// y[t]=sum_j k[j]*x[t-j], in input times kernel units.
// InvalidInputError checks empty k, then wrong history length.
func NewDirectFir[T Float, S Sample[T, S]](k, history []S) (*DirectFir[T, S], error) {
	if err := checkFirHistory(k, history); err != nil {
		return nil, err
	}
	clear(history)
	return &DirectFir[T, S]{k: k, history: history}, nil
}

// Process writes and returns len(input) samples of sum_j k[j]*x[t-j], in
// input times kernel units, summing ascending j and skipping absent samples.
// InvalidInputError checks empty input, then short output; errors change no state.
func (s *DirectFir[T, S]) Process(input, output []S) (uint, error) {
	if err := notEmpty("input", len(input)); err != nil {
		return 0, err
	}
	if err := atLeast("output", len(output), len(input)); err != nil {
		return 0, err
	}
	var zero S
	for i, x := range input {
		sum := NewComplex(T(0), T(0)).Add(term[T](s.k[0], x, false))
		for j, h := range s.history[:s.seen] {
			sum = sum.Add(term[T](s.k[j+1], h, false))
		}
		output[i] = zero.FromComplex(sum)
		if len(s.history) > 0 {
			copy(s.history[1:], s.history)
			s.history[0] = x
		}
		s.seen = min(s.seen+1, len(s.history))
	}
	return uint(len(input)), nil
}

// Flush writes and returns len(k)-1 tail samples, summing ascending kernel
// indices over available history, then resets. Units are input times kernel.
// InvalidInputError names output when too short, without changing state or buffers.
func (s *DirectFir[T, S]) Flush(output []S) (uint, error) {
	n := len(s.history)
	if err := atLeast("output", len(output), n); err != nil {
		return 0, err
	}
	var zero S
	for q := range n {
		sum := NewComplex(T(0), T(0))
		for j := q + 1; j < len(s.k) && j-q-1 < s.seen; j++ {
			sum = sum.Add(term[T](s.k[j], s.history[j-q-1], false))
		}
		output[q] = zero.FromComplex(sum)
	}
	clear(s.history)
	s.seen = 0
	return uint(n), nil
}

// ComputeDirectFir writes and returns nx+nk-1 samples of sum_j k[j]*x[t-j],
// bit-identical to Convolve, in input times kernel units. It resets history.
// InvalidInputError checks empty x, empty k, wrong history length, then short out;
// NoValueError means length overflow. Errors leave all buffers unchanged.
func ComputeDirectFir[T Float, S Sample[T, S]](x, k, out, history []S) (uint, error) {
	if err := notEmpty("x", len(x)); err != nil {
		return 0, err
	}
	if err := checkFirHistory(k, history); err != nil {
		return 0, err
	}
	n, err := fullLen(uint(len(x)), uint(len(k)))
	if err != nil {
		return 0, err
	}
	if uint(len(out)) < n {
		return 0, invalid("out", "too short")
	}
	fir, err := NewDirectFir[T](k, history)
	if err != nil {
		return 0, err
	}
	if _, err = fir.Process(x, out[:len(x)]); err != nil {
		return 0, err
	}
	if _, err = fir.Flush(out[len(x):]); err != nil {
		return 0, err
	}
	return n, nil
}
