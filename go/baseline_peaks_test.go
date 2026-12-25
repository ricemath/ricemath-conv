package conv

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

func bpParam(c []string, i int) float64 { return must(strconv.ParseFloat(c[2+i], 64)) }

func bpNear(t *testing.T, got, want float64, what string) {
	t.Helper()
	if math.Abs(got-want) > 1e-12*(1+math.Abs(want)) {
		t.Fatalf("%s: %v, want %v", what, got, want)
	}
}

func bpOptional(v float64) *float64 {
	if math.IsNaN(v) {
		return nil
	}
	return &v
}

// Given the reference rows of baseline.tsv, when the baseline functions run, then they agree with
// the tolerances of the Rust test.
func TestBaselineReference(t *testing.T) {
	for _, c := range rsRows(t, "baseline.tsv", "baseline_two_ranges") {
		x, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])
		b, cr := make([]float64, len(x)), make([]float64, len(x))
		n := must(BaselineTwoRanges(x, y, [2]float64{bpParam(c, 0), bpParam(c, 1)}, [2]float64{bpParam(c, 2), bpParam(c, 3)}, b, cr))
		if int(n) != len(x) {
			t.Fatal(c[1], n)
		}
		rsClose(t, b, want, 1e-12, c[1])
	}
	for _, c := range rsRows(t, "baseline.tsv", "baseline_polynomial") {
		x, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])
		b, cr := make([]float64, len(x)), make([]float64, len(x))
		must(BaselinePolynomial(x, y, uint(bpParam(c, 0)), uint(bpParam(c, 1)), b, cr))
		rsClose(t, b, want, 1e-8, c[1])
	}
	for _, c := range rsRows(t, "baseline.tsv", "baseline_asls") {
		y, want := rsList(c[7]), rsList(c[8])
		b, cr := make([]float64, len(y)), make([]float64, len(y))
		work := make([]float64, must(BaselineAslsWorkLen(uint(len(y)))))
		it := must(BaselineAsls(y, bpParam(c, 0), bpParam(c, 1), uint(bpParam(c, 2)), bpParam(c, 3), b, cr, work))
		if it < 2 || it >= 200 {
			t.Fatal(c[1], it)
		}
		rsClose(t, b, want, 1e-8, c[1])
	}
	for _, c := range rsRows(t, "baseline.tsv", "baseline_asls_work_len") {
		if got := must(BaselineAslsWorkLen(uint(bpParam(c, 0)))); float64(got) != rsList(c[8])[0] {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "baseline.tsv", "baseline_blank") {
		blank, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])
		b, cr := make([]float64, len(y)), make([]float64, len(y))
		must(BaselineBlank(y, blank, bpParam(c, 0), b, cr))
		rsClose(t, cr, want, 1e-12, c[1])
	}
	for _, c := range rsRows(t, "baseline.tsv", "baseline_blank_u") {
		blank, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])
		b, cr, s := make([]float64, len(y)), make([]float64, len(y)), make([]float64, len(y))
		must(BaselineBlankU(y, blank, bpParam(c, 0), []float64{bpParam(c, 1)}, []float64{bpParam(c, 2)}, b, cr, s))
		rsClose(t, s, want, 1e-12, c[1])
	}
}

// Given a blank, when it is scaled and subtracted, then the corrected curve is exact and the
// uncertainty is the root of the sum of squares.
func TestBaselineBlank(t *testing.T) {
	y, blank := []float64{5, 7, 6}, []float64{1, 2, 1}
	b, c, s := make([]float64, 3), make([]float64, 3), make([]float64, 3)
	must(BaselineBlank(y, blank, 2, b, c))
	rsClose(t, b, []float64{2, 4, 2}, 0, "baseline")
	rsClose(t, c, []float64{3, 3, 4}, 0, "corrected")
	must(BaselineBlankU(y, blank, 3, []float64{4}, []float64{1}, b, c, s))
	rsClose(t, s, []float64{5, 5, 5}, 1e-15, "hypot")
	must(BaselineBlankU(y, blank, 3, []float64{0}, []float64{1, 2, 0}, b, c, s))
	rsClose(t, s, []float64{3, 6, 0}, 1e-15, "std")
}

