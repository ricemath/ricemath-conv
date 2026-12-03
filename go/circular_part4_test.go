package conv

// Tests of part 4: circular, direct and fftconv. Ports of tests/circular.rs,
// tests/circular_2d.rs, tests/direct.rs, tests/fftconv.rs and the unit tests of
// src/direct.rs, src/fft.rs and src/fftconv.rs.

import (
	"errors"
	"math"
	"math/bits"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conv-rust/go/internal/fixture"
)

type rf = Real[float64]

func reals(v ...float64) []rf {
	out := make([]rf, len(v))
	for i, a := range v {
		out[i] = rf{Value: a}
	}
	return out
}

func values(r []rf) []float64 {
	out := make([]float64, len(r))
	for i, a := range r {
		out[i] = a.Value
	}
	return out
}

func bitsOf(v []float64) []uint64 {
	out := make([]uint64, len(v))
	for i, a := range v {
		out[i] = math.Float64bits(a)
	}
	return out
}

func sameBits(t *testing.T, got, want []float64) {
	t.Helper()
	g, w := bitsOf(got), bitsOf(want)
	if len(g) != len(w) {
		t.Fatalf("length %d, want %d", len(g), len(w))
	}
	for i := range g {
		if g[i] != w[i] {
			t.Fatalf("index %d: got %v, want %v", i, got[i], want[i])
		}
	}
}

func nameOf(t *testing.T, err error) string {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) {
		t.Fatalf("not an InvalidInputError: %v", err)
	}
	return e.Name
}

func sum(v []float64) float64 {
	s := 0.0
	for _, a := range v {
		s += a
	}
	return s
}

// adapters from the three signatures to the replay case.
type linearFn[T Float, S Sample[T, S]] func(x, k []S, m Mode, out []S) (uint, error)

func plain[T Float, S Sample[T, S]](f func(x, k, out []S) (uint, error)) linearFn[T, S] {
	return func(x, k []S, _ Mode, out []S) (uint, error) { return f(x, k, out) }
}

func withScratch[T Float, S Sample[T, S]](f func(x, k []S, m Mode, out []S, s []Complex[T]) (uint, error)) linearFn[T, S] {
	return func(x, k []S, m Mode, out []S) (uint, error) {
		n := must(FftScratchLen(uint(max(len(x), 1)), uint(max(len(k), 1))))
		return f(x, k, m, out, make([]Complex[T], n))
	}
}

func asCase[T Float, S Sample[T, S]](f linearFn[T, S]) func(Case[S]) ([]S, error) {
	return func(c Case[S]) ([]S, error) {
		out := make([]S, c.Out)
		n, err := f(c.X, c.K, c.Mode, out)
		if err != nil {
			return nil, err
		}
		return out[:n], nil
	}
}

// allNanXr reports whether the route X values of a row are non-finite at every
// finite oracle output. In the Rust helper the NaN differences vanish in the
// maximum (f64::max ignores NaN), so such a row passes route X trivially; the
// Go norm helper of part 2 propagates NaN, so the row is replayed without xr.
func allNanXr(r *floatRow) bool {
	o, xr := pairsOf(r.o, r.kind == "c"), pairsOf(r.xr, r.kind == "c")
	for i := range o {
		if fin(o[i]) && i < len(xr) && fin(xr[i]) {
			return false
		}
	}
	return true
}

func replayLinear[T Float](t *testing.T, name string, want [3]int, fr linearFn[T, Real[T]], fc linearFn[T, Complex[T]]) {
	t.Helper()
	all, trivial := rows[T](), 0
	for i := range all {
		if r := &all[i]; r.function == name && r.hasXr && allNanXr(r) {
			r.hasXr, r.xr = false, nil
			trivial++
		}
	}
	rep := replayRows[T](t, name, all, asCase(fr), asCase(fc))
	rep.XRows += trivial
	t.Logf("%s %s: %+v", fileOf[T](), name, rep)
	if got := [3]int{rep.Rows, rep.ErrorRows, rep.XRows}; got != want {
		t.Errorf("%s %s: counts %v, want %v", fileOf[T](), name, got, want)
	}
}

