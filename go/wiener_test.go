package conv

import (
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

// assertAs converts v to X and fails loudly when it is not an X.
func assertAs[X any](v any) X {
	r, ok := v.(X)
	if !ok {
		panic("wiener_test: unexpected sample type")
	}
	return r
}

func requireWiener(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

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
	wantCounts(t, "wiener f64", replayFloat(t, "wiener_deconvolve", wienerCase[float64, Real[float64]], wienerCase[float64, Complex[float64]]), 18, 9, 9)
	wantCounts(t, "wiener f32", replayFloat(t, "wiener_deconvolve", wienerCase[float32, Real[float32]], wienerCase[float32, Complex[float32]]), 18, 9, 9)
}

func TestWienerDeconvolveRecoveryIncreasingSnrAndZeroKernel(t *testing.T) {
	x, y, k := reals(signal(64, 0.31)...), make([]rf, 64), reals(1, 0.5, 0.25)
	for i := range y {
		for j, v := range k {
			y[i].Value += v.Value * x[(i+len(x)-j)%len(x)].Value
		}
	}
	out, sc := make([]rf, len(y)+1), make([]Complex[float64], must(WienerScratchLen(uint(len(y)))))
	previous := math.Inf(1)
	for _, snr := range []float64{1, 10, 100, 1e4, 1e12} {
		requireWiener(t, must(WienerDeconvolve(y, k, snr, out, sc)) == uint(len(y)), "length")
		var d float64
		for i, v := range x {
			delta := out[i].Value - v.Value
			d += delta * delta
		}
		requireWiener(t, d <= previous, "increasing SNR", snr, d, previous)
		previous = d
	}
	requireWiener(t, math.Sqrt(previous) <= 1e-6*norm(outputsOf[float64](x)), "recovery")
	out[len(y)].Value = 7
	requireWiener(t, must(WienerDeconvolve(y, reals(0, 0, 0), 100, out, sc)) == uint(len(y)), "zero length")
	requireWiener(t, reflect.DeepEqual(out[:len(y)], make([]rf, len(y))) && out[len(y)].Value == 7, "zero kernel/tail")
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
		out, sc := slices.Repeat(reals(7), c.no), slices.Repeat([]Complex[float64]{NewComplex(9.0, -2.0)}, c.ns)
		before, bs := append([]rf{}, out...), append([]Complex[float64]{}, sc...)
		_, err := WienerDeconvolve(c.y, c.k, c.snr, out, sc)
		requireWiener(t, invalidName(err, c.name), c.name, err)
		requireWiener(t, reflect.DeepEqual(out, before) && reflect.DeepEqual(sc, bs), "error wrote buffers")
	}
}

func wienerProperties[T Float, S Sample[T, S]](t *testing.T, y, k []S, sc []Complex[T]) {
	t.Helper()
	a, b, doubled, nsr := make([]S, len(y)), make([]S, len(y)), make([]S, len(y)), make([]T, len(y))
	for i, v := range y {
		nsr[i], doubled[i] = T(1)/T(8), v.Scale(T(2))
	}
	_ = must(WienerDeconvolve(y, k, T(8), a, sc))
	_ = must(WienerDeconvolveNsr(y, k, nsr, b, sc))
	requireWiener(t, reflect.DeepEqual(outputsOf[T](a), outputsOf[T](b)), "constant NSR")
	g, g2 := must(TikhonovGcv(y, k, T(8), sc)), must(TikhonovGcv(doubled, k, T(8), sc))
	requireWiener(t, math.Float64bits(float64(g2)) == math.Float64bits(float64(g*T(4))), "GCV scaling")
	var zero S
	g = must(TikhonovGcv(y, []S{zero.FromComplex(NewComplex(T(1), T(0)))}, T(8), sc))
	mean := math.Pow(norm(outputsOf[T](y)), 2) / float64(len(y))
	requireWiener(t, math.Abs(float64(g)-mean) <= 64*float64(epsilon[T]())*mean, "identity GCV", g, mean)
}

