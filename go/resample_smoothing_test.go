package conv

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

// rsRows returns the rows of one function in a reference file of tests/data.
func rsRows(t *testing.T, file, fn string) [][]string {
	t.Helper()
	var rows [][]string
	for _, line := range strings.Split(string(repoFile(t, "tests/data/"+file)), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if c := strings.Split(line, "\t"); c[0] == fn {
			rows = append(rows, c)
		}
	}
	if len(rows) == 0 {
		t.Fatalf("%s: no rows for %s", file, fn)
	}
	return rows
}

func rsList(s string) []float64 {
	if s == "-" || s == "" {
		return nil
	}
	return list(s)
}

func rsWhole(s string) uint { return uint(must(strconv.ParseFloat(s, 64))) }

func rsClose(t *testing.T, got, want []float64, tol float64, name string) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s: length %d, want %d", name, len(got), len(want))
	}
	for i := range got {
		if math.Abs(got[i]-want[i]) > tol {
			t.Fatalf("%s[%d]: %v, want %v", name, i, got[i], want[i])
		}
	}
}

func rsEdge(s string) Edge {
	switch s {
	case "reflect":
		return EdgeReflect
	case "nearest":
		return EdgeNearest
	case "constant":
		return EdgeConstant
	}
	return EdgePeriodic
}

func rsInvalid(t *testing.T, err error, name string) {
	t.Helper()
	if !invalidName(err, name) {
		t.Fatalf("want invalid input %s, got %v", name, err)
	}
}