func circ[T Float](f func(x, k, out []Real[T]) (uint, error), g func(x, k, out []Complex[T]) (uint, error)) (realFn linearFn[T, Real[T]], complexFn linearFn[T, Complex[T]]) {
	return plain[T](f), plain[T](g)
}

func TestCircularConvolveReplaysItsRows(t *testing.T) {
	f, g := circ(CircularConvolve[float64, Real[float64]], CircularConvolve[float64, Complex[float64]])
	replayLinear(t, "circular_convolve", [3]int{19, 4, 12}, f, g)
	f2, g2 := circ(CircularConvolve[float32, Real[float32]], CircularConvolve[float32, Complex[float32]])
	replayLinear(t, "circular_convolve", [3]int{19, 4, 13}, f2, g2)
}

func TestCircularCorrelateReplaysItsRows(t *testing.T) {
	f, g := circ(CircularCorrelate[float64, Real[float64]], CircularCorrelate[float64, Complex[float64]])
	replayLinear(t, "circular_correlate", [3]int{19, 4, 12}, f, g)
	f2, g2 := circ(CircularCorrelate[float32, Real[float32]], CircularCorrelate[float32, Complex[float32]])
	replayLinear(t, "circular_correlate", [3]int{19, 4, 13}, f2, g2)
}

var (
	cx = []float64{0.25, -1.5, 2.0, 0.75, -3.0, 1.25, 0.5, 4.0}
	ck = []float64{1.5, -0.25, 0.125}
)

func circFns() map[bool]func(x, k, out []rf) (uint, error) {
	return map[bool]func(x, k, out []rf) (uint, error){
		false: CircularConvolve[float64, rf],
		true:  CircularCorrelate[float64, rf],
	}
}

func runCirc(t *testing.T, correlate bool, x, k []float64) []float64 {
	t.Helper()
	out := make([]rf, len(x))
	if n, err := circFns()[correlate](reals(x...), reals(k...), out); err != nil || n != uint(len(x)) {
		t.Fatalf("n %d, err %v", n, err)
	}
	return values(out)
}

func TestCircularDeltaKernelIsTheIdentityAndShift(t *testing.T) {
	for _, correlate := range []bool{false, true} {
		sameBits(t, runCirc(t, correlate, cx, []float64{1}), cx)
		shifted := append(append([]float64{}, cx[7:]...), cx[:7]...)
		if correlate {
			shifted = append(append([]float64{}, cx[1:]...), cx[0])
		}
		sameBits(t, runCirc(t, correlate, cx, []float64{0, 1}), shifted)
	}
}

func TestCircularConvolveEqualLengthCommutes(t *testing.T) {
	k := []float64{1.0, 0.5, -0.25, 2.0, 0.125, -1.0, 0.75, 1.5}
	sameBits(t, runCirc(t, false, cx, k), runCirc(t, false, k, cx))
}

func TestCircularConvolveLinearOutputFoldedModuloNEqualsCircular(t *testing.T) {
	for _, x := range [][]float64{cx, {0.1, -0.7, 1.2, 3.4, -2.1, 0.9, 1.1, -0.3}} {
		linear := make([]rf, 10)
		if n, err := Convolve[float64](reals(x...), reals(ck...), ModeFull, linear); n != 10 || err != nil {
			t.Fatal(n, err)
		}
		folded := make([]float64, 8)
		for i, v := range values(linear) {
			folded[i%8] += v
		}
		for i, c := range runCirc(t, false, x, ck) {
			if math.Abs(c-folded[i]) > 1e-12 {
				t.Errorf("index %d: %v vs %v", i, c, folded[i])
			}
		}
	}
}

func TestCircularSumOfOutputsIsTheProductOfSums(t *testing.T) {
	for _, correlate := range []bool{false, true} {
		got := sum(runCirc(t, correlate, cx, ck))
		if math.Abs(got-sum(cx)*sum(ck)) > 1e-12 {
			t.Errorf("correlate %v: %v", correlate, got)
		}
	}
}

