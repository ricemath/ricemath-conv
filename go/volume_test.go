package conv

import (
	"errors"
	"math"
	"testing"
)

func TestAdvancedWorkspaceBoundaries(t *testing.T) {
	s, k := [3]uint{2, 3, 4}, [3]uint{1, 2, 3}
	for _, m := range []Mode{ModeFull, ModeSame, ModeValid} {
		n := must(OutputLen3d(s, k, m))
		if w := must(U3WorkLen(s, k, m)); w != 2*24+2*6+n {
			t.Fatal(w, n)
		}
	}
	for _, m := range []Mode{ModeFull, ModeSame, ModeValid} {
		if _, err := OutputLen3d([3]uint{0, 1, 1}, k, m); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	if _, err := OutputLen3d([3]uint{^uint(0), 2, 1}, [3]uint{1, 1, 1}, ModeSame); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if _, err := U3WorkLen([3]uint{^uint(0) / 2, 1, 1}, [3]uint{1, 1, 1}, ModeSame); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

// Given row-major arrays, scatter all pairs independently and compare each mode and circular output.
func checkVolume[T Float](t *testing.T) {
	t.Helper()
	s, ks := [3]uint{2, 3, 4}, [3]uint{2, 2, 3}
	x, k := make([]Real[T], 24), make([]Real[T], 12)
	for i := range x {
		x[i].Value = T(float64(i%7) - 2.25)
	}
	for i := range k {
		k[i].Value = T(float64(i%5)/4 - 0.5)
	}
	for _, m := range []Mode{ModeFull, ModeSame, ModeValid} {
		for _, circ := range []bool{false, true} {
			o := [3]uint{}
			start := [3]uint{}
			for a := range 3 {
				var werr error
				start[a], o[a], werr = window(s[a], ks[a], m)
				if werr != nil {
					t.Fatal(werr)
				}
				if circ {
					start[a], o[a] = 0, s[a]
				}
			}
			n := o[0] * o[1] * o[2]
			plain, out, std := make([]Real[T], n+1), make([]Real[T], n+1), make([]Real[T], n+1)
			out[n].Value, std[n].Value = 99, 99
			work := make([]Real[T], 2*len(x)+2*len(k)+int(n))
			run := func(sd StdDevs[T]) (uint, error) {
				if circ {
					return CircularConvolve3dU(x, s, k, ks, sd, out, std, work)
				}
				return Convolve3dU(x, s, k, ks, sd, m, out, std, work)
			}
			if circ {
				if _, err := CircularConvolve3d[T](x, s, k, ks, plain); err != nil {
					t.Fatal(err)
				}
			} else {
				if _, err := Convolve3d[T](x, s, k, ks, m, plain); err != nil {
					t.Fatal(err)
				}
			}
			{
				sd := volumeStdDevs[T](len(x), len(k))
				if got, err := run(sd); err != nil || got != n {
					t.Fatal(got, err)
				}
				want, v := scatterVolume(x, k, s, ks, start, o, sd, circ, n)
				for i := range int(n) {
					if math.Float64bits(float64(out[i].Value)) != math.Float64bits(float64(plain[i].Value)) {
						t.Fatal("value bits", i)
					}
					if math.Abs(float64(out[i].Value)-want[i]) > 1e-5 || math.Abs(float64(std[i].Value)-math.Sqrt(v[i])) > 1e-5 {
						t.Fatal("scatter mismatch", i)
					}
				}
			}
		}
	}
}
func TestAdvancedVolumeFloat64(t *testing.T) { checkVolume[float64](t) }
func TestAdvancedVolumeFloat32(t *testing.T) { checkVolume[float32](t) }

func scatterVolume[T Float](x, k []Real[T], s, ks, start, o [3]uint, sd StdDevs[T], circ bool, n uint) (want, v []float64) {
	want, v = make([]float64, n), make([]float64, n)
	for i, a := range x {
		for j, b := range k {
			ix, jx := uint(i), uint(j)
			p := [3]uint{ix/(s[1]*s[2]) + jx/(ks[1]*ks[2]), ix/s[2]%s[1] + jx/ks[2]%ks[1], ix%s[2] + jx%ks[2]}
			good := true
			for axis := range 3 {
				switch {
				case circ:
					p[axis] %= s[axis]
				case p[axis] < start[axis] || p[axis]-start[axis] >= o[axis]:
					good = false
				default:
					p[axis] -= start[axis]
				}
			}
			if !good {
				continue
			}
			at := (p[0]*o[1]+p[1])*o[2] + p[2]
			av, bv, sx, sk := float64(a.Value), float64(b.Value), float64(sdAt(sd.StdDev, i)), float64(sdAt(sd.StdDevK, j))
			want[at] += av * bv
			v[at] += sx*sx*bv*bv + av*av*sk*sk + sx*sx*sk*sk
		}
	}
	return want, v
}

func volumeStdDevs[T Float](nx, nk int) StdDevs[T] {
	sd := StdDevs[T]{StdDev: make([]Real[T], nx), StdDevK: make([]Real[T], nk)}
	for i := range sd.StdDev {
		sd.StdDev[i].Value = T(float64(i%3+1) / 32)
	}
	for i := range sd.StdDevK {
		sd.StdDevK[i].Value = T(float64(i%2+1) / 64)
	}
	return sd
}

// Given invalid shapes and short buffers, errors name the first unusable argument.
func TestAdvancedVolumeInputBoundaries(t *testing.T) {
	x, k := reals(1, 2, 3, 4), reals(1, 2)
	s, ks := [3]uint{1, 2, 2}, [3]uint{1, 1, 2}
	for _, tc := range []struct {
		x, k  []rf
		s, ks [3]uint
		m     Mode
		no    int
		name  string
	}{
		{nil, k, s, ks, ModeFull, 10, "x"},
		{x, k, [3]uint{0, 2, 2}, ks, ModeFull, 10, "shape"},
		{x, k, [3]uint{^uint(0), 2, 2}, ks, ModeFull, 10, "shape"},
		{x, nil, s, ks, ModeFull, 10, "k"},
		{x, k, s, [3]uint{1, 1, 3}, ModeFull, 10, "k_shape"},
		{x, k, s, [3]uint{2, 1, 1}, ModeValid, 10, "k"},
		{x, k, s, ks, ModeFull, 1, "out"},
	} {
		o := make([]rf, tc.no)
		_, err := Convolve3d[float64](tc.x, tc.s, tc.k, tc.ks, tc.m, o)
		if uErrName(t, err) != tc.name {
			t.Fatal(tc.name, err)
		}
	}
	if _, err := CircularConvolve3d[float64](x, s, k, [3]uint{2, 1, 1}, make([]rf, 4)); uErrName(t, err) != "k_shape" {
		t.Fatal(err)
	}
}
