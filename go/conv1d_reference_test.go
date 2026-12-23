package conv

import (
	"context"
	"math"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
	"time"
)

// Runtime comparison with the Rust reference; no generated fixture is changed.
const measuredReference = `
use ricemath_conv::{Complex,Mode};
use ricemath_conv::uncertainty::*;
macro_rules! run {
 ($t:ty) => {{
 let x:Vec<$t>=(0..73).map(|i| (i%11) as $t-4.25).collect();
 let k:Vec<$t>=(0..5).map(|i| i as $t-1.5).collect();
 let sx:Vec<$t>=(0..73).map(|i| (i%3+1) as $t/16.0).collect();
 let sk:Vec<$t>=(0..5).map(|i| (i%2+1) as $t/32.0).collect();
 for (mi,m) in [Mode::Full,Mode::Same,Mode::Valid].into_iter().enumerate() {
 for fi in 0..8 {
 if fi>=6 && mi!=0 {continue}
 let n=if fi>=6 {x.len()} else {ricemath_conv::output_len(x.len(),k.len(),m).unwrap()};
 let mut o=vec![0.0;n];let mut s=vec![0.0;n];
 let mut w=vec![0.0;2*x.len()+2*k.len()+n];
 let mut sc=vec![Complex::ZERO;ricemath_conv::fft_scratch_len(x.len(),k.len()).unwrap()];
 let sd=StdDevs{std_dev:&sx,std_dev_k:&sk};
 match fi {
 0=>convolve_u(&x,&k,sd,m,&mut o,&mut s,&mut w),
 1=>correlate_u(&x,&k,sd,m,&mut o,&mut s,&mut w),
 2=>fftconvolve_u(&x,&k,sd,m,&mut o,&mut s,&mut w,&mut sc),
 3=>fftcorrelate_u(&x,&k,sd,m,&mut o,&mut s,&mut w,&mut sc),
 4=>oaconvolve_u(&x,&k,sd,m,&mut o,&mut s,&mut w,&mut sc),
 5=>oacorrelate_u(&x,&k,sd,m,&mut o,&mut s,&mut w,&mut sc),
 6=>circular_convolve_u(&x,&k,sd,&mut o,&mut s,&mut w),
 _=>circular_correlate_u(&x,&k,sd,&mut o,&mut s,&mut w)
 }.unwrap();
 for i in 0..n {println!("{} {} {} {} {} {}",stringify!($t),fi,mi,i,o[i],s[i]);}
 }
 }
 }};
}
fn main(){run!(f64);run!(f32);}
`

func referenceOutput(t *testing.T) string {
	t.Helper()
	root := filepath.Dir(repoPath(t, "Cargo.toml"))
	if _, err := exec.LookPath("cargo"); err != nil {
		t.Skip("Rust reference requires cargo")
	}
	dir := t.TempDir()
	src := filepath.Join(dir, "reference.rs")
	if err := os.WriteFile(src, []byte(measuredReference), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	//nolint:gosec // Arguments are fixed build options and a private test temporary directory.
	build := exec.CommandContext(ctx, "cargo", "build", "--offline", "--locked", "-j", "2", "--lib", "--target-dir", dir)
	build.Dir = root
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatalf("build reference: %v\n%s", err, out)
	}
	binary := filepath.Join(dir, "reference")
	//nolint:gosec // Arguments refer only to this test source and its local build artifacts.
	compile := exec.CommandContext(ctx, "rustc", "--edition=2024", src, "--extern", "ricemath_conv="+filepath.Join(dir, "debug", "libricemath_conv.rlib"), "-L", "dependency="+filepath.Join(dir, "debug", "deps"), "-o", binary)
	if out, err := compile.CombinedOutput(); err != nil {
		t.Fatalf("compile reference: %v\n%s", err, out)
	}
	//nolint:gosec // The executable was compiled above from the fixed test source in a private temporary directory.
	out, err := exec.CommandContext(ctx, binary).Output()
	if err != nil {
		t.Fatal(err)
	}
	return string(out)
}

func compareReference[T Float](t *testing.T, fields [][]string, kind string) {
	t.Helper()
	forms := measuredForms[T]()
	for fi, f := range forms {
		for mi, m := range []Mode{ModeFull, ModeSame, ModeValid} {
			if f.circular && mi != 0 {
				continue
			}
			x, k := make([]Real[T], 73), make([]Real[T], 5)
			sd := StdDevs[T]{StdDev: make([]Real[T], 73), StdDevK: make([]Real[T], 5)}
			for i := range x {
				x[i].Value = T(float64(i%11) - 4.25)
				sd.StdDev[i].Value = T(float64(i%3+1) / 16)
			}
			for i := range k {
				k[i].Value = T(float64(i) - 1.5)
				sd.StdDevK[i].Value = T(float64(i%2+1) / 32)
			}
			n := must(OutputLen(73, 5, m))
			if f.circular {
				n = 73
			}
			o, s, w := make([]Real[T], n), make([]Real[T], n), make([]Real[T], 2*73+2*5+int(n))
			sc := make([]Complex[T], must(FftScratchLen(73, 5)))
			if _, err := f.measured(x, k, sd, m, o, s, w, sc); err != nil {
				t.Fatal(err)
			}
			count := 0
			for _, r := range fields {
				if r[0] != kind || r[1] != strconv.Itoa(fi) || r[2] != strconv.Itoa(mi) {
					continue
				}
				i := must(strconv.Atoi(r[3]))
				for j, got := range []T{o[i].Value, s[i].Value} {
					want := num(r[j+4])
					tol := 1e-12
					if kind == "f32" {
						tol = 2e-5
					}
					if math.Abs(float64(got)-want) > tol*(1+math.Abs(want)) {
						t.Fatalf("%s/%s/%s/%d: %g vs %g", kind, f.name, m, i, got, want)
					}
				}
				count++
			}
			if count != int(n) {
				t.Fatalf("%s/%s: %d rows, want %d", kind, f.name, count, n)
			}
		}
	}
}

func TestOneDimensionalRustReference(t *testing.T) {
	var fields [][]string
	for line := range strings.Lines(referenceOutput(t)) {
		r := strings.Fields(line)
		if len(r) != 6 {
			t.Fatalf("reference row: %q", line)
		}
		fields = append(fields, r)
	}
	compareReference[float64](t, fields, "f64")
	compareReference[float32](t, fields, "f32")
}