func TestCircularCorrelateUsesTheCircularConjugateKernel(t *testing.T) {
	x := make([]Complex[float64], 8)
	for i, a := range cx {
		x[i] = NewComplex(a, 0.5-a)
	}
	k := []Complex[float64]{NewComplex(0.5, 0.25), NewComplex(-1.0, 0.5), NewComplex(0.25, -0.5)}
	reversed := make([]Complex[float64], 8)
	reversed[0] = k[0].Conj()
	for j := 1; j < len(k); j++ {
		reversed[8-j] = k[j].Conj()
	}
	a, b := make([]Complex[float64], 8), make([]Complex[float64], 8)
	if _, err := CircularCorrelate[float64](x, k, a); err != nil {
		t.Fatal(err)
	}
	if _, err := CircularConvolve[float64](x, reversed, b); err != nil {
		t.Fatal(err)
	}
	for i := range a {
		if math.Float64bits(a[i].Re) != math.Float64bits(b[i].Re) || math.Float64bits(a[i].Im) != math.Float64bits(b[i].Im) {
			t.Errorf("index %d: %v vs %v", i, a[i], b[i])
		}
	}
}

func TestCircularConvolveNanStaysLocalAcrossTheWrap(t *testing.T) {
	for index := range cx {
		for _, correlate := range []bool{false, true} {
			x := append([]float64{}, cx...)
			x[index] = math.NaN()
			count := 0
			for tt, v := range runCirc(t, correlate, x, ck) {
				uses := false
				for j := range ck {
					uses = uses || (correlate && (tt+j)%8 == index) || (!correlate && (tt+8-j)%8 == index)
				}
				if math.IsNaN(v) != uses {
					t.Errorf("output %d, input %d", tt, index)
				}
				if math.IsNaN(v) {
					count++
				}
			}
			if count != len(ck) {
				t.Errorf("input %d: %d NaN outputs", index, count)
			}
		}
	}
}

func TestCircularConvolveInputRulesInOrderLeaveOutputUntouched(t *testing.T) {
	for correlate, f := range circFns() {
		out := reals(7, 7, 7, 7, 7, 7, 7, 7, 7)
		x, k := reals(cx...), reals(ck...)
		for _, c := range []struct {
			x, k []rf
			n    int
			name string
		}{{nil, nil, 0, "x"}, {x, nil, 0, "k"}, {k, x, 0, "k"}, {x, k, 7, "out"}} {
			if _, err := f(c.x, c.k, out[:c.n]); nameOf(t, err) != c.name {
				t.Errorf("correlate %v: %v", correlate, err)
			}
		}
		sameBits(t, values(out), []float64{7, 7, 7, 7, 7, 7, 7, 7, 7})
		if n, err := f(x, k, out); n != 8 || err != nil || out[8].Value != 7 {
			t.Errorf("n %d, err %v, tail %v", n, err, out[8])
		}
		single := reals(0)
		if n, err := f(reals(2), reals(0.5), single); n != 1 || err != nil || single[0].Value != 1 {
			t.Errorf("single: %d %v %v", n, err, single)
		}
	}
}

func numbers(s string) []float64 {
	if s == "empty" || s == "-" {
		return nil
	}
	return list(s)
}

func nextPow2(n int) int { return 1 << bits.Len(uint(n-1)) }