// Given a limit of one solve, when the weights still change, then NoValueError is returned and the
// last iterate is written.
func TestBaselineAslsNoConvergence(t *testing.T) {
	y := make([]float64, 20)
	for i := range y {
		y[i] = 0.1 * float64(i)
	}
	y[10] += 20
	b, c, w := make([]float64, 20), make([]float64, 20), make([]float64, 120)
	if _, err := BaselineAsls(y, 100, 0.01, 1, 1e-12, b, c, w); !hasNoValue(err) {
		t.Fatal(err)
	}
	if b[10] == 0 {
		t.Fatal("last iterate not written")
	}
}

func hasNoValue(err error) bool {
	var nv *NoValueError
	return errors.As(err, &nv)
}

// Given one invalid value for each limited argument, when called, then the error names it.
func TestBaselineInvalidInput(t *testing.T) {
	x := []float64{0, 1, 2, 3, 4}
	y := []float64{1, 2, 3, 4, 5}
	b, c := make([]float64, 5), make([]float64, 5)
	l, r := [2]float64{0, 1}, [2]float64{3, 4}
	_, err := BaselineTwoRanges(x, y[:4], l, r, b, c)
	rsInvalid(t, err, "y")
	_, err = BaselineTwoRanges(x, y, [2]float64{1, 0}, r, b, c)
	rsInvalid(t, err, "left")
	_, err = BaselinePolynomial(x, y, 9, 0, b, c)
	rsInvalid(t, err, "degree")
	w := make([]float64, 30)
	_, err = BaselineAsls(y, -1, 0.1, 5, 1e-6, b, c, w)
	rsInvalid(t, err, "lambda")
	_, err = BaselineAsls(y, 1, 1.5, 5, 1e-6, b, c, w)
	rsInvalid(t, err, "p")
	_, err = BaselineBlank(y, y[:3], 1, b, c)
	rsInvalid(t, err, "blank")
}

func bpFind(x, y []float64, lim PeakLimits[float64]) ([]Peak[float64], error) {
	peaks := make([]Peak[float64], len(x))
	work := make([]uint, must(FindPeaksWorkLen(uint(len(x)))))
	n, err := FindPeaks(x, y, &lim, peaks, work)
	if err != nil {
		return nil, err
	}
	return peaks[:n], nil
}

// Given the reference rows of peaks.tsv, when the peak functions run, then they agree with the
// tolerances of the Rust test.
func TestPeaksReference(t *testing.T) {
	checkFindPeaksRows(t)
	checkAreaRows(t)
	checkResolutionRows(t)
}

func checkFindPeaksRows(t *testing.T) {
	t.Helper()
	for _, c := range rsRows(t, "peaks.tsv", "find_peaks") {
		x, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])
		lim := PeakLimits[float64]{
			WidthFraction: bpParam(c, 0), MinProminence: bpOptional(bpParam(c, 1)),
			MinDistance: bpOptional(bpParam(c, 2)), MinHeight: bpOptional(bpParam(c, 3)),
		}
		got, err := bpFind(x, y, lim)
		if err != nil {
			t.Fatal(c[1], err)
		}
		if c[1] == "gauss" {
			p := got[0]
			if math.Abs(p.Position-want[0]) >= 1e-4 || math.Abs(p.FitHeight-want[1]) >= 1e-5 || math.Abs(p.Width-want[2]) >= 3e-3 {
				t.Fatalf("gauss: %+v", p)
			}
			if a := must(PeakArea(x, y, x[0], x[len(x)-1])); math.Abs(a-want[3]) >= 1e-8 {
				t.Fatal("gauss area", a)
			}
			continue
		}
		if len(got)*10 != len(want) {
			t.Fatalf("%s: %d peaks", c[1], len(got))
		}
		for i, p := range got {
			w := want[10*i : 10*i+10]
			if float64(p.Index) != w[0] || float64(p.LeftBase) != w[5] || float64(p.RightBase) != w[6] {
				t.Fatalf("%s peak %d: %+v", c[1], i, p)
			}
			vals := []float64{p.Position, p.Height, p.FitHeight, p.Prominence, p.Width, p.LeftX, p.RightX}
			for k, e := range []float64{w[1], w[2], w[3], w[4], w[7], w[8], w[9]} {
				bpNear(t, vals[k], e, c[1])
			}
		}
	}
}

