package conv

import (
	"math/big"
	"math/bits"
)

// exactDirectLimit: a shorter input of at most this length needs no scratch.
const exactDirectLimit = 32

// exactMaxLog is the largest transform length exponent of the exact method.
const exactMaxLog = 23

// Int128 is a signed 128-bit integer: Hi*2^64 + Lo with Hi signed
// (two's complement). It is the output type of ConvolveExact.
type Int128 struct {
	// Hi is the signed high 64 bits.
	Hi int64
	// Lo is the low 64 bits.
	Lo uint64
}

// Big returns the value as a new big.Int.
func (v Int128) Big() *big.Int {
	r := big.NewInt(v.Hi)
	r.Lsh(r, 64)
	return r.Add(r, new(big.Int).SetUint64(v.Lo))
}

func int128Of(b *big.Int) Int128 {
	lo := new(big.Int).And(b, new(big.Int).SetUint64(^uint64(0)))
	hi := new(big.Int).Rsh(b, 64) // arithmetic shift: floor division
	return Int128{Hi: hi.Int64(), Lo: lo.Uint64()}
}

// ExactScratchLen returns the length of the scratch slice of ConvolveExact, in
// uint64 values: 0 when the shorter input has at most 32 taps, else
// 2L + 5(nx+nk-1) with L the power of two not below nx+nk-1.
// Errors: InvalidInputError for nx then nk equal to 0 (names "x", "k");
// NoValueError when a length does not fit or L passes 2^23.
func ExactScratchLen(nx, nk uint) (uint, error) {
	if nx == 0 {
		return 0, invalid("x", "must not be empty")
	}
	if nk == 0 {
		return 0, invalid("k", "must not be empty")
	}
	sumLen, carryLen := bits.Add(nx, nk, 0)
	if carryLen != 0 {
		return 0, tooLarge()
	}
	nout := sumLen - 1
	if min(nx, nk) <= exactDirectLimit {
		return 0, nil
	}
	l, err := pow2(nout)
	if err != nil {
		return 0, err
	}
	if bits.TrailingZeros(l) > exactMaxLog {
		return 0, tooLarge()
	}
	hi, a := bits.Mul(l, 2)
	hi2, b := bits.Mul(nout, 5)
	sum, carry := bits.Add(a, b, 0)
	if hi != 0 || hi2 != 0 || carry != 0 {
		return 0, tooLarge()
	}
	return sum, nil
}

func maxAbs64(v []int64) *big.Int {
	m := new(big.Int)
	for _, a := range v {
		t := big.NewInt(a)
		t.Abs(t)
		if t.Cmp(m) > 0 {
			m = t
		}
	}
	return m
}

// ConvolveExact is the exact full linear convolution of integer samples,
// sum_j k[j] x[t-j], written to out[:n] with n = len(x)+len(k)-1; it returns
// n. The sums are exact in 128-bit integers.
// Errors: InvalidInputError, checked in this order before any work: x or k
// empty; out shorter than n ("out"); the bound min(nx,nk) max|x| max|k|
// passes int128 ("x"); scratch shorter than ExactScratchLen ("scratch");
// NoValueError for a length that does not fit or a transform over 2^23.
// This port sums directly in big integers for every length, so scratch is
// checked but not written.
func ConvolveExact(x, k []int64, out []Int128, scratch []uint64) (uint, error) {
	if err := notEmpty("x", len(x)); err != nil {
		return 0, err
	}
	if err := notEmpty("k", len(k)); err != nil {
		return 0, err
	}
	nout, err := fullLen(uint(len(x)), uint(len(k)))
	if err != nil {
		return 0, err
	}
	err = atLeast("out", len(out), int(nout))
	if err != nil {
		return 0, err
	}
	bound := new(big.Int).Mul(maxAbs64(x), maxAbs64(k))
	bound.Mul(bound, big.NewInt(int64(min(len(x), len(k)))))
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	limit.Sub(limit, big.NewInt(1))
	if bound.Cmp(limit) > 0 {
		return 0, invalid("x", "the result can pass i128")
	}
	need, err := ExactScratchLen(uint(len(x)), uint(len(k)))
	if err != nil {
		return 0, err
	}
	if err := atLeast("scratch", len(scratch), int(need)); err != nil {
		return 0, err
	}
	out = out[:nout]
	nx, nk := len(x), len(k)
	acc, p := new(big.Int), new(big.Int)
	for t := range out {
		acc.SetInt64(0)
		for j := max(0, t-(nx-1)); j <= min(t, nk-1); j++ {
			p.Mul(big.NewInt(k[j]), big.NewInt(x[t-j]))
			acc.Add(acc, p)
		}
		store(out, t, int128Of(acc))
	}
	return nout, nil
}

// store writes v at index i of out when i is in range; the caller loops over
// the indexes of out, so the check always holds.
func store(out []Int128, i int, v Int128) {
	if i >= 0 && i < len(out) {
		out[i] = v
	}
}