// replay2d replays one row of circular_2d.tsv; it returns 1 when the row has route X.
func replay2d[T Float, S Sample[T, S]](t *testing.T, f []string, cplx bool) int {
	t.Helper()
	x, k := samplesOf[T, S](numbers(f[5]), cplx), samplesOf[T, S](numbers(f[6]), cplx)
	var zero S
	sentinel := zero.FromComplex(NewComplex(T(1), T(0)))
	n := int(usizeOf(f[7]))
	out := make([]S, n+1)
	for i := range out {
		out[i] = sentinel
	}
	call := CircularConvolve2d[T, S]
	if f[0] == "circular_correlate_2d" {
		call = CircularCorrelate2d[T, S]
	}
	got, err := call(x, int(usizeOf(f[3])), k, int(usizeOf(f[4])), out[:n])
	if f[8] != "-" {
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != f[8] {
			t.Errorf("%v: expected %s, got %v", f[:3], f[8], err)
		}
		for _, v := range out {
			if v.ToComplex() != sentinel.ToComplex() {
				t.Errorf("%v: output written on error", f[:3])
			}
		}
		return 0
	}
	if err != nil || got != uint(len(x)) {
		t.Fatalf("%v: %d, %v", f[:3], got, err)
	}
	if out[len(x)].ToComplex() != sentinel.ToComplex() {
		t.Errorf("%v: tail written", f[:3])
	}
	o, scale, xr := pairsOf(numbers(f[9]), cplx), numbers(f[10]), pairsOf(numbers(f[11]), cplx)
	factor := float64(nextPow2(2 * (len(k) + 2)))
	for i, v := range out[:len(x)] {
		c := v.ToComplex()
		y := [2]float64{float64(c.Re), float64(c.Im)}
		b := factor * (float64(epsilon[T]())*scale[i] + float64(minPositive[T]()))
		if norm([][2]float64{diff(y, o[i])}) > b {
			t.Errorf("%v, output %d: %v", f[:3], i, y)
		}
		if len(xr) > 0 && norm([][2]float64{diff(y, xr[i])}) > b+norm([][2]float64{diff(xr[i], o[i])}) {
			t.Errorf("%v, output %d: route X %v", f[:3], i, y)
		}
	}
	if len(xr) > 0 {
		return 1
	}
	return 0
}

func TestCircularConvolve2dReferenceRows(t *testing.T) {
	for _, small := range []bool{false, true} {
		name := "circular_2d.tsv"
		if small {
			name = "circular_2d_f32.tsv"
		}
		tab := must(fixture.Read(filepath.Join("..", "tests", "data", name)))
		// The file has no column line: its first data row is read as one.
		all := append([][]string{tab.Columns}, tab.Rows...)
		counts := [3]int{}
		for _, f := range all {
			if len(f) != 12 {
				t.Fatalf("%s: %d fields", name, len(f))
			}
			cplx := f[2] == "c"
			switch {
			case !small && !cplx:
				counts[2] += replay2d[float64, Real[float64]](t, f, false)
			case !small:
				counts[2] += replay2d[float64, Complex[float64]](t, f, true)
			case !cplx:
				counts[2] += replay2d[float32, Real[float32]](t, f, false)
			default:
				counts[2] += replay2d[float32, Complex[float32]](t, f, true)
			}
			counts[0]++
			if f[8] != "-" {
				counts[1]++
			}
		}
		t.Logf("%s: rows %d, error rows %d, route X rows %d", name, counts[0], counts[1], counts[2])
		if counts[0] != len(all) || counts[1] != 14 || counts[2] < 16 || counts[0] < 33 {
			t.Errorf("%s: counts %v", name, counts)
		}
	}
}

