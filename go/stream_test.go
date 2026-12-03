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

func firCase[T Float, S Sample[T, S]](c Case[S]) ([]S, error) {
	nh := max(0, len(c.K)-1)
	if c.Param == "history" {
		nh = 0
	}
	h, out := make([]S, nh), make([]S, c.Out)
	if c.Param == "input" || c.Param == "output" {
		fir := must(NewDirectFir[T](c.K, h))
		if c.Param == "input" {
			c.X = nil
		}
		_, err := fir.Process(c.X, nil)
		return nil, err
	}
	n, err := ComputeDirectFir[T](c.X, c.K, out, h)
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
	name := "direct_fir.tsv"
	if mantissaDigits[T]() == 24 {
		name = "direct_fir_f32.tsv"
	}
	var all []floatRow
	for _, line := range strings.Split(string(must(os.ReadFile("../tests/data/"+name))), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			all = append(all, floatRowOf(strings.Split(line, "\t")))
		}
	}
	r = replayRows[T](t, "direct_fir", all, firCase[T, Real[T]], firCase[T, Complex[T]])
	t.Logf("direct_fir %s: %+v", name, r)
	if r.Rows != 14 || r.ErrorRows != 6 || r.XRows != 8 {
		t.Fatal(r)
	}
}

func TestComputeOverlapSaveComputeDirectFirReplays(t *testing.T) {
	replayStream[float64](t)
	replayStream[float32](t)
}

func TestOverlapSaveProperties(t *testing.T) {
	for _, shape := range [][2]int{{100, 9}, {50, 5}, {40, 20}} {
		x, k := reals(signal(shape[0], 0.37)...), reals(signal(shape[1], 1.1)...)
		want := make([]rf, len(x)+len(k)-1)
		must(Fftconvolve(x, k, ModeFull, want, scratchFor(t, len(x), len(k))))
		for _, block := range []int{1, 2, 3, 7, 16, 64} {
			sc := make([]Complex[float64], must(StreamScratchLen(uint(len(k)), uint(block))))
			h, one := make([]rf, len(k)-1), make([]rf, len(want))
			must(ComputeOverlapSave(x, k, uint(block), one, sc, h))
			s := must(NewOverlapSave(k, uint(block), sc, h))
			a := runStream(t, s, x, len(k), []int{block})
			sameBits(t, values(a), values(one)) // Equal windows have identical bits.
			sameBits(t, values(a), values(runStream(t, s, x, len(k), []int{block})))
			for _, got := range [][]rf{one, runStream(t, s, x, len(k), []int{1, block, min(2, block)})} {
				var d, nx, nk float64
				for i, v := range got {
					delta := v.Value - want[i].Value
					d += delta * delta
				}
				for _, v := range x {
					nx += v.Value * v.Value
				}
				for _, v := range k {
					nk += v.Value * v.Value
				}
				bound := 8 * epsilon[float64]() * max(1, math.Log2(float64(nextPow2(block+len(k)-1)))) * math.Sqrt(nx) * math.Sqrt(nk)
				if math.Sqrt(d) > bound {
					t.Fatalf("shape %v block %d: error %g > %g", shape, block, math.Sqrt(d), bound)
				}
			}
		}
	}
}

func TestOverlapSaveInputRules(t *testing.T) {
	x := reals(1, 2, 3)
	sc, h := make([]Complex[float64], 20), make([]rf, 2)
	for _, c := range []struct {
		k     []rf
		block uint
		sc    []Complex[float64]
		h     []rf
		name  string
	}{
		{nil, 4, sc, h, "k"}, {x, 0, sc, h, "block"}, {x, 4, sc[:3], h, "scratch"}, {x, 4, sc, make([]rf, 3), "history"}, {x, 4, sc, h, "out"},
	} {
		_, err := ComputeOverlapSave(x, c.k, c.block, nil, c.sc, c.h)
		if !errorMatches("InvalidInput:"+c.name, err) {
			t.Fatal(c.name, err)
		}
		if c.name != "out" {
			_, err = NewOverlapSave(c.k, c.block, c.sc, c.h)
			if !errorMatches("InvalidInput:"+c.name, err) {
				t.Fatal(c.name, err)
			}
		}
	}
	_, err := ComputeOverlapSave[float64, rf](nil, nil, 0, nil, nil, nil)
	if !errorMatches("InvalidInput:x", err) {
		t.Fatal(err)
	}
	s := must(NewOverlapSave(x, 4, sc, h))
	for _, c := range []struct {
		in, out []rf
		name    string
	}{{nil, nil, "input"}, {make([]rf, 5), nil, "input"}, {x, x[:2], "output"}} {
		_, err = s.Process(c.in, c.out)
		if !errorMatches("InvalidInput:"+c.name, err) {
			t.Fatal(err)
		}
	}
	_, err = s.Flush(h[:1])
	if !errorMatches("InvalidInput:output", err) {
		t.Fatal(err)
	}
	_, err = NewOverlapSave(x, ^uint(0), sc, h)
	var e *NoValueError
	if !errors.As(err, &e) {
		t.Fatal(err)
	}
}