// Both data layouts become function, case, kind, param, y, k, out, scratch, error, O, K, scale, X.
func replayWienerRow[T Float, S Sample[T, S]](t *testing.T, c []string, rl bool) {
	t.Helper()
	requireWiener(t, len(c) == 13, "columns", c)
	y, k := samplesOf[T, S](list(c[4]), c[2] == "c"), samplesOf[T, S](list(c[5]), c[2] == "c")
	no, ns := int(usizeOf(c[6])), int(usizeOf(c[7]))
	var zero S
	sentinel := zero.FromComplex(NewComplex(T(7), T(0)))
	out, sc := slices.Repeat([]S{sentinel}, no+1), make([]Complex[T], ns)
	before, bs := append([]S{}, out...), append([]Complex[T]{}, sc...)
	var actual [][2]float64
	var n uint
	var err error
	p := make([]T, len(list(c[3])))
	for i, v := range list(c[3]) {
		p[i] = T(v)
	}
	switch c[0] {
	case "richardson_lucy":
		scratch := slices.Repeat([]Real[T]{{Value: T(7)}}, ns)
		n, err = RichardsonLucy(assertAs[[]Real[T]](y), assertAs[[]Real[T]](k), usizeOf(c[3]), assertAs[[]Real[T]](out[:no]), scratch)
		requireWiener(t, err == nil || reflect.DeepEqual(scratch, slices.Repeat([]Real[T]{{Value: T(7)}}, ns)), "RL error wrote scratch")
	case "wiener_deconvolve_nsr":
		n, err = WienerDeconvolveNsr(y, k, p, out[:no], sc)
	default:
		var g T
		g, err = TikhonovGcv(y, k, p[0], sc)
		actual = [][2]float64{{float64(g), 0}}
	}
	if err == nil && c[0] != "tikhonov_gcv" {
		requireWiener(t, n == uint(len(y)), "length")
		actual = outputsOf[T](out[:n])
	}
	requireWiener(t, reflect.DeepEqual(out[no], sentinel), "tail", c)
	if c[8] != "-" {
		requireWiener(t, invalidName(err, c[8]), c, err)
		requireWiener(t, reflect.DeepEqual(out, before) && reflect.DeepEqual(sc, bs), "error wrote buffers", c)
		return
	}
	requireWiener(t, err == nil, c, err)
	checkWienerBounds[T](t, c, actual, rl)
	if !rl {
		wienerProperties(t, y, k, sc)
	}
}

func checkWienerBounds[T Float](t *testing.T, c []string, actual [][2]float64, rl bool) {
	t.Helper()
	bound := num(c[10]) * (float64(epsilon[T]())*num(c[11]) + float64(minPositive[T]()))
	if rl {
		bound = num(c[10]) * num(c[11])
	}
	for i, col := range []int{9, 12} {
		r := floatRow{factor: []float64{1, 4}[i], scale: make([]float64, len(actual))}
		expected := pairsOf(list(c[col]), c[2] == "c" && c[0] != "tikhonov_gcv")
		requireWiener(t, len(actual) == len(expected), "length", c)
		unit := func(float64) float64 { return bound }
		var report Report
		checks := normChecks
		if rl {
			checks = elemChecks
		}
		requireWiener(t, len(checks(&r, actual, expected, nil, unit, &report, strings.Join(c[:2], " "))) == 0, "bounds", c, actual)
	}
}

func replayWienerData[T Float](t *testing.T) {
	for name, want := range map[string]int{"wiener_nsr": 41, "richardson_lucy": 28} {
		file := name + ".tsv"
		if is32[T]() {
			file = name + "_f32.tsv"
		}
		count := 0
		for _, line := range strings.Split(string(must(os.ReadFile(filepath.Clean("../tests/data/"+file)))), "\n") {
			if line == "" || strings.HasPrefix(line, "#") {
				continue
			}
			c := strings.Split(line, "\t")
			rl := name == "richardson_lucy"
			if rl {
				c = append(append([]string{}, c[:2]...), append([]string{"r"}, c[2:]...)...)
			}
			if c[2] == "c" {
				replayWienerRow[T, Complex[T]](t, c, rl)
			} else {
				replayWienerRow[T, Real[T]](t, c, rl)
			}
			count++
		}
		requireWiener(t, count == want, file, count)
		t.Logf("%s: %d rows, O/X bounds and errors", file, count)
	}
}

func TestWienerDeconvolveNsrTikhonovGcvRichardsonLucyReplays(t *testing.T) {
	replayWienerData[float64](t)
	replayWienerData[float32](t)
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
	found := 0
	re := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"auto", "circular", "direct", "fftconv", "method", "mode", "overlap_add", "stream", "wiener"} {
		text := string(must(os.ReadFile(filepath.Clean("../src/" + module + ".rs"))))
		text, _, _ = strings.Cut(text, "#[cfg(test)]")
		for _, m := range re.FindAllStringSubmatch(text, -1) {
			requireWiener(t, reflect.ValueOf(ports[m[1]]).Kind() == reflect.Func, "missing Go port", m[1])
			found++
		}
	}
	requireWiener(t, len(ports) == 31 && found == 31, "API count", len(ports), found)
}