func TestCircularConvolve2dOneRowShiftSumAndNanLocality(t *testing.T) {
	x := reals(0.25, -1.5, 2.0, 0.75, -3.0, 1.25)
	k := reals(0.3, -0.2, 0.7, 0.5)
	type op struct {
		f2     func(x []rf, rows int, k []rf, kRows int, out []rf) (uint, error)
		f1     func(x, k, out []rf) (uint, error)
		dr, dc int
	}
	for _, o := range []op{
		{CircularConvolve2d[float64, rf], CircularConvolve[float64, rf], 1, 2},
		{CircularCorrelate2d[float64, rf], CircularCorrelate[float64, rf], 1, 1},
	} {
		for _, c := range []struct {
			r, kr int
			name  string
		}{{3, 1, "rows"}, {1, 3, "k_rows"}} {
			_, err := o.f2(reals(1, 1, 1, 1), c.r, reals(1, 1), c.kr, nil)
			if nameOf(t, err) != c.name {
				t.Errorf("%s: %v", c.name, err)
			}
		}
		y, z := make([]rf, 6), make([]rf, 6)
		if n, err := o.f2(x, 1, k, 1, y); n != 6 || err != nil {
			t.Fatal(n, err)
		}
		if n, err := o.f1(x, k, z); n != 6 || err != nil {
			t.Fatal(n, err)
		}
		sameBits(t, values(y), values(z))
		if _, err := o.f2(x, 2, reals(0, 0, 0, 1), 2, y); err != nil {
			t.Fatal(err)
		}
		for i, v := range y {
			source := ((i/3+o.dr)%2)*3 + (i%3+o.dc)%3
			if math.Float64bits(v.Value) != math.Float64bits(x[source].Value) {
				t.Errorf("shift %d: %v", i, v)
			}
		}
		if _, err := o.f2(x, 2, k, 2, y); err != nil {
			t.Fatal(err)
		}
		scale := 0.0
		for _, a := range x {
			for _, b := range k {
				scale += math.Abs(a.Value) * math.Abs(b.Value)
			}
		}
		if math.Abs(sum(values(y))-sum(values(x))*sum(values(k))) > 16*0x1p-52*scale {
			t.Errorf("sum %v", sum(values(y)))
		}
		bad := append([]rf{{Value: math.NaN()}}, x[1:]...)
		if _, err := o.f2(bad, 2, k, 2, y); err != nil {
			t.Fatal(err)
		}
		for i, v := range y {
			if !isFinite(v.Value) != (i%3 == 0 || i%3 == 3-o.dc) {
				t.Errorf("locality %d: %v", i, v)
			}
		}
	}
}

func TestConvolveReplaysItsRows(t *testing.T) {
	replayLinear(t, "convolve", [3]int{82, 5, 77}, Convolve[float64, Real[float64]], Convolve[float64, Complex[float64]])
	replayLinear(t, "convolve", [3]int{82, 5, 77}, Convolve[float32, Real[float32]], Convolve[float32, Complex[float32]])
}

func TestCorrelateReplaysItsRows(t *testing.T) {
	replayLinear(t, "correlate", [3]int{78, 5, 73}, Correlate[float64, Real[float64]], Correlate[float64, Complex[float64]])
	replayLinear(t, "correlate", [3]int{78, 5, 73}, Correlate[float32, Real[float32]], Correlate[float32, Complex[float32]])
}

var (
	dx = []float64{0.5, -1.25, 2.0, 0.75, -3.5, 1.0, 0.25}
	dk = []float64{1.5, -0.5, 0.125}
)

func full(t *testing.T, x, k []float64) []float64 {
	t.Helper()
	out := make([]rf, len(x)+len(k)-1)
	if _, err := Convolve[float64](reals(x...), reals(k...), ModeFull, out); err != nil {
		t.Fatal(err)
	}
	return values(out)
}

func TestConvolveDeltaKernelIsTheIdentityAndShift(t *testing.T) {
	sameBits(t, full(t, dx, []float64{1}), dx)
	shifted := full(t, dx, []float64{0, 0, 1})
	sameBits(t, shifted[2:], dx)
	sameBits(t, shifted[:2], []float64{0, 0})
}

func TestConvolveCommutesAndIsLinear(t *testing.T) {
	sameBits(t, full(t, dx, dk), full(t, dk, dx))
	x2, total := make([]float64, len(dx)), make([]float64, len(dx))
	for i, v := range dx {
		x2[i] = 2*v + 0.5
		total[i] = v + x2[i]
	}
	a, b := full(t, x2, dk), full(t, dx, dk)
	rhs := make([]float64, len(a))
	for i := range a {
		rhs[i] = b[i] + a[i]
	}
	sameBits(t, full(t, total, dk), rhs)
}

