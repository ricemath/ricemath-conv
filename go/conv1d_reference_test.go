package conv

import (
	"context"
	"math"
	"math/big"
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
macro_rules! advanced {
 ($t:ty,$kind:literal) => {{
 let mut k:Vec<$t>=(0..5).map(|i| {let d=i as f64-2.0;(-d*d/2.0).exp() as $t}).collect();
 let sum:f64=k.iter().map(|v| *v as f64).sum();for v in &mut k{*v/=sum as $t;}
 let x:Vec<$t>=(0..64).map(|i| {let mut v=(0.5*(0.2*i as f64).sin()) as $t;if i>=20 && i<30{v+=1.0;}v}).collect();
 let y:Vec<$t>=(0..64).map(|i| {let mut v=0.0;for j in 0..5{v+=k[j]*x[(i+64-j)%64];}v+(0.02*(2.9*(i*i) as f64).sin()) as $t}).collect();
 let sd:Vec<$t>=(0..64).map(|i| (i%4+1) as $t/1000.0).collect();
 let nsr:Vec<$t>=(0..64).map(|i| 0.03+(i%3) as $t/100.0).collect();
 let mut o=vec![0.0;64];let mut u=vec![0.0;64];let mut w=vec![0.0;128];
 let mut sc=vec![Complex::ZERO;ricemath_conv::wiener_scratch_len(64).unwrap()];
 for f in 0..4 {
 let p=match f {
 0=>{wiener_deconvolve_u(&y,&k,20.0,&sd,&mut o,&mut u,&mut w,&mut sc).unwrap();0.0},
 1=>{wiener_deconvolve_nsr_u(&y,&k,&nsr,&sd,&mut o,&mut u,&mut w,&mut sc).unwrap();0.0},
 2=>ricemath_conv::lcurve::tikhonov_lcurve_u(&y,&k,&sd,&mut o,&mut u,&mut w,&mut sc).unwrap(),
 _=>{let(g,s)=tikhonov_gcv_u(&y,&k,0.1,&sd,&mut w,&mut sc).unwrap();o[0]=g;u[0]=s;0.0}
 };
 for i in 0..if f==3{1}else{64} {println!("{} {} {} {} {} {}",$kind,f,p,i,o[i],u[i]);}
 }
 let x:Vec<$t>=(0..24).map(|i| (i%7) as $t-2.25).collect();
 let k:Vec<$t>=(0..12).map(|i| (i%5) as $t/4.0-0.5).collect();
 let sx:Vec<$t>=(0..24).map(|i| (i%3+1) as $t/32.0).collect();
 let sk:Vec<$t>=(0..12).map(|i| (i%2+1) as $t/64.0).collect();
 for (mi,m) in [Mode::Full,Mode::Same,Mode::Valid].into_iter().enumerate(){
 let n=ricemath_conv::volume::output_len_3d([2,3,4],[2,2,3],m).unwrap();
 let mut o=vec![0.0;n];let mut u=vec![0.0;n];
 let mut w=vec![0.0;ricemath_conv::volume::u3_work_len([2,3,4],[2,2,3],m).unwrap()];
 ricemath_conv::volume::convolve_3d_u(&x,[2,3,4],&k,[2,2,3],StdDevs{std_dev:&sx,std_dev_k:&sk},m,&mut o,&mut u,&mut w).unwrap();
 for i in 0..n{println!("{} {} 0 {} {} {}",$kind,mi+4,i,o[i],u[i]);}
 }
 let mut o=vec![0.0;24];ricemath_conv::volume::circular_convolve_3d(&x,[2,3,4],&k,[2,2,3],&mut o).unwrap();
 for i in 0..24{println!("{} 7 0 {} {} 0",$kind,i,o[i]);}
 }};
}
fn main(){
 advanced!(f64,"advanced64");advanced!(f32,"advanced32");
 run!(f64);run!(f32);
 for nk in [31,32,33,70] {
 let x:Vec<i64>=(0..107).map(|i| (i%7-3)*(1_i64<<51)).collect();
 let k:Vec<i64>=(0..nk).map(|i| (i as i64%5-2)*(1_i64<<49)).collect();
 let mut o=vec![0_i128;x.len()+k.len()-1];
 let mut s=vec![0;ricemath_conv::exact::exact_scratch_len(x.len(),k.len()).unwrap()];
 ricemath_conv::exact::convolve_exact(&x,&k,&mut o,&mut s).unwrap();
 for (i,v) in o.iter().enumerate(){println!("i128 {} 0 {} {} 0",nk,i,v);}
 }
}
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
	manifest := "[package]\nname=\"conv-reference\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[[bin]]\nname=\"conv-reference\"\npath=\"reference.rs\"\n[dependencies]\nricemath-conv={path=" + strconv.Quote(root) + "}\n"
	manifestPath := filepath.Join(dir, "Cargo.toml")
	if err := os.WriteFile(manifestPath, []byte(manifest), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	//nolint:gosec // Arguments are fixed offline options and a private temporary test manifest.
	build := exec.CommandContext(ctx, "cargo", "run", "--quiet", "--offline", "-j", "2", "--manifest-path", manifestPath, "--target-dir", filepath.Join(dir, "target"))
	build.Dir = root
	out, err := build.Output()
	if err != nil {
		t.Fatalf("Rust reference: %v", err)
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

func compareExactReference(t *testing.T, fields [][]string) {
	t.Helper()
	count := 0
	for _, nk := range []int{31, 32, 33, 70} {
		x, k := make([]int64, 107), make([]int64, nk)
		for i := range x {
			x[i] = int64(i%7-3) * (1 << 51)
		}
		for i := range k {
			k[i] = int64(i%5-2) * (1 << 49)
		}
		out := make([]Int128, len(x)+len(k)-1)
		scratch := make([]uint64, must(ExactScratchLen(uint(len(x)), uint(len(k)))))
		if _, err := ConvolveExact(x, k, out, scratch); err != nil {
			t.Fatal(err)
		}
		for _, r := range fields {
			if r[0] != "i128" || r[1] != strconv.Itoa(nk) {
				continue
			}
			i := must(strconv.Atoi(r[3]))
			want, ok := new(big.Int).SetString(r[4], 10)
			if !ok || out[i].Big().Cmp(want) != 0 {
				t.Fatalf("exact %d/%d: %v vs %s", nk, i, out[i].Big(), r[4])
			}
			count++
		}
	}
	if count != 4*106+31+32+33+70 {
		t.Fatalf("exact rows: %d", count)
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
	compareExactReference(t, fields)
	compareAdvancedReference[float64](t, fields, "advanced64")
	compareAdvancedReference[float32](t, fields, "advanced32")
}

// Rust reference rows are produced at runtime, never typed or stored as fixtures.
func compareAdvancedReference[T Float](t *testing.T, rows [][]string, kind string) {
	t.Helper()
	y, k := advancedData[T]()
	sc := make([]Complex[T], must(WienerScratchLen(64)))
	var count int
	for fi := range 8 {
		p, o, u, n := advancedReferenceResult[T](t, fi, y, k, sc)
		seen := 0
		for _, r := range rows {
			if r[0] != kind || r[1] != strconv.Itoa(fi) {
				continue
			}
			i := must(strconv.Atoi(r[3]))
			for j, got := range []T{p, o[i].Value, u[i].Value} {
				want := num(r[[]int{2, 4, 5}[j]])
				tol := 5e-10
				if is32[T]() {
					tol = 3e-5
				}
				if math.Abs(float64(got)-want) > tol*(1+math.Abs(want)) {
					t.Fatalf("%s/%d/%d: %g vs %g", kind, fi, i, got, want)
				}
			}
			seen++
		}
		if seen != int(n) {
			t.Fatal(fi, seen, n)
		}
		count += seen
	}
	t.Logf("%s: %d advanced Rust reference rows", kind, count)
}

func advancedReferenceResult[T Float](t *testing.T, fi int, y, k []Real[T], sc []Complex[T]) (T, []Real[T], []Real[T], uint) {
	t.Helper()
	o, u, w := make([]Real[T], 128), make([]Real[T], 128), make([]Real[T], 300)
	p := T(0)
	n := uint(64)
	sd := make([]Real[T], 64)
	for i := range sd {
		sd[i].Value = T(i%4+1) / 1000
	}
	switch {
	case fi < 3:
		p = must(advancedForms[T]()[fi].measured(y, k, sd, o, u, w, sc))
	case fi == 3:
		var err error
		o[0].Value, u[0].Value, err = TikhonovGcvU(y, k, T(0.1), sd, w, sc)
		if err != nil {
			t.Fatal(err)
		}
		n = 1
	default:
		x, k := make([]Real[T], 24), make([]Real[T], 12)
		sx, sk := make([]Real[T], 24), make([]Real[T], 12)
		for i := range x {
			x[i].Value = T(i%7) - 2.25
			sx[i].Value = T(i%3+1) / 32
		}
		for i := range k {
			k[i].Value = T(i%5)/4 - 0.5
			sk[i].Value = T(i%2+1) / 64
		}
		if fi == 7 {
			n = must(CircularConvolve3d[T](x, [3]uint{2, 3, 4}, k, [3]uint{2, 2, 3}, o))
		} else {
			n = must(Convolve3dU(x, [3]uint{2, 3, 4}, k, [3]uint{2, 2, 3}, StdDevs[T]{sx, sk}, Mode(fi-4), o, u, w))
		}
	}
	return p, o, u, n
}
