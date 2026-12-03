package conv

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func wienerCase[T Float, S Sample[T, S]](c Case[S]) ([]S, error) {
	size, err := WienerScratchLen(uint(len(c.X)))
	if err != nil {
		size = must(WienerScratchLen(1))
	}
	out := make([]S, c.Out)
	n, err := WienerDeconvolve(c.X, c.K, T(num(c.Param)), out, make([]Complex[T], size))
	return out[:n], err
}

func TestWienerDeconvolveReplays(t *testing.T) {
	r := replayFloat(t, "wiener_deconvolve", wienerCase[float64, Real[float64]], wienerCase[float64, Complex[float64]])
	wantCounts(t, "wiener_deconvolve f64", r, 18, 9, 9)
	t.Logf("f64: %+v", r)
	r = replayFloat(t, "wiener_deconvolve", wienerCase[float32, Real[float32]], wienerCase[float32, Complex[float32]])
	wantCounts(t, "wiener_deconvolve f32", r, 18, 9, 9)
	t.Logf("f32: %+v", r)
}

func wienerObservation() (x, y, k []rf) {
	x, y, k = make([]rf, 64), make([]rf, 64), reals(1, 0.5, 0.25)
	for i := range x {
		x[i].Value = math.Sin(0.31*float64(i)) + 0.25*math.Cos(1.7*float64(i))
	}
	for i := range y {
		for j, v := range k {
			y[i].Value += v.Value * x[(i+len(x)-j)%len(x)].Value
		}
	}
	return x, y, k
}

func wienerDistance(a, b []rf) float64 {
	var d float64
	for i := range a {
		v := a[i].Value - b[i].Value
		d += v * v
	}
	return d
}

func TestWienerDeconvolveRecoveryAndIncreasingSnr(t *testing.T) {
	x, y, k := wienerObservation()
	out, sc := make([]rf, len(x)), make([]Complex[float64], must(WienerScratchLen(uint(len(y)))))
	if n := must(WienerDeconvolve(y, k, 1e12, out, sc)); n != uint(len(x)) {
		t.Fatal(n)
	}
	if math.Sqrt(wienerDistance(out, x)) > 1e-6*norm(outputsOf[float64](x)) {
		t.Fatal("recovery error")
	}
	previous := math.Inf(1)
	for _, snr := range []float64{1, 10, 100, 1e4} {
		must(WienerDeconvolve(y, k, snr, out, sc))
		d := wienerDistance(out, x)
		if d > previous {
			t.Fatalf("snr %g: %g > %g", snr, d, previous)
		}
		previous = d
	}
}

func TestWienerDeconvolveZeroKernelPreservesTail(t *testing.T) {
	_, y, _ := wienerObservation()
	out := make([]rf, len(y)+1)
	for i := range out {
		out[i].Value = 7
	}
	sc := make([]Complex[float64], must(WienerScratchLen(uint(len(y)))))
	if n := must(WienerDeconvolve(y, reals(0, 0, 0), 100, out, sc)); n != uint(len(y)) {
		t.Fatal(n)
	}
	for _, v := range out[:len(y)] {
		if math.Abs(v.Value) > 0 {
			t.Fatal(v)
		}
	}
	if math.Float64bits(out[len(y)].Value) != math.Float64bits(7) {
		t.Fatal("tail changed")
	}
}