func TestConvolveSumOfOutputsIsTheProductOfSums(t *testing.T) {
	if math.Abs(sum(full(t, dx, dk))-sum(dx)*sum(dk)) > 1e-15*64 {
		t.Error("sums differ")
	}
}

func TestCorrelateIsConvolveWithTheReversedConjugateKernel(t *testing.T) {
	x, k := make([]Complex[float64], len(dx)), make([]Complex[float64], len(dk))
	for i, a := range dx {
		x[i] = NewComplex(a, 0.5-a)
	}
	kr := make([]Complex[float64], len(dk))
	for i, a := range dk {
		k[i] = NewComplex(a, a*0.25)
		kr[len(dk)-1-i] = k[i].Conj()
	}
	for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
		a, b := make([]Complex[float64], 9), make([]Complex[float64], 9)
		n, err := Correlate[float64](x, k, mode, a)
		m, err2 := Convolve[float64](x, kr, mode, b)
		if err != nil || err2 != nil || n != m {
			t.Fatal(n, m, err, err2)
		}
		for i := range a {
			if a[i] != b[i] {
				t.Errorf("%v index %d: %v vs %v", mode, i, a[i], b[i])
			}
		}
	}
}

func TestConvolveNanStaysLocal(t *testing.T) {
	x := append([]float64{}, dx...)
	x[3] = math.NaN()
	for i, v := range full(t, x, dk) {
		if math.IsNaN(v) != (i >= 3 && i < 6) {
			t.Errorf("output %d", i)
		}
	}
}

func TestConvolveInputRulesInOrder(t *testing.T) {
	out := make([]rf, 9)
	x, k := reals(dx...), reals(dk...)
	_, e1 := Convolve[float64](nil, nil, ModeFull, out)
	_, e2 := Convolve[float64](x, nil, ModeFull, out)
	_, e3 := Correlate[float64](k, x, ModeValid, out)
	_, e4 := Convolve[float64](x, k, ModeFull, out[:8])
	for i, c := range []struct {
		err  error
		name string
	}{{e1, "x"}, {e2, "k"}, {e3, "k"}, {e4, "out"}} {
		if nameOf(t, c.err) != c.name {
			t.Errorf("case %d: %v", i, c.err)
		}
	}
	if n, err := Convolve[float64](x, k, ModeFull, out); n != 9 || err != nil {
		t.Error(n, err)
	}
	if n, err := Convolve[float64](k, x, ModeSame, out); n != 3 || err != nil {
		t.Error(n, err)
	}
}

func TestConvolveSumsUseTheTermsInRange(t *testing.T) {
	x, k := reals(1, 2, 3), reals(1, 10)
	s := func(tt int, c bool) float64 { return directSum[float64](x, k, tt, c).Value }
	for _, c := range []struct {
		t       int
		correl  bool
		want    float64
		message string
	}{{0, false, 1, ""}, {1, false, 12, ""}, {3, false, 30, ""}, {0, true, 10, ""}, {1, true, 21, ""}, {3, true, 3, ""}} {
		if got := s(c.t, c.correl); math.Float64bits(got) != math.Float64bits(c.want) {
			t.Errorf("t %d correlate %v: %v", c.t, c.correl, got)
		}
	}
	z := []Complex[float32]{NewComplex[float32](0, 1)}
	if directSum[float32](z, z, 0, true) != NewComplex[float32](1, 0) || directSum[float32](z, z, 0, false) != NewComplex[float32](-1, 0) {
		t.Error("complex sums")
	}
}

func scratchFor(t *testing.T, nx, nk int) []Complex[float64] {
	t.Helper()
	return make([]Complex[float64], must(FftScratchLen(uint(nx), uint(nk))))
}

func TestFftconvolveReplaysItsRows(t *testing.T) {
	replayLinear(t, "fftconvolve", [3]int{81, 5, 76}, withScratch(Fftconvolve[float64, Real[float64]]), withScratch(Fftconvolve[float64, Complex[float64]]))
	replayLinear(t, "fftconvolve", [3]int{81, 5, 76}, withScratch(Fftconvolve[float32, Real[float32]]), withScratch(Fftconvolve[float32, Complex[float32]]))
}

