package conv

import "testing"

func TestConvolveBatchCorrelateBatchConvolveAxisCorrelateAxis(t *testing.T) {
	for _, corr := range []bool{false, true} {
		batch, axis, single := ConvolveBatch[float64, rf], ConvolveAxis[float64, rf], ConvolveAuto[float64, rf]
		if corr {
			batch, axis, single = CorrelateBatch[float64, rf], CorrelateAxis[float64, rf], CorrelateAuto[float64, rf]
		}
		for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
			x, k := reals(1, 2, 3, 4), reals(2, -1)
			m := int(must(OutputLen(2, 2, mode)))
			s := scratchFor(t, 2, 2)
			want, got, lane := make([]rf, 2*m+1), make([]rf, 2*m+1), make([]rf, 2+m)
			for j := range 2 {
				must(single(x[j*2:j*2+2], k, mode, want[j*m:j*m+m], s))
			}
			if n, e := batch(x, []int{2, 2}, k, mode, got, s); e != nil || int(n) != 2*m {
				t.Fatal(n, e)
			}
			sameBits(t, values(got), values(want))
			for a := range 2 {
				must(axis(x, [2]int{2, 2}, a, k, mode, got, s, lane))
				for j := range 2 {
					input := reals(1+float64(j*2), 2+float64(j*2))
					if a == 0 {
						input = reals(1+float64(j), 3+float64(j))
					}
					must(single(input, k, mode, lane[:m], s))
					for i := range m {
						index := j*m + i
						if a == 0 {
							index = i*2 + j
						}
						sameBits(t, values(got[index:index+1]), values(lane[i:i+1]))
					}
				}
			}
		}
	}
}
