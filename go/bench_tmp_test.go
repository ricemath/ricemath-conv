package conv

import (
	"fmt"
	"testing"
	"time"
)

func TestBenchTmp(t *testing.T) {
	x := make([]Real[float64], 10000)
	k := make([]Real[float64], 64)
	for i := range x {
		x[i].Value = float64(i%97)/97 - .5
	}
	for i := range k {
		k[i].Value = float64(i%13)/13 - .5
	}
	o := make([]Real[float64], len(x)+len(k)-1)
	for _, corr := range []bool{false, true} {
		for _, old := range []bool{true, false} {
			run := func() {
				if old {
					_, _ = oldDirect[float64](x, k, ModeFull, o, corr)
				} else {
					_, _ = directRun[float64](x, k, ModeFull, o, corr)
				}
			}
			for i := 0; i < 3; i++ {
				run()
			}
			st := time.Now()
			for i := 0; i < 12; i++ {
				run()
			}
			fmt.Printf("corr=%t old=%t ns/op=%.0f\n", corr, old, float64(time.Since(st).Nanoseconds())/12)
		}
	}
}
