package conv

import "testing"

func TestConvolveBatchCorrelateBatchConvolveAxisCorrelateAxis(t *testing.T) {
	for _, corr := range []bool{false, true} {
		batch, axis := ConvolveBatch[float64, rf], ConvolveAxis[float64, rf]
		if corr {
			batch, axis = CorrelateBatch[float64, rf], CorrelateAxis[float64, rf]
		}
		for _, mode := range []Mode{ModeFull, ModeSame, ModeValid} {
			x, k := reals(1, 2, 3, 4), reals(2, -1)
			m := int(must(OutputLen(2, 2, mode)))
			s, got, lane := scratchFor(t, 2, 2), make([]rf, 2*m+1), make([]rf, 2+m)
			for a := -1; a < 2; a++ {
				if a < 0 {
					must(batch(x, []int{2, 2}, k, mode, got, s))
				} else {
					must(axis(x, [2]int{2, 2}, a, k, mode, got, s, lane))
				}
				for j := range 2 {
					input := x[j*2 : j*2+2]
					if a == 0 {
						input = []rf{x[j], x[j+2]}
					}
					for i := range m {
						start, _, err := window(2, 2, mode)
						if err != nil {
							t.Fatal(err)
						}
						want := directSum[float64](input, k, int(start)+i, corr)
						index := j*m + i
						if a == 0 {
							index = i*2 + j
						}
						sameBits(t, values(got[index:index+1]), values([]rf{want}))
					}
				}
				if got[2*m].Value != 0 {
					t.Fatal("tail changed")
				}
			}
		}
	}
}