func TestFftcorrelateReplaysItsRows(t *testing.T) {
	replayLinear(t, "fftcorrelate", [3]int{75, 5, 70}, withScratch(Fftcorrelate[float64, Real[float64]]), withScratch(Fftcorrelate[float64, Complex[float64]]))
	replayLinear(t, "fftcorrelate", [3]int{75, 5, 70}, withScratch(Fftcorrelate[float32, Real[float32]]), withScratch(Fftcorrelate[float32, Complex[float32]]))
}

func signal(n int, a float64) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = math.Sin(a*float64(i)) + 0.25
	}
	return out
}

func TestFftconvolveEqualsTheDirectMethodWithinTheNormBound(t *testing.T) {
	for _, d := range [][2]int{{31, 7}, {32, 8}, {33, 9}, {63, 64}, {64, 1}, {65, 17}} {
		x, k := signal(d[0], 0.37), signal(d[1], 1.1)
		for _, mode := range []Mode{ModeFull, ModeSame} {
			a, b := make([]rf, d[0]+d[1]), make([]rf, d[0]+d[1])
			n, err := Convolve[float64](reals(x...), reals(k...), mode, a)
			m, err2 := Fftconvolve(reals(x...), reals(k...), mode, b, scratchFor(t, d[0], d[1]))
			if err != nil || err2 != nil || n != m {
				t.Fatal(n, m, err, err2)
			}
			e, nx2, nk2 := 0.0, 0.0, 0.0
			for i := range a {
				e += (a[i].Value - b[i].Value) * (a[i].Value - b[i].Value)
			}
			for _, v := range x {
				nx2 += v * v
			}
			for _, v := range k {
				nk2 += v * v
			}
			lg := float64(max(bits.TrailingZeros(uint(nextPow2(int(n)))), 1))
			if bound := 8 * 0x1p-52 * lg * math.Sqrt(nx2*nk2); math.Sqrt(e) > bound {
				t.Errorf("%v: error %e bound %e", d, math.Sqrt(e), bound)
			}
		}
	}
}

func TestFftconvolveNanSpreadsToEveryOutput(t *testing.T) {
	x := signal(9, 0.5)
	x[4] = math.Inf(1)
	out := make([]rf, 11)
	n, err := Fftconvolve(reals(x...), reals(1, 0, 1), ModeFull, out, scratchFor(t, 9, 3))
	if n != 11 || err != nil {
		t.Fatal(n, err)
	}
	for i, v := range out {
		if !math.IsNaN(v.Value) {
			t.Errorf("output %d: %v", i, v)
		}
	}
}

func TestFftconvolveScratchRule(t *testing.T) {
	s := scratchFor(t, 9, 3)
	_, err := Fftconvolve(reals(signal(9, 0.5)...), reals(1, 2, 3), ModeFull, make([]rf, 11), s[:len(s)-1])
	if nameOf(t, err) != "scratch" {
		t.Error(err)
	}
}

func TestFftconvolveLoadPadsAndReverses(t *testing.T) {
	d := []Complex[float64]{{9, 9}, {9, 9}, {9, 9}, {9, 9}}
	load[float64](d, reals(1, 2), false)
	if d[1] != NewComplex(2.0, 0) || d[3] != (Complex[float64]{}) {
		t.Errorf("%v", d)
	}
	z := []Complex[float32]{NewComplex[float32](1, 1), NewComplex[float32](2, -3)}
	e := []Complex[float32]{{9, 9}, {9, 9}, {9, 9}}
	load[float32](e, z, true)
	if e[0] != NewComplex[float32](2, 3) || e[1] != NewComplex[float32](1, -1) || e[2] != (Complex[float32]{}) {
		t.Errorf("%v", e)
	}
}