func checkAreaRows(t *testing.T) {
	t.Helper()
	for _, c := range rsRows(t, "peaks.tsv", "find_peaks_work_len") {
		if got := must(FindPeaksWorkLen(uint(bpParam(c, 0)))); float64(got) != rsList(c[8])[0] {
			t.Fatal(c[1], got)
		}
	}
	for _, name := range []string{"peak_area", "peak_area_baseline"} {
		for _, c := range rsRows(t, "peaks.tsv", name) {
			x, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])[0]
			f := PeakArea[float64]
			if name == "peak_area_baseline" {
				f = PeakAreaBaseline[float64]
			}
			bpNear(t, must(f(x, y, bpParam(c, 0), bpParam(c, 1))), want, c[1])
		}
	}
	for _, name := range []string{"peak_area_u", "peak_area_baseline_u"} {
		for _, c := range rsRows(t, "peaks.tsv", name) {
			x, y, want := rsList(c[6]), rsList(c[7]), rsList(c[8])
			f := PeakAreaU[float64]
			if name == "peak_area_baseline_u" {
				f = PeakAreaBaselineU[float64]
			}
			a, s, err := f(x, y, []float64{bpParam(c, 2)}, bpParam(c, 0), bpParam(c, 1))
			if err != nil {
				t.Fatal(err)
			}
			bpNear(t, a, want[0], c[1])
			bpNear(t, s, want[1], c[1])
		}
	}
}

func checkResolutionRows(t *testing.T) {
	t.Helper()
	for _, c := range rsRows(t, "peaks.tsv", "peak_resolution") {
		a, b := Peak[float64]{Position: bpParam(c, 0), Width: bpParam(c, 1)}, Peak[float64]{Position: bpParam(c, 2), Width: bpParam(c, 3)}
		bpNear(t, must(PeakResolution(&a, &b)), rsList(c[8])[0], c[1])
	}
	for _, c := range rsRows(t, "peaks.tsv", "peak_resolution_u") {
		a, b := Peak[float64]{Position: bpParam(c, 0), Width: bpParam(c, 1)}, Peak[float64]{Position: bpParam(c, 2), Width: bpParam(c, 3)}
		sp, sw := rsList(c[6]), rsList(c[7])
		v, s, err := PeakResolutionU(&a, &b, [2]float64{sp[0], sp[1]}, [2]float64{sw[0], sw[1]})
		if err != nil {
			t.Fatal(err)
		}
		bpNear(t, v, rsList(c[8])[0], c[1])
		bpNear(t, s, rsList(c[8])[1], c[1])
	}
	for _, c := range rsRows(t, "peaks.tsv", "noise_std") {
		bpNear(t, must(NoiseStd(rsList(c[7]))), rsList(c[8])[0], c[1])
	}
	for _, c := range rsRows(t, "peaks.tsv", "peak_snr") {
		p := Peak[float64]{Prominence: bpParam(c, 0)}
		bpNear(t, must(PeakSnr(&p, bpParam(c, 1))), rsList(c[8])[0], c[1])
	}
	for _, c := range rsRows(t, "peaks.tsv", "peak_snr_u") {
		p := Peak[float64]{Prominence: bpParam(c, 0)}
		v, s, err := PeakSnrU(&p, bpParam(c, 1), bpParam(c, 2), bpParam(c, 3))
		if err != nil {
			t.Fatal(err)
		}
		bpNear(t, v, rsList(c[8])[0], c[1])
		bpNear(t, s, rsList(c[8])[1], c[1])
	}
}

// Given a flat curve, a NaN and a flat top, when peaks are found, then no peak, an error naming y,
// and one peak at the middle of the flat top.
func TestPeaksEdgesAndInvalid(t *testing.T) {
	x := []float64{0, 1, 2, 3, 4, 5}
	if p := must(bpFind(x, []float64{2, 2, 2, 2, 2, 2}, DefaultPeakLimits[float64]())); len(p) != 0 {
		t.Fatal(p)
	}
	_, err := bpFind(x, []float64{0, 1, math.NaN(), 1, 0, 0}, DefaultPeakLimits[float64]())
	rsInvalid(t, err, "y")
	p := must(bpFind(x, []float64{0, 3, 3, 3, 3, 0}, DefaultPeakLimits[float64]()))
	if len(p) != 1 || p[0].Index != 2 || p[0].Position != 2.5 {
		t.Fatal(p)
	}
	lim := DefaultPeakLimits[float64]()
	lim.WidthFraction = 0
	_, err = bpFind(x, []float64{0, 3, 3, 3, 3, 0}, lim)
	rsInvalid(t, err, "width_fraction")
	_, err = PeakArea(x, x, 1, 9)
	rsInvalid(t, err, "hi")
	_, err = PeakSnr(&p[0], 0)
	rsInvalid(t, err, "noise")
	_, err = NoiseStd([]float64{1})
	rsInvalid(t, err, "y")
}
