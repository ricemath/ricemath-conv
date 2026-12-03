package conv

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func streamCase[T Float, S Sample[T, S]](c Case[S]) ([]S, error) {
	block := usizeOf(c.Param)
	size, err := StreamScratchLen(uint(len(c.K)), block)
	if err != nil {
		size = 1
	}
	out := make([]S, c.Out)
	n, err := ComputeOverlapSave(c.X, c.K, block, out, make([]Complex[T], size), make([]S, max(0, len(c.K)-1)))
	if err != nil {
		return nil, err
	}
	return out[:n], nil
}

func replayStream[T Float](t *testing.T) {
	t.Helper()
	r := replayFloat(t, "overlap_save", streamCase[T, Real[T]], streamCase[T, Complex[T]])
	t.Logf("overlap_save %s: %+v", fileOf[T](), r)
	if r.Rows != 20 || r.ErrorRows != 4 || r.XRows != 16 {
		t.Fatal(r)
	}
}

func TestComputeOverlapSaveReplaysItsRows(t *testing.T) {
	replayStream[float64](t)
	replayStream[float32](t)
}

func streamObject(k []rf, block uint) *OverlapSave[float64, rf] {
	return must(NewOverlapSave(k, block, make([]Complex[float64], must(StreamScratchLen(uint(len(k)), block))), make([]rf, len(k)-1)))
}

func runStream(t *testing.T, s *OverlapSave[float64, rf], x []rf, nk int, splits []int) []rf {
	t.Helper()
	out := make([]rf, len(x)+nk-1)
	for at, i := 0, 0; at < len(x); i++ {
		m := min(splits[i%len(splits)], len(x)-at)
		if n, err := s.Process(x[at:at+m], out[at:at+m]); err != nil || n != uint(m) {
			t.Fatalf("process: %d %v", n, err)
		}
		at += m
	}
	if n, err := s.Flush(out[len(x):]); err != nil || n != uint(nk-1) {
		t.Fatalf("flush: %d %v", n, err)
	}
	return out
}

func oneStream(x, k []rf, block uint) []rf {
	out := make([]rf, len(x)+len(k)-1)
	must(ComputeOverlapSave(x, k, block, out, make([]Complex[float64], must(StreamScratchLen(uint(len(k)), block))), make([]rf, len(k)-1)))
	return out
}

func streamDistance(a, b []rf) float64 {
	var sum float64
	for i, v := range a {
		d := v.Value - b[i].Value
		sum += d * d
	}
	return math.Sqrt(sum)
}

func TestOverlapSaveBlockSplitsEqualTheOneShotBitForBit(t *testing.T) {
	x, k := reals(signal(100, 0.37)...), reals(signal(9, 1.1)...)
	for _, block := range []int{1, 2, 3, 7, 16, 64} {
		want := oneStream(x, k, uint(block))
		got := runStream(t, streamObject(k, uint(block)), x, len(k), []int{block})
		sameBits(t, values(got), values(want))
		other := runStream(t, streamObject(k, uint(block)), x, len(k), []int{1, block, min(2, block)})
		if streamDistance(other, want) > 1e-13 {
			t.Fatalf("uneven block %d", block)
		}
	}
}

func TestOverlapSaveEqualsFftconvolveWithinTheNormBound(t *testing.T) {
	x, k := reals(signal(100, 0.37)...), reals(signal(9, 1.1)...)
	want := make([]rf, 108)
	must(Fftconvolve(x, k, ModeFull, want, scratchFor(t, 100, 9)))
	var nx, nk float64
	for _, v := range x {
		nx += v.Value * v.Value
	}
	for _, v := range k {
		nk += v.Value * v.Value
	}
	for _, block := range []uint{1, 2, 3, 7, 16, 64} {
		lg := max(1, math.Log2(float64(nextPow2(int(block)+8))))
		if streamDistance(oneStream(x, k, block), want) > 8*epsilon[float64]()*lg*math.Sqrt(nx)*math.Sqrt(nk) {
			t.Fatalf("block %d", block)
		}
	}
}

func TestOverlapSaveASecondStreamAfterFlushRepeatsTheFirst(t *testing.T) {
	x, k := reals(signal(50, 0.5)...), reals(signal(5, 0.9)...)
	s := streamObject(k, 7)
	a := runStream(t, s, x, len(k), []int{7})
	b := runStream(t, s, x, len(k), []int{7})
	sameBits(t, values(a), values(b))
}

