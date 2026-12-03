package conv

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func streamCase[T Float, S Sample[T, S]](c Case[S]) ([]S, error) {
	block := usizeOf(c.Param)
	size, err := StreamScratchLen(uint(len(c.K)), block)
	if err != nil {
		// Invalid lengths fail in ComputeOverlapSave before scratch is used.
		size = 0
	}
	out := make([]S, c.Out)
	n, err := ComputeOverlapSave(c.X, c.K, block, out, make([]Complex[T], size), make([]S, max(0, len(c.K)-1)))
	return out[:n], err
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
	return out[:n], err
}

func replayStream[T Float](t *testing.T) {
	t.Helper()
	r := replayFloat(t, "overlap_save", streamCase[T, Real[T]], streamCase[T, Complex[T]])
	wantCounts(t, "overlap_save", r, 20, 4, 16)
	name := strings.Replace(fileOf[T](), "values", "direct_fir", 1)
	var all []floatRow
	for _, line := range strings.Split(string(must(os.ReadFile(filepath.Clean("../tests/data/"+name)))), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			all = append(all, floatRowOf(strings.Split(line, "\t")))
		}
	}
	r = replayRows[T](t, "direct_fir", all, firCase[T, Real[T]], firCase[T, Complex[T]])
	wantCounts(t, "direct_fir", r, 14, 6, 8)
}

func TestComputeOverlapSaveComputeDirectFirReplays(t *testing.T) {
	replayStream[float64](t)
	replayStream[float32](t)
}

func TestOverlapSaveProperties(t *testing.T) {
	for _, shape := range [][2]int{{100, 9}, {50, 5}, {40, 20}} {
		x, k := reals(signal(shape[0], 0.37)...), reals(signal(shape[1], 1.1)...)
		want := make([]rf, len(x)+len(k)-1)
		if shape[1] == 20 {
			must(Convolve[float64](x, k, ModeFull, want))
		} else {
			must(Fftconvolve(x, k, ModeFull, want, scratchFor(t, len(x), len(k))))
		}
		for _, block := range []int{1, 2, 3, 7, 16, 64} {
			sc := make([]Complex[float64], must(StreamScratchLen(uint(len(k)), uint(block))))
			h, one := make([]rf, len(k)-1), make([]rf, len(want))
			must(ComputeOverlapSave(x, k, uint(block), one, sc, h))
			s := must(NewOverlapSave(k, uint(block), sc, h))
			a := runStream(t, s, x, len(k), []int{block})
			sameBits(t, values(a), values(one)) // Equal windows have identical bits.
			sameBits(t, values(a), values(runStream(t, s, x, len(k), []int{block})))
			for _, got := range [][]rf{one, runStream(t, s, x, len(k), []int{1, block, min(2, block)})} {
				var d float64
				for i, v := range got {
					delta := v.Value - want[i].Value
					d += delta * delta
				}
				bound := 8 * epsilon[float64]() * max(1, math.Log2(float64(nextPow2(block+len(k)-1)))) * norm(outputsOf[float64](x)) * norm(outputsOf[float64](k))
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
	}
	_, err := ComputeOverlapSave[float64, rf](nil, nil, 0, nil, nil, nil)
	if !errorMatches("InvalidInput:x", err) {
		t.Fatal(err)
	}
	s := must(NewOverlapSave(x, 4, sc, h))
	_, empty := s.Process(nil, nil)
	_, long := s.Process(make([]rf, 5), nil)
	_, short := s.Process(x, x[:2])
	_, flush := s.Flush(h[:1])
	for name, errs := range map[string][]error{"input": {empty, long}, "output": {short, flush}} {
		for _, err := range errs {
			if !errorMatches("InvalidInput:"+name, err) {
				t.Fatal(err)
			}
		}
	}
}
