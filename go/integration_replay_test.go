package conv

import (
	"math"
	"strings"
	"testing"
)

func integrationFixtureFunction[T Float](f measured1D[T]) string {
	switch f.name {
	case "direct", "volume":
		return "convolve"
	case "fft":
		return "fftconvolve"
	case "oa":
		return "oaconvolve"
	case "circular", "circularvolume":
		return "circular_convolve"
	case "circularcorrelate":
		return "circular_correlate"
	default:
		return f.name
	}
}

// Given generated real fixture rows, measured variants retain ordinary bits and
// oracle bounds. Nonzero errors are also checked against an independent scatter
// variance on finite, moderately scaled inputs; extreme rows still check values.
func integrationMeasuredFixtures[T Float](t *testing.T) {
	t.Helper()
	all := rows[T]()
	for _, f := range measuredForms[T]() {
		t.Run(f.name, func(t *testing.T) {
			count, variances := 0, 0
			for ri := range all {
				r := &all[ri]
				if r.function != integrationFixtureFunction(f) || r.kind != "r" {
					continue
				}
				x, k := samplesOf[T, Real[T]](r.x, false), samplesOf[T, Real[T]](r.k, false)
				m := modeOf(r.mode)
				sc := make([]Complex[T], 0)
				if len(x) > 0 && len(k) > 0 {
					sc = make([]Complex[T], must(FftScratchLen(uint(len(x)), uint(len(k)))))
				}
				plain, out, std := make([]Real[T], r.out), make([]Real[T], r.out), make([]Real[T], r.out)
				work := make([]Real[T], 2*len(x)+2*len(k)+int(r.out))
				n, err := f.plain(x, k, m, plain, sc)
				sd := StdDevs[T]{StdDev: []Real[T]{{}}, StdDevK: []Real[T]{{}}}
				got, measuredErr := f.measured(x, k, sd, m, out, std, work, sc)
				if r.err != "" {
					expected := r.err
					if f.name == "circularvolume" && r.caseName == "k-longer" {
						expected = "InvalidInput:k_shape"
					}
					if !errorMatches(expected, measuredErr) {
						t.Fatalf("%s: %v", r.caseName, measuredErr)
					}
					count++
					continue
				}
				if err != nil || measuredErr != nil || n != got {
					t.Fatal(r.caseName, n, got, err, measuredErr)
				}
				integrationValueBits(t, plain[:n], out[:n])
				var rep Report
				// FFT route X spreads nonfinite inputs globally; direct circular
				// sums deliberately keep them local. Route O and value bits still apply.
				if !integrationModerate(r.xr) && !integrationModerate(r.x, r.k) {
					r.hasXr = false
				}
				if faults := floatChecks[T](&r, outputsOf[T](out[:n]), &rep, r.caseName); len(faults) != 0 {
					t.Fatal(faults)
				}
				count++
				if !integrationModerate(r.x, r.k) {
					continue
				}
				integrationFixtureVariance(t, f, m, x, k, plain[:n], out, std, work, sc)
				variances++
			}
			if count == 0 || variances == 0 {
				t.Fatal("missing fixture replay", count, variances)
			}
			t.Logf("%s: %d value/error rows; %d finite moderate variance rows", fileOf[T](), count, variances)
		})
	}
}

// Compare variances before sqrt: FFT roundoff near zero scales with total
// variance, and taking a square root magnifies that error. The 64*eps*log2(N)
// norm bound covers the three variance convolutions without a fixed std cutoff.
func integrationFixtureVariance[T Float](t *testing.T, f measured1D[T], m Mode, x, k, plain, out, std, work []Real[T], sc []Complex[T]) {
	t.Helper()
	sd := volumeStdDevs[T](len(x), len(k))
	must(f.measured(x, k, sd, m, out, std, work, sc))
	integrationValueBits(t, plain, out[:len(plain)])
	want := varianceDefinition(f, x, k, sd, m)
	var total float64
	for _, v := range want {
		total += v
	}
	bound := 64 * float64(epsilon[T]()) * math.Max(1, math.Log2(float64(len(x)+len(k)))) * total
	for i, v := range want {
		got := float64(std[i].Value)
		if math.IsNaN(got) || math.Abs(got*got-v) > bound {
			t.Fatalf("%s variance %d: %g vs %g, bound %g", f.name, i, got*got, v, bound)
		}
	}
	zero := StdDevs[T]{StdDev: []Real[T]{{}}, StdDevK: []Real[T]{{}}}
	must(f.measured(x, k, zero, m, out, std, work, sc))
	for _, v := range std[:len(plain)] {
		if v.Value != 0 {
			t.Fatal("zero input errors gave nonzero uncertainty")
		}
	}
}

func integrationModerate(parts ...[]float64) bool {
	for _, part := range parts {
		for _, v := range part {
			if math.IsNaN(v) || math.IsInf(v, 0) || math.Abs(v) > 1e6 {
				return false
			}
		}
	}
	return true
}