func TestOverlapSaveAKernelLongerThanTheBlockWorks(t *testing.T) {
	x, k := reals(signal(40, 0.3)...), reals(signal(20, 0.8)...)
	want := make([]rf, 59)
	must(Convolve[float64](x, k, ModeFull, want))
	got := runStream(t, streamObject(k, 3), x, len(k), []int{3})
	for i, v := range got {
		if math.Abs(v.Value-want[i].Value) >= 1e-12 {
			t.Fatal(i)
		}
	}
}

func TestOverlapSaveInputRules(t *testing.T) {
	x, k := reals(1, 2, 3), reals(1, 2, 3)
	sc := make([]Complex[float64], 20)
	h := make([]rf, 2)
	for _, c := range []struct {
		x, k   []rf
		block  uint
		sc     []Complex[float64]
		h, out []rf
		name   string
	}{
		{nil, nil, 0, nil, nil, nil, "x"},
		{x, nil, 0, nil, nil, nil, "k"},
		{x, k, 0, nil, nil, nil, "block"},
		{x, k, 4, nil, nil, nil, "scratch"},
		{x, k, 4, sc, nil, nil, "history"},
		{x, k, 4, sc, h, nil, "out"},
	} {
		_, err := ComputeOverlapSave(c.x, c.k, c.block, c.out, c.sc, c.h)
		if !errorMatches("InvalidInput:"+c.name, err) {
			t.Fatalf("%s: %v", c.name, err)
		}
	}
	for _, c := range []struct {
		k     []rf
		block uint
		sc    []Complex[float64]
		h     []rf
		name  string
	}{
		{nil, 4, sc, h, "k"}, {k, 0, sc, h, "block"}, {k, 4, sc[:3], h, "scratch"}, {k, 4, sc, make([]rf, 3), "history"},
	} {
		_, err := NewOverlapSave(c.k, c.block, c.sc, c.h)
		if !errorMatches("InvalidInput:"+c.name, err) {
			t.Fatalf("%s: %v", c.name, err)
		}
	}
	s := streamObject(k, 4)
	for _, c := range []struct {
		input, out []rf
		name       string
	}{
		{nil, make([]rf, 5), "input"}, {make([]rf, 5), nil, "input"}, {x, make([]rf, 2), "output"},
	} {
		_, err := s.Process(c.input, c.out)
		if !errorMatches("InvalidInput:"+c.name, err) {
			t.Fatal(err)
		}
	}
	_, err := s.Flush(make([]rf, 1))
	if !errorMatches("InvalidInput:output", err) {
		t.Fatal(err)
	}
	_, err = NewOverlapSave(k, ^uint(0), sc, h)
	var noValue *NoValueError
	if !errors.As(err, &noValue) {
		t.Fatal(err)
	}
}

func sampleBits[T Float, S Sample[T, S]](t *testing.T, a, b []S) {
	t.Helper()
	if len(a) != len(b) {
		t.Fatal("sample lengths differ")
	}
	for i, v := range a {
		p, q := v.ToComplex(), b[i].ToComplex()
		if math.Float64bits(float64(p.Re)) != math.Float64bits(float64(q.Re)) || math.Float64bits(float64(p.Im)) != math.Float64bits(float64(q.Im)) {
			t.Fatalf("sample %d: %v != %v", i, p, q)
		}
	}
}

func checkFir[T Float, S Sample[T, S]](t *testing.T, x, k []S) []S {
	t.Helper()
	n := len(x) + len(k) - 1
	want, out, h := make([]S, n), make([]S, n), make([]S, len(k)-1)
	must(Convolve[T](x, k, ModeFull, want))
	if got := must(ComputeDirectFir[T](x, k, out, h)); got != uint(n) {
		t.Fatal(got)
	}
	sampleBits[T](t, out, want)
	sampleBits[T](t, h, make([]S, len(h)))
	for split := 1; split <= len(x); split++ {
		fir := must(NewDirectFir[T](k, h))
		for range 2 {
			if got := must(fir.Process(x[:split], out[:split])); got != uint(split) {
				t.Fatal(got)
			}
			if split < len(x) {
				must(fir.Process(x[split:], out[split:len(x)]))
			}
			if got := must(fir.Flush(out[len(x):])); got != uint(len(k)-1) {
				t.Fatal(got)
			}
			sampleBits[T](t, out, want)
		}
	}
	fir := must(NewDirectFir[T](k, h))
	for i := range x {
		must(fir.Process(x[i:i+1], out[i:i+1]))
	}
	must(fir.Flush(out[len(x):]))
	sampleBits[T](t, out, want)
	must(fir.Flush(out))
	sampleBits[T](t, out[:len(k)-1], make([]S, len(k)-1))
	return want
}