// Given the reference rows of resample.tsv, when the resampling functions run, then they
// agree with the tolerance of the Rust test.
func TestResampleReference(t *testing.T) {
	for _, c := range rsRows(t, "resample.tsv", "upfirdn") {
		e := rsList(c[7])
		out := make([]float64, len(e))
		n := must(Upfirdn(rsList(c[5]), rsList(c[6]), rsWhole(c[2]), rsWhole(c[3]), out))
		if int(n) != len(e) {
			t.Fatal(c[1], n)
		}
		rsClose(t, out, e, 0, c[1])
	}
	for _, c := range rsRows(t, "resample.tsv", "upfirdn_len") {
		p := strings.Split(c[4], ",")
		if got := must(UpfirdnLen(rsWhole(p[0]), rsWhole(p[1]), rsWhole(c[2]), rsWhole(c[3]))); got != rsWhole(c[7]) {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "resample.tsv", "resample_poly_len") {
		if got := must(ResamplePolyLen(rsWhole(c[4]), rsWhole(c[2]), rsWhole(c[3]))); got != rsWhole(c[7]) {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "resample.tsv", "kaiser_filter_len") {
		if got := must(KaiserFilterLen(rsWhole(c[2]), rsWhole(c[3]), rsWhole(c[4]))); got != rsWhole(c[7]) {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "resample.tsv", "kaiser_lowpass") {
		p, e := strings.Split(c[4], ","), rsList(c[7])
		h := make([]float64, len(e))
		must(KaiserLowpass(rsWhole(c[2]), rsWhole(c[3]), rsWhole(p[0]), num(p[1]), h))
		rsClose(t, h, e, 1e-14, c[1])
	}
	for _, c := range rsRows(t, "resample.tsv", "resample_poly") {
		e := rsList(c[7])
		out := make([]float64, len(e))
		must(ResamplePoly(rsList(c[5]), rsWhole(c[2]), rsWhole(c[3]), rsList(c[6]), out))
		rsClose(t, out, e, 1e-13*num(c[8]), c[1])
	}
	for _, c := range rsRows(t, "resample.tsv", "resample_poly_kaiser") {
		p, e := strings.Split(c[4], ","), rsList(c[7])
		out := make([]float64, len(e))
		filter := make([]float64, 400)
		must(ResamplePolyKaiser(rsList(c[5]), rsWhole(c[2]), rsWhole(c[3]), rsWhole(p[0]), num(p[1]), out, filter))
		rsClose(t, out, e, 1e-13*num(c[8]), c[1])
	}
	for _, c := range rsRows(t, "resample.tsv", "resample_fourier") {
		e := rsList(c[7])
		out := make([]float64, len(e))
		must(ResampleFourier(rsList(c[5]), out))
		rsClose(t, out, e, 1e-13*math.Max(num(c[8]), 1), c[1])
	}
}

// Given the uncertainty rows of resample.tsv, when the _u functions run, then the
// standard deviations agree within the tolerance of the Rust test.
func TestResampleUncertaintyReference(t *testing.T) {
	for _, c := range rsRows(t, "resample.tsv", "upfirdn_u") {
		e := rsList(c[7])
		out, std := make([]float64, len(e)), make([]float64, len(e))
		must(UpfirdnU(rsList(c[5]), rsList(c[6]), rsWhole(c[2]), rsWhole(c[3]), rsList(c[4]), out, std))
		rsClose(t, std, e, 1e-13, c[1])
	}
	for _, c := range rsRows(t, "resample.tsv", "resample_poly_u") {
		e := rsList(c[7])
		out, std := make([]float64, len(e)), make([]float64, len(e))
		must(ResamplePolyU(rsList(c[5]), rsWhole(c[2]), rsWhole(c[3]), rsList(c[6]), rsList(c[4]), out, std))
		rsClose(t, std, e, 1e-14, c[1])
	}
	for _, c := range rsRows(t, "resample.tsv", "resample_fourier_u") {
		e := rsList(c[7])
		out, std := make([]float64, len(e)), make([]float64, len(e))
		must(ResampleFourierU(rsList(c[5]), rsList(c[4]), out, std))
		rsClose(t, std, e, 1e-13, c[1])
	}
}

// Given invalid arguments, when a resampling function runs, then it names the first bad argument.
func TestResampleInvalidInput(t *testing.T) {
	out := make([]float64, 8)
	_, err := Upfirdn([]float64{1}, []float64{1}, 0, 1, out)
	rsInvalid(t, err, "up")
	_, err = Upfirdn([]float64{}, []float64{1}, 1, 1, out)
	rsInvalid(t, err, "x")
	_, err = ResamplePoly([]float64{1, 2}, 1, 1, []float64{1, 1}, out)
	rsInvalid(t, err, "h")
	_, err = KaiserLowpass(2, 1, 4, 101.0, make([]float64, 20))
	rsInvalid(t, err, "beta")
	_, err = ResampleFourier([]float64{1, 2}, []float64{})
	rsInvalid(t, err, "out")
	_, err = UpfirdnU([]float64{1, 2}, []float64{1}, 1, 1, []float64{1, 1, 1}, out, out)
	rsInvalid(t, err, "std_dev")
}

// Given float32 data, when ResamplePoly runs, then it agrees with float64 within 1e-5.
func TestResampleFloat32(t *testing.T) {
	x := []float64{1, -2, 0.5, 3, 1.5, -1}
	h := []float64{0.25, 0.5, 0.25}
	want, got := make([]float64, 12), make([]float32, 12)
	must(ResamplePoly(x, 2, 1, h, want))
	x32, h32 := make([]float32, len(x)), make([]float32, len(h))
	for i, v := range x {
		x32[i] = float32(v)
	}
	for i, v := range h {
		h32[i] = float32(v)
	}
	must(ResamplePoly(x32, 2, 1, h32, got))
	for i := range want {
		if math.Abs(float64(got[i])-want[i]) > 1e-5 {
			t.Fatal(i, got[i], want[i])
		}
	}
}

// Given the rows of smoothing.tsv, when the Savitzky-Golay functions run, then they agree
// with the tolerance of the Rust test.
func TestSavgolReference(t *testing.T) {
	work := make([]float64, 200)
	for _, c := range rsRows(t, "smoothing.tsv", "savgol_coeffs") {
		e := rsList(c[9])
		got := make([]float64, len(e))
		must(SavgolCoeffs(rsWhole(c[2]), rsWhole(c[3]), rsWhole(c[4]), num(c[5]), got, work))
		rsClose(t, got, e, 1e-13, c[1])
	}
	for _, c := range rsRows(t, "smoothing.tsv", "savgol_coeffs_work_len") {
		if got := must(SavgolCoeffsWorkLen(rsWhole(c[2]), rsWhole(c[3]))); float64(got) != num(c[9]) {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "smoothing.tsv", "savgol_filter_work_len") {
		if got := must(SavgolFilterWorkLen(rsWhole(c[2]), rsWhole(c[3]))); float64(got) != num(c[9]) {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "smoothing.tsv", "savgol_filter") {
		spec := SavgolSpec[float64]{rsWhole(c[2]), rsWhole(c[3]), rsWhole(c[4]), num(c[5])}
		e := rsList(c[9])
		out := make([]float64, len(e))
		must(SavgolFilter(rsList(c[7]), spec, rsEdge(c[6]), 0, out, work))
		rsClose(t, out, e, 1e-12, c[1])
	}
	for _, c := range rsRows(t, "smoothing.tsv", "savgol_filter_u") {
		spec := SavgolSpec[float64]{rsWhole(c[2]), rsWhole(c[3]), rsWhole(c[4]), num(c[5])}
		e := rsList(c[9])
		out, std := make([]float64, len(e)), make([]float64, len(e))
		must(SavgolFilterU(rsList(c[7]), spec, rsEdge(c[6]), 0, rsList(c[8]), out, std, work))
		rsClose(t, std, e, 1e-13, c[1])
	}
}

// Given a cubic, when SavgolFilter runs with the polynomial edge, then the ends are exact.
func TestSavgolPolynomialEdge(t *testing.T) {
	x := make([]float64, 20)
	for i := range x {
		v := float64(i) * 0.25
		x[i] = v*v*v - 2*v + 1
	}
	out, work := make([]float64, 20), make([]float64, 100)
	spec := SavgolSpec[float64]{7, 3, 0, 0.25}
	must(SavgolFilter(x, spec, EdgePolynomial, 0, out, work))
	rsClose(t, out, x, 1e-9, "cubic")
	_, err := SavgolFilter(x[:4], spec, EdgePolynomial, 0, out, work)
	rsInvalid(t, err, "x")
	_, err = SavgolFilter(x, SavgolSpec[float64]{6, 3, 0, 1}, EdgeReflect, 0, out, work)
	rsInvalid(t, err, "window")
}

// Given the rows of smoothing.tsv, when the Gaussian functions run, then they agree with
// the tolerance of the Rust test.
func TestGaussianReference(t *testing.T) {
	for _, c := range rsRows(t, "smoothing.tsv", "gaussian_kernel") {
		e := rsList(c[9])
		k := make([]float64, len(e))
		must(GaussianKernel(num(c[2]), rsWhole(c[3]), num(c[4]), k))
		rsClose(t, k, e, 1e-14, c[1])
	}
	for _, c := range rsRows(t, "smoothing.tsv", "gaussian_kernel_len") {
		if got := must(GaussianKernelLen(num(c[2]), num(c[4]))); float64(got) != num(c[9]) {
			t.Fatal(c[1], got)
		}
	}
	for _, c := range rsRows(t, "smoothing.tsv", "gaussian_filter_1d") {
		e := rsList(c[9])
		k, out := make([]float64, 64), make([]float64, len(e))
		must(GaussianFilter1d(rsList(c[7]), num(c[2]), rsWhole(c[3]), num(c[4]), rsEdge(c[6]), 0, k, out))
		rsClose(t, out, e, 1e-13, c[1])
	}
	for _, c := range rsRows(t, "smoothing.tsv", "gaussian_filter_1d_u") {
		e := rsList(c[9])
		spec := GaussianSpec[float64]{[]float64{num(c[2])}, []uint{rsWhole(c[3])}, num(c[4])}
		k, out, std := make([]float64, 64), make([]float64, len(e)), make([]float64, len(e))
		must(GaussianFilter1dU(rsList(c[7]), spec, rsEdge(c[6]), 0, rsList(c[8]), k, out, std))
		rsClose(t, std, e, 1e-13, c[1])
	}
	for _, fn := range []string{"gaussian_filter_2d", "gaussian_filter_3d"} {
		for _, c := range rsRows(t, "smoothing.tsv", fn) {
			p := strings.Split(c[8], "|")
			var shape []int
			for _, s := range strings.Split(p[0], ",") {
				shape = append(shape, int(rsWhole(s)))
			}
			var order []uint
			for _, s := range strings.Split(p[2], ",") {
				order = append(order, rsWhole(s))
			}
			spec := GaussianSpec[float64]{list(p[1]), order, num(p[3])}
			x, e := rsList(c[7]), rsList(c[9])
			k, work, out := make([]float64, 64), make([]float64, len(x)), make([]float64, len(x))
			if len(shape) == 2 {
				must(GaussianFilter2d(x, [2]int{shape[0], shape[1]}, spec, rsEdge(c[6]), 0, k, work, out))
			} else {
				must(GaussianFilter3d(x, [3]int{shape[0], shape[1], shape[2]}, spec, rsEdge(c[6]), 0, k, work, out))
			}
			rsClose(t, out, e, 1e-13, c[1])
		}
	}
}

// Given invalid arguments, when a Gaussian function runs, then it names the first bad argument.
func TestGaussianInvalidInput(t *testing.T) {
	k, out := make([]float64, 64), make([]float64, 8)
	_, err := GaussianKernel(0.0, 0, 3.0, k)
	rsInvalid(t, err, "sigma")
	_, err = GaussianKernel(1.0, 3, 3.0, k)
	rsInvalid(t, err, "order")
	_, err = GaussianFilter1d([]float64{1, 2}, 1.0, 0, 3.0, EdgePolynomial, 0, k, out)
	rsInvalid(t, err, "edge")
	_, err = GaussianFilter1d([]float64{1, 2}, 1.0, 0, 3.0, EdgeReflect, 0, k[:3], out)
	rsInvalid(t, err, "kernel")
}