func integrationValueBits[T Float](t *testing.T, plain, measured []Real[T]) {
	t.Helper()
	for i, v := range plain {
		if math.Float64bits(float64(v.Value)) != math.Float64bits(float64(measured[i].Value)) {
			t.Fatalf("ordinary-output bits changed at %d", i)
		}
	}
}

func TestCompleteMeasuredFixtureFloat64(t *testing.T) { integrationMeasuredFixtures[float64](t) }
func TestCompleteMeasuredFixtureFloat32(t *testing.T) { integrationMeasuredFixtures[float32](t) }

// Given generated NSR and GCV rows, measured calls preserve ordinary values and
// the original O/X tolerances; independent-column and derivative checks live in
// TestAdvancedDeconvolutionFloat64/Float32 and TestOneDimensionalRustReference.
func integrationRecoveryFixtures[T Float](t *testing.T) {
	t.Helper()
	name := "wiener_nsr"
	if is32[T]() {
		name += "_f32"
	}
	count := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/"+name+".tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		if c[2] != "r" || c[8] != "-" {
			continue
		} // Measured APIs accept real samples; errors are tested separately.
		y, k := samplesOf[T, Real[T]](list(c[4]), false), samplesOf[T, Real[T]](list(c[5]), false)
		p := make([]T, len(list(c[3])))
		for i, v := range list(c[3]) {
			p[i] = T(v)
		}
		sc := make([]Complex[T], must(WienerScratchLen(uint(len(y)))))
		work := make([]Real[T], 2*len(y))
		out, std, plain := make([]Real[T], len(y)), make([]Real[T], len(y)), make([]Real[T], len(y))
		sd := []Real[T]{{Value: T(0.001)}}
		var actual [][2]float64
		if c[0] == "wiener_deconvolve_nsr" {
			must(WienerDeconvolveNsr(y, k, p, plain, sc))
			must(WienerDeconvolveNsrU(y, k, p, sd, out, std, work, sc))
			integrationValueBits(t, plain, out)
			actual = outputsOf[T](out)
		} else {
			score := must(TikhonovGcv(y, k, p[0], sc))
			got, u, err := TikhonovGcvU(y, k, p[0], sd, work, sc)
			if err != nil || math.Float64bits(float64(score)) != math.Float64bits(float64(got)) || u < 0 {
				t.Fatal(got, u, err)
			}
			actual = [][2]float64{{float64(got), 0}}
		}
		checkWienerBounds[T](t, c, actual, false)
		count++
	}
	if count == 0 {
		t.Fatal("no recovery fixture rows")
	}
	t.Logf("%s: %d measured recovery fixture rows", name, count)
}

func TestCompleteRecoveryFixtureFloat64(t *testing.T) { integrationRecoveryFixtures[float64](t) }
func TestCompleteRecoveryFixtureFloat32(t *testing.T) { integrationRecoveryFixtures[float32](t) }

// Given the generated Wiener inputs, measured output retains O/X bounds and
// ordinary bits, including error rows. The independent Rust uncertainty values
// are checked at runtime by TestOneDimensionalRustReference, not stored as state.
func integrationWienerFixtures[T Float](t *testing.T) {
	t.Helper()
	count := 0
	for ri, rs := 0, rows[T](); ri < len(rs); ri++ {
		r := &rs[ri]
		if r.function != "wiener_deconvolve" || r.kind != "r" {
			continue
		}
		y, k := samplesOf[T, Real[T]](r.x, false), samplesOf[T, Real[T]](r.k, false)
		scratch := make([]Complex[T], 0)
		if n := uint(len(y)); n > 0 && n&(n-1) == 0 {
			scratch = make([]Complex[T], must(WienerScratchLen(n)))
		}
		plain, out, std := make([]Real[T], r.out), make([]Real[T], r.out), make([]Real[T], r.out)
		work := make([]Real[T], 2*len(y))
		n, err := WienerDeconvolve(y, k, T(num(r.param)), plain, scratch)
		got, measuredErr := WienerDeconvolveU(y, k, T(num(r.param)), []Real[T]{{Value: T(0.001)}}, out, std, work, scratch)
		if r.err != "" {
			if !errorMatches(r.err, measuredErr) {
				t.Fatal(r.caseName, measuredErr)
			}
		} else {
			if err != nil || measuredErr != nil || got != n {
				t.Fatal(r.caseName, err, measuredErr)
			}
			integrationValueBits(t, plain[:n], out[:n])
			var report Report
			if faults := floatChecks[T](&r, outputsOf[T](out[:n]), &report, r.caseName); len(faults) != 0 {
				t.Fatal(faults)
			}
		}
		count++
	}
	if count == 0 {
		t.Fatal("no Wiener fixture rows")
	}
	t.Logf("%s: %d measured Wiener rows", fileOf[T](), count)
}

func TestCompleteWienerFixtureFloat64(t *testing.T) { integrationWienerFixtures[float64](t) }
func TestCompleteWienerFixtureFloat32(t *testing.T) { integrationWienerFixtures[float32](t) }