func TestFftconvolveScratchIsSplitAndChecked(t *testing.T) {
	s := make([]Complex[float64], 10)
	a, b, w, err := splitScratch(s, 4)
	if err != nil || len(a) != 4 || len(b) != 4 || len(w) != 2 || w[0] != NewComplex(1.0, 0) || !math.Signbit(w[0].Im) {
		t.Errorf("%d %d %d %v", len(a), len(b), len(w), err)
	}
	if _, _, _, err = splitScratch(s, 8); err == nil {
		t.Error("short scratch accepted")
	}
}

func fftInput() []Complex[float64] {
	v := make([]Complex[float64], 16)
	for i := range v {
		a := float64(i)
		v[i] = NewComplex(math.Sin(1.3*a+0.2), math.Cos(0.7*a*a)-0.25)
	}
	return v
}

func naiveDft(v []Complex[float64], sign float64) []Complex[float64] {
	out := make([]Complex[float64], len(v))
	n := float64(len(v))
	for f := range out {
		for t, x := range v {
			a := 2 * math.Pi * (float64((t*f)%len(v)) / n)
			out[f] = out[f].Add(x.Mul(NewComplex(math.Cos(a), sign*math.Sin(a))))
		}
	}
	return out
}

func TestFftconvolveFftMatchesTheNaiveDftWithinTheNormBound(t *testing.T) {
	x := fftInput()
	for _, n := range []int{1, 2, 4, 8, 16} {
		for _, inverse := range []bool{false, true} {
			w := make([]Complex[float64], n/2)
			twiddles(w)
			d := append([]Complex[float64]{}, x[:n]...)
			if err := fft(d, w, inverse); err != nil {
				t.Fatal(err)
			}
			sign := -1.0
			if inverse {
				sign = 1
			}
			r := naiveDft(x[:n], sign)
			e2, x2 := 0.0, 0.0
			for i := range d {
				e2 += d[i].Sub(r[i]).NormSqr()
				x2 += x[i].NormSqr()
			}
			lg := float64(max(bits.TrailingZeros(uint(n)), 1))
			if bound := 4 * 0x1p-52 * lg * math.Sqrt(float64(n)*x2); math.Sqrt(e2) > bound {
				t.Errorf("n %d: error %e bound %e", n, math.Sqrt(e2), bound)
			}
		}
	}
}

func TestFftconvolveFftRoundTripAndDelta(t *testing.T) {
	x := fftInput()
	w := make([]Complex[float64], 8)
	twiddles(w)
	d := append([]Complex[float64]{}, x...)
	if fft(d, w, false) != nil || fft(d, w, true) != nil {
		t.Fatal("fft failed")
	}
	for i := range d {
		if d[i].Scale(1.0/16).Sub(x[i]).Abs() > 8*0x1p-52 {
			t.Errorf("round trip %d", i)
		}
	}
	delta := make([]Complex[float32], 8)
	delta[0] = NewComplex[float32](1, 0)
	w32 := make([]Complex[float32], 4)
	twiddles(w32)
	if err := fft(delta, w32, false); err != nil {
		t.Fatal(err)
	}
	for i, z := range delta {
		if z != NewComplex[float32](1, 0) {
			t.Errorf("delta %d: %v", i, z)
		}
	}
	if w32[0] != NewComplex[float32](1, 0) || !math.Signbit(float64(w32[0].Im)) || math.Abs(float64(w32[2].Re)) >= 1e-7 {
		t.Errorf("twiddles %v", w32)
	}
}

func TestFftconvolveFftRejectsBadLengths(t *testing.T) {
	w := make([]Complex[float64], 3)
	if fft(make([]Complex[float64], 6), w, false) == nil || fft(make([]Complex[float64], 8), w, false) == nil {
		t.Error("bad length accepted")
	}
	one := []Complex[float64]{NewComplex(2.0, 1)}
	if err := fft(one, nil, false); err != nil || one[0] != NewComplex(2.0, 1) {
		t.Errorf("%v %v", err, one)
	}
	if err := fft[float64](nil, nil, false); err == nil || !strings.Contains(err.Error(), "data") {
		t.Errorf("empty: %v", err)
	}
}