func firRow[T Float, S Sample[T, S]](t *testing.T, r floatRow) ([]S, error) {
	t.Helper()
	complexKind := r.kind == "c"
	x, k := samplesOf[T, S](r.x, complexKind), samplesOf[T, S](r.k, complexKind)
	var zero S
	one := zero.FromComplex(NewComplex(T(1), T(0)))
	out := make([]S, r.out+1)
	for i := range out {
		out[i] = one
	}
	nh := max(0, len(k)-1)
	if r.param == "history" {
		nh = 0
	}
	h := make([]S, nh)
	for i := range h {
		h[i] = one
	}
	before := append([]S(nil), h...)
	var n uint
	var err error
	if r.param == "input" || r.param == "output" {
		fir := must(NewDirectFir[T](k, h))
		input := x
		if r.param == "input" {
			input = nil
		}
		n, err = fir.Process(input, nil)
	} else {
		n, err = ComputeDirectFir[T](x, k, out[:r.out], h)
	}
	sampleBits[T](t, out[r.out:], []S{one})
	if err != nil {
		expected := make([]S, len(out))
		for i := range expected {
			expected[i] = one
		}
		sampleBits[T](t, out, expected)
		if r.param != "input" && r.param != "output" {
			sampleBits[T](t, h, before)
		}
		return nil, err
	}
	if n != r.out {
		t.Fatalf("length %d != %d", n, r.out)
	}
	sampleBits[T](t, out[:n], checkFir[T](t, x, k))
	return out[:n], nil
}

func replayFir[T Float](t *testing.T, name string, data []byte) {
	t.Helper()
	all := make([]floatRow, 0, 14)
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != 13 {
			t.Fatal("fixture columns")
		}
		all = append(all, floatRowOf(fields))
	}
	// Each runner consumes its matching row so method-error rows retain their parameter.
	var report Report
	for _, r := range all {
		got, err := runRow[T](r, func(Case[Real[T]]) ([]Real[T], error) { return firRow[T, Real[T]](t, r) }, func(Case[Complex[T]]) ([]Complex[T], error) { return firRow[T, Complex[T]](t, r) })
		report.Rows++
		if r.err != "" {
			report.ErrorRows++
			if !errorMatches(r.err, err) {
				t.Fatalf("%s: %v", r.caseName, err)
			}
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		for _, failure := range floatChecks[T](r, got, &report, r.caseName) {
			t.Error(failure)
		}
	}
	t.Logf("direct_fir %s: %+v", name, report)
	if report.Rows != 14 || report.ErrorRows != 6 || report.XRows != 8 {
		t.Fatal(report)
	}
}

func TestComputeDirectFirReferenceRowsSplitsAndEdgeCases(t *testing.T) {
	replayFir[float64](t, "direct_fir.tsv", must(os.ReadFile("../tests/data/direct_fir.tsv")))
	replayFir[float32](t, "direct_fir_f32.tsv", must(os.ReadFile("../tests/data/direct_fir_f32.tsv")))
	firEdges[float64, Real[float64]](t)
	firEdges[float32, Real[float32]](t)
	firEdges[float64, Complex[float64]](t)
	firEdges[float32, Complex[float32]](t)
}

func firEdges[T Float, S Sample[T, S]](t *testing.T) {
	t.Helper()
	var zero S
	one := zero.FromComplex(NewComplex(T(1), T(0)))
	bad := zero.FromComplex(NewComplex(nan[T](), nan[T]()))
	k, x := []S{one, one, one}, []S{one, one, bad, one, one}
	y := checkFir[T](t, x, k)
	for i, v := range y {
		if (!v.IsFinite()) != (i >= 2 && i <= 4) {
			t.Fatal("NaN locality", i)
		}
	}
	checkFir[T](t, []S{one}, []S{bad, one, one})
	h, out := []S{bad, bad}, []S{one, one, one, one, one, one, one}
	fir := must(NewDirectFir[T](k, h))
	must(fir.Process([]S{one}, out))
	_, e1 := fir.Process(nil, out)
	_, e2 := fir.Process([]S{one}, nil)
	_, e3 := fir.Flush(out[:1])
	for i, e := range []error{e1, e2, e3} {
		if !errorMatches("InvalidInput:"+[]string{"input", "output", "output"}[i], e) {
			t.Fatal(e)
		}
	}
	sampleBits[T](t, out, []S{one, one, one, one, one, one, one})
	must(fir.Flush(out))
	sampleBits[T](t, out, []S{one, one, one, one, one, one, one})
}