func TestWienerDeconvolveInputRulesBeforeWriting(t *testing.T) {
	v := reals(1, 1, 1, 1)
	for _, c := range []struct {
		y, k   []rf
		snr    float64
		no, ns int
		name   string
	}{
		{nil, nil, 0, 0, 0, "y"},
		{v[:3], nil, 0, 0, 0, "y"},
		{v, nil, 0, 0, 0, "k"},
		{v[:1], v, 0, 0, 0, "k"},
		{v, v, 0, 0, 0, "snr"},
		{v, v, -1, 0, 0, "snr"},
		{v, v, math.NaN(), 0, 0, "snr"},
		{v, v, math.Inf(1), 0, 0, "snr"},
		{v, v, math.Inf(-1), 0, 0, "snr"},
		{v, v, 1, 3, 0, "out"},
		{v, v, 1, 4, 9, "scratch"},
	} {
		out, sc := make([]rf, c.no), make([]Complex[float64], c.ns)
		for i := range out {
			out[i].Value = 7
		}
		for i := range sc {
			sc[i] = NewComplex(9.0, -2.0)
		}
		before, bs := append([]rf{}, out...), append([]Complex[float64]{}, sc...)
		_, err := WienerDeconvolve(c.y, c.k, c.snr, out, sc)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != c.name {
			t.Fatalf("%s: %v", c.name, err)
		}
		if !reflect.DeepEqual(out, before) || !reflect.DeepEqual(sc, bs) {
			t.Fatal("error wrote buffers")
		}
	}
}

func wienerData(t *testing.T, name string) [][]string {
	t.Helper()
	data := must(os.ReadFile(filepath.Clean("../tests/data/" + name)))
	var rows [][]string
	for _, line := range strings.Split(string(data), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func wienerProperties[T Float, S Sample[T, S]](t *testing.T, y, k []S, sc []Complex[T]) {
	t.Helper()
	a, b := make([]S, len(y)), make([]S, len(y))
	nsr := make([]T, len(y))
	for i := range nsr {
		nsr[i] = T(1) / T(8)
	}
	must(WienerDeconvolve(y, k, T(8), a, sc))
	must(WienerDeconvolveNsr(y, k, nsr, b, sc))
	if !reflect.DeepEqual(outputsOf[T](a), outputsOf[T](b)) {
		t.Fatal("constant NSR differs")
	}
	g := must(TikhonovGcv(y, k, T(8), sc))
	doubled := make([]S, len(y))
	for i, v := range y {
		doubled[i] = v.Scale(T(2))
	}
	g2 := must(TikhonovGcv(doubled, k, T(8), sc))
	if math.Float64bits(float64(g2)) != math.Float64bits(float64(g*T(4))) {
		t.Fatal("GCV scaling")
	}
	var zero S
	identity := []S{zero.FromComplex(NewComplex(T(1), T(0)))}
	g = must(TikhonovGcv(y, identity, T(8), sc))
	var energy float64
	for _, v := range y {
		a := float64(v.Modulus())
		energy += a * a
	}
	mean := energy / float64(len(y))
	if math.Abs(float64(g)-mean) > 64*float64(epsilon[T]())*mean {
		t.Fatal("identity GCV", g, mean)
	}
}

func replayWienerNsr[T Float, S Sample[T, S]](t *testing.T, c []string) {
	t.Helper()
	if len(c) != 13 {
		t.Fatal("bad NSR columns")
	}
	y, k := samplesOf[T, S](list(c[4]), c[2] == "c"), samplesOf[T, S](list(c[5]), c[2] == "c")
	param := list(c[3])
	p := make([]T, len(param))
	for i, v := range param {
		p[i] = T(v)
	}
	no := int(usizeOf(c[6]))
	out, sc := make([]S, no+1), make([]Complex[T], usizeOf(c[7]))
	var zero S
	sentinel := zero.FromComplex(NewComplex(T(7), T(0)))
	for i := range out {
		out[i] = sentinel
	}
	var actual []float64
	var err error
	if c[0] == "wiener_deconvolve_nsr" {
		var n uint
		n, err = WienerDeconvolveNsr(y, k, p, out[:no], sc)
		if err == nil {
			if n != uint(len(y)) {
				t.Fatal("length", n)
			}
			actual = wienerFlatten[T](out[:n], c[2] == "c")
		}
	} else {
		var g T
		g, err = TikhonovGcv(y, k, p[0], sc)
		actual = []float64{float64(g)}
	}
	if !reflect.DeepEqual(out[no], sentinel) {
		t.Fatal("tail changed")
	}
	if c[8] != "-" {
		if !errorMatches("InvalidInput:"+c[8], err) {
			t.Fatal(c[1], err)
		}
		for _, v := range out {
			if !reflect.DeepEqual(v, sentinel) {
				t.Fatal("error wrote out")
			}
		}
		for _, v := range sc {
			if v != (Complex[T]{}) {
				t.Fatal("error wrote scratch")
			}
		}
		return
	}
	if err != nil {
		t.Fatal(c[1], err)
	}
	bound := num(c[10]) * (float64(epsilon[T]())*num(c[11]) + float64(minPositive[T]()))
	wienerBounds(t, actual, c, []int{9, 12}, bound, false)
	wienerProperties(t, y, k, sc)
}

func replayWienerData[T Float](t *testing.T) {
	t.Helper()
	name := "wiener_nsr.tsv"
	if is32[T]() {
		name = "wiener_nsr_f32.tsv"
	}
	rows := wienerData(t, name)
	for _, c := range rows {
		if c[2] == "c" {
			replayWienerNsr[T, Complex[T]](t, c)
		} else {
			replayWienerNsr[T, Real[T]](t, c)
		}
	}
	if len(rows) != 41 {
		t.Fatal("NSR replay count", len(rows))
	}
	t.Logf("%s: %d rows, O/X bounds, errors and properties", name, len(rows))
}

func TestWienerDeconvolveNsrTikhonovGcvReplays(t *testing.T) {
	replayWienerData[float64](t)
	replayWienerData[float32](t)
}

func richardsonProperties[T Float](t *testing.T, y, k, out []Real[T], iterations uint) {
	t.Helper()
	same := make([]Real[T], len(y))
	must(RichardsonLucy(y, []Real[T]{{Value: T(1)}}, iterations, same, make([]Real[T], 2*len(y))))
	if !reflect.DeepEqual(same, y) {
		t.Fatal("identity")
	}
	positive := k[0].Value > T(0)
	var sy, so float64
	for i, v := range out {
		if !isFinite(v.Value) || v.Value < 0 {
			t.Fatal("negative result")
		}
		positive = positive && y[i].Value > T(0)
		sy += float64(y[i].Value)
		so += float64(v.Value)
	}
	if positive && math.Abs(so-sy) > 64*float64(len(y))*float64(epsilon[T]())*sy {
		t.Fatal("flux", so, sy)
	}
}

func replayRichardson[T Float](t *testing.T) {
	t.Helper()
	name := "richardson_lucy.tsv"
	if is32[T]() {
		name = "richardson_lucy_f32.tsv"
	}
	rows := wienerData(t, name)
	for _, c := range rows {
		if len(c) != 12 {
			t.Fatal("bad RL columns")
		}
		y, k := samplesOf[T, Real[T]](list(c[3]), false), samplesOf[T, Real[T]](list(c[4]), false)
		no, ns := int(usizeOf(c[5])), int(usizeOf(c[6]))
		out, sc := make([]Real[T], no+1), make([]Real[T], ns)
		for i := range out {
			out[i].Value = T(7)
		}
		for i := range sc {
			sc[i].Value = T(7)
		}
		n, err := RichardsonLucy(y, k, usizeOf(c[2]), out[:no], sc)
		if out[no].Value != T(7) {
			t.Fatal("RL tail")
		}
		if c[7] != "-" {
			if !errorMatches("InvalidInput:"+c[7], err) {
				t.Fatal(c[1], err)
			}
			for _, v := range out {
				if v.Value != T(7) {
					t.Fatal("RL error wrote out")
				}
			}
			for _, v := range sc {
				if v.Value != T(7) {
					t.Fatal("RL error wrote scratch")
				}
			}
			continue
		}
		if err != nil || n != uint(len(y)) {
			t.Fatal(c[1], n, err)
		}
		actual := make([]float64, n)
		for i, v := range out[:n] {
			actual[i] = float64(v.Value)
		}
		wienerBounds(t, actual, c, []int{8, 11}, num(c[9])*num(c[10]), true)
		richardsonProperties(t, y, k, out[:n], usizeOf(c[2]))
	}
	if len(rows) != 28 {
		t.Fatal("RL replay count", len(rows))
	}
	t.Logf("%s: %d rows, O/X bounds, errors and properties", name, len(rows))
}

func TestRichardsonLucyReplays(t *testing.T) {
	replayRichardson[float64](t)
	replayRichardson[float32](t)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"output_len": OutputLen, "fft_len": FftLen, "fft_scratch_len": FftScratchLen,
		"oa_block_len": OaBlockLen, "oa_scratch_len": OaScratchLen, "stream_scratch_len": StreamScratchLen, "wiener_scratch_len": WienerScratchLen,
		"method_cost": MethodCost, "choose_method": ChooseMethod,
		"convolve": Convolve[float64, rf], "correlate": Correlate[float64, rf],
		"fftconvolve": Fftconvolve[float64, rf], "fftcorrelate": Fftcorrelate[float64, rf],
		"circular_convolve": CircularConvolve[float64, rf], "circular_correlate": CircularCorrelate[float64, rf],
		"circular_convolve_2d": CircularConvolve2d[float64, rf], "circular_correlate_2d": CircularCorrelate2d[float64, rf],
		"oaconvolve": Oaconvolve[float64, rf], "oacorrelate": Oacorrelate[float64, rf],
		"overlap_save": ComputeOverlapSave[float64, rf], "direct_fir": ComputeDirectFir[float64, rf],
		"convolve_auto": ConvolveAuto[float64, rf], "correlate_auto": CorrelateAuto[float64, rf],
		"convolve_batch": ConvolveBatch[float64, rf], "correlate_batch": CorrelateBatch[float64, rf],
		"convolve_axis": ConvolveAxis[float64, rf], "correlate_axis": CorrelateAxis[float64, rf],
		"wiener_deconvolve": WienerDeconvolve[float64, rf], "wiener_deconvolve_nsr": WienerDeconvolveNsr[float64, rf],
		"tikhonov_gcv": TikhonovGcv[float64, rf], "richardson_lucy": RichardsonLucy[float64],
	}
	found := map[string]bool{}
	re := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"auto", "circular", "direct", "fftconv", "method", "mode", "overlap_add", "stream", "wiener"} {
		text := string(must(os.ReadFile(filepath.Clean("../src/" + module + ".rs"))))
		text, _, _ = strings.Cut(text, "#[cfg(test)]")
		for _, m := range re.FindAllStringSubmatch(text, -1) {
			found[m[1]] = true
		}
	}
	for name, f := range ports {
		if !found[name] || reflect.ValueOf(f).Kind() != reflect.Func {
			t.Error("invalid port", name)
		}
	}
	for name := range found {
		if _, ok := ports[name]; !ok {
			t.Error("missing Go port", name)
		}
	}
	if len(ports) != 31 || len(found) != 31 {
		t.Fatal("API count", len(ports), len(found))
	}
}

func wienerBounds(t *testing.T, actual []float64, c []string, columns []int, bound float64, maximum bool) {
	t.Helper()
	for i, col := range columns {
		expected := list(c[col])
		if len(actual) != len(expected) {
			t.Fatal("output length")
		}
		var d float64
		for j, v := range actual {
			delta := v - expected[j]
			if maximum {
				d = math.Max(d, math.Abs(delta))
			} else {
				d += delta * delta
			}
		}
		if !maximum {
			d = math.Sqrt(d)
		}
		factor := 1.0
		if i == 1 {
			factor = 4
		}
		if !(d <= factor*bound) {
			t.Fatalf("%s %s: error %g bound %g", c[0], c[1], d, factor*bound)
		}
	}
}

func wienerFlatten[T Float, S Sample[T, S]](v []S, complexKind bool) []float64 {
	out := make([]float64, 0, 2*len(v))
	for _, s := range v {
		z := s.ToComplex()
		out = append(out, float64(z.Re))
		if complexKind {
			out = append(out, float64(z.Im))
		}
	}
	return out
}
