package conv

// Fixture reader, decoders and replay helper: the Go port of tests/common/mod.rs.
// replayExact runs one exact function over its rows of exact.tsv; replayFloat runs a
// float function over the rows of values.tsv (float64) or values_f32.tsv (float32).
// Every check collects its failures; the helper reports them in one t.Errorf that starts
// with "failed rows". Route O: elem:K needs |y-o| <= K (eps scale + tiny) per finite o;
// norm:K needs the 2-norm of y-o over the finite o within K (eps scale + tiny); a
// non-finite o needs the same IEEE class in y. Route X (column xr): |y-xr| <= bound +
// |xr-o|. Route P is in the test files.

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conv-rust/go/internal/fixture"
)

type reporter interface {
	Errorf(format string, args ...any)
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func usizeOf(field string) uint {
	v, err := strconv.ParseUint(field, 10, 64)
	if err != nil {
		panic(fmt.Sprintf("bad usize %q: %v", field, err))
	}
	return uint(v)
}

func modeOf(field string) Mode {
	switch field {
	case "full", "-":
		return ModeFull
	case "same":
		return ModeSame
	case "valid":
		return ModeValid
	}
	panic(fmt.Sprintf("bad mode %q", field))
}

func methodOf(field string) Method {
	switch field {
	case "direct":
		return MethodDirect
	case "fft":
		return MethodFft
	case "overlap_add":
		return MethodOverlapAdd
	}
	panic(fmt.Sprintf("bad method %q", field))
}

func methodName(m Method) string { return m.String() }

func fileOf[T Float]() string {
	if mantissaDigits[T]() == 53 {
		return "values.tsv"
	}
	return "values_f32.tsv"
}

func num(field string) float64 { return must(strconv.ParseFloat(field, 64)) }

func list(field string) []float64 {
	if field == "empty" {
		return nil
	}
	parts := strings.Split(field, ",")
	out := make([]float64, len(parts))
	for i, p := range parts {
		out[i] = num(p)
	}
	return out
}

func readTable(name string) *fixture.Table {
	return must(fixture.Read(filepath.Join("..", "tests", "fixtures", name)))
}

// floatRow is one data row of a float fixture file.
type floatRow struct {
	function, caseName, kind, mode, param string
	x, k, o, scale                        []float64
	out                                   uint
	err                                   string
	tol                                   string
	factor                                float64
	xr                                    []float64
	hasXr                                 bool
}

func floatRowOf(f []string) floatRow {
	tol, factor, _ := strings.Cut(f[10], ":")
	if f[10] == "-" {
		factor = "0"
	}
	r := floatRow{
		function: f[0], caseName: f[1], kind: f[2], mode: f[3], param: f[4],
		x: list(f[5]), k: list(f[6]), out: usizeOf(f[7]), tol: tol, factor: num(factor),
	}
	if f[8] != "-" {
		r.err = f[8]
	}
	if f[9] != "-" {
		r.o = list(f[9])
	}
	if f[11] != "-" {
		r.scale = list(f[11])
	}
	if f[12] != "-" {
		r.xr, r.hasXr = list(f[12]), true
	}
	return r
}

// rows reads every data row of the float fixture file of the type T.
func rows[T Float]() []floatRow {
	tab := readTable(fileOf[T]())
	want := "function,case,kind,mode,param,x,k,out,error,o,tol,scale,xr"
	if strings.Join(tab.Columns, ",") != want {
		panic(fileOf[T]() + ": column line")
	}
	out := make([]floatRow, len(tab.Rows))
	for i, f := range tab.Rows {
		out[i] = floatRowOf(f)
	}
	return out
}

// exactRow is one data row of exact.tsv.
type exactRow struct {
	function, args, err, value, x string
}

func exactRows() []exactRow {
	tab := readTable("exact.tsv")
	if strings.Join(tab.Columns, ",") != "function,args,error,value,x" {
		panic("exact.tsv: column line")
	}
	out := make([]exactRow, len(tab.Rows))
	for i, f := range tab.Rows {
		out[i] = exactRow{f[0], f[1], f[2], f[3], f[4]}
	}
	return out
}

// Report says what a replay did.
type Report struct {
	Rows, ErrorRows, XRows int
	// Worst is the largest route O error in units of eps scale + tiny (0 for exact functions).
	Worst float64
}

func errorMatches(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(got, &e) && e.Name == name
	}
	return errors.Is(got, ErrNoValue)
}

func finish(t reporter, function string, rep Report, failures []string) Report {
	if rep.Rows == 0 {
		t.Errorf("no rows of %s", function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d failed rows:\n%s", function, len(failures), strings.Join(failures, "\n"))
	}
	return rep
}

// replayExact replays every exact row of function through f (args in, result text out).
func replayExact(t reporter, function string, f func(args []string) (string, error)) Report {
	var rep Report
	var failures []string
	for _, r := range exactRows() {
		if r.function != function {
			continue
		}
		rep.Rows++
		got, err := f(strings.Split(r.args, ","))
		at := fmt.Sprintf("exact.tsv %s(%s)", function, r.args)
		switch {
		case r.err != "-":
			rep.ErrorRows++
			if !errorMatches(r.err, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %q, %v", at, r.err, got, err))
			}
		case err != nil:
			failures = append(failures, fmt.Sprintf("%s: unexpected error %v", at, err))
		default:
			failures = append(failures, exactChecks(at, got, r, &rep)...)
		}
	}
	return finish(t, function, rep, failures)
}

func exactChecks(at, got string, r exactRow, rep *Report) []string {
	var failures []string
	if got != r.value {
		failures = append(failures, fmt.Sprintf("%s: route O: got %q, oracle %q", at, got, r.value))
	}
	if r.x != "-" {
		rep.XRows++
		if got != r.x {
			failures = append(failures, fmt.Sprintf("%s: route X: got %q, independent %q", at, got, r.x))
		}
	}
	return failures
}

// replayLen2 replays a helper of two lengths.
func replayLen2(t reporter, function string, f func(a, b uint) (uint, error)) Report {
	return replayExact(t, function, func(a []string) (string, error) {
		v, err := f(usizeOf(a[0]), usizeOf(a[1]))
		return strconv.FormatUint(uint64(v), 10), err
	})
}

// replayLen1 replays a helper of one length.
func replayLen1(t reporter, function string, f func(a uint) (uint, error)) Report {
	return replayExact(t, function, func(a []string) (string, error) {
		v, err := f(usizeOf(a[0]))
		return strconv.FormatUint(uint64(v), 10), err
	})
}

// replayLenMode replays a helper of two lengths and a mode.
func replayLenMode(t reporter, function string, f func(a, b uint, m Mode) (uint, error)) Report {
	return replayExact(t, function, func(a []string) (string, error) {
		v, err := f(usizeOf(a[0]), usizeOf(a[1]), modeOf(a[2]))
		return strconv.FormatUint(uint64(v), 10), err
	})
}

// Case is the decoded input of a float row in the sample type S.
type Case[S any] struct {
	X, K  []S
	Mode  Mode
	Out   uint
	Param string
}

func samplesOf[T Float, S Sample[T, S]](v []float64, complexKind bool) []S {
	var zero S
	out := make([]S, 0, len(v))
	if complexKind {
		for i := 0; i+1 < len(v); i += 2 {
			out = append(out, zero.FromComplex(NewComplex(T(v[i]), T(v[i+1]))))
		}
		return out
	}
	for _, a := range v {
		out = append(out, zero.FromComplex(NewComplex(T(a), T(0))))
	}
	return out
}

func pairsOf(v []float64, complexKind bool) [][2]float64 {
	var out [][2]float64
	if complexKind {
		for i := 0; i+1 < len(v); i += 2 {
			out = append(out, [2]float64{v[i], v[i+1]})
		}
		return out
	}
	for _, a := range v {
		out = append(out, [2]float64{a, 0})
	}
	return out
}

func within(err, bound float64) bool { return err <= bound }

// norm is the 2-norm of a list of differences, without overflow of the squares.
func norm(d [][2]float64) float64 {
	m := 0.0
	for _, p := range d {
		m = math.Max(m, math.Max(math.Abs(p[0]), math.Abs(p[1])))
	}
	if m <= 0 || math.IsInf(m, 0) || math.IsNaN(m) {
		return m
	}
	s := 0.0
	for _, p := range d {
		s += (p[0]/m)*(p[0]/m) + (p[1]/m)*(p[1]/m)
	}
	return m * math.Sqrt(s)
}

func diff(a, b [2]float64) [2]float64 { return [2]float64{a[0] - b[0], a[1] - b[1]} }

func fin(v [2]float64) bool {
	return !math.IsNaN(v[0]) && !math.IsInf(v[0], 0) && !math.IsNaN(v[1]) && !math.IsInf(v[1], 0)
}

func sameClass(y, o [2]float64, complexKind bool) bool {
	switch {
	case complexKind:
		return !fin(y)
	case math.IsNaN(o[0]):
		return math.IsNaN(y[0])
	}
	return math.Float64bits(y[0]) == math.Float64bits(o[0])
}

// floatChecks checks one float row against its outputs y (route O, then route X).
func floatChecks[T Float](r floatRow, y [][2]float64, rep *Report, at string) []string {
	complexKind := r.kind == "c"
	o := pairsOf(r.o, complexKind)
	if len(y) != len(o) {
		return []string{fmt.Sprintf("%s: %d outputs, expected %d", at, len(y), len(o))}
	}
	var failures []string
	for i := range y {
		if !fin(o[i]) && !sameClass(y[i], o[i], complexKind) {
			failures = append(failures, fmt.Sprintf("%s: output %d: got %v, expected class %v", at, i, y[i], o[i]))
		}
	}
	var xr [][2]float64
	if r.hasXr {
		rep.XRows++
		xr = pairsOf(r.xr, complexKind)
	}
	unit := func(s float64) float64 { return float64(epsilon[T]())*s + float64(minPositive[T]()) }
	if r.tol == "elem" {
		return append(failures, elemChecks(r, y, o, xr, unit, rep, at)...)
	}
	return append(failures, normChecks(r, y, o, xr, unit, rep, at)...)
}

func elemChecks(r floatRow, y, o, xr [][2]float64, unit func(float64) float64, rep *Report, at string) []string {
	var failures []string
	for i := range y {
		if !fin(o[i]) {
			continue
		}
		bound := r.factor * unit(r.scale[i])
		e := norm([][2]float64{diff(y[i], o[i])})
		rep.Worst = math.Max(rep.Worst, e/unit(r.scale[i]))
		if !within(e, bound) {
			failures = append(failures, fmt.Sprintf("%s: route O: output %d: got %v, oracle %v, error %e, bound %e", at, i, y[i], o[i], e, bound))
		}
		if xr != nil {
			lim := bound + norm([][2]float64{diff(xr[i], o[i])})
			if !within(norm([][2]float64{diff(y[i], xr[i])}), lim) {
				failures = append(failures, fmt.Sprintf("%s: route X: output %d: got %v, x %v", at, i, y[i], xr[i]))
			}
		}
	}
	return failures
}

func normChecks(r floatRow, y, o, xr [][2]float64, unit func(float64) float64, rep *Report, at string) []string {
	var failures []string
	var d, dx, dy [][2]float64
	for i := range o {
		if !fin(o[i]) {
			continue
		}
		d = append(d, diff(y[i], o[i]))
		if xr != nil {
			dx = append(dx, diff(xr[i], o[i]))
			dy = append(dy, diff(y[i], xr[i]))
		}
	}
	bound := r.factor * unit(r.scale[0])
	e := norm(d)
	rep.Worst = math.Max(rep.Worst, e/unit(r.scale[0]))
	if !within(e, bound) {
		failures = append(failures, fmt.Sprintf("%s: route O: norm error %e, bound %e", at, e, bound))
	}
	if xr != nil && !within(norm(dy), bound+norm(dx)) {
		failures = append(failures, fmt.Sprintf("%s: route X: norm %e", at, norm(dy)))
	}
	return failures
}

func outputsOf[T Float, S Sample[T, S]](v []S) [][2]float64 {
	out := make([][2]float64, len(v))
	for i, s := range v {
		c := s.ToComplex()
		out[i] = [2]float64{float64(c.Re), float64(c.Im)}
	}
	return out
}

func runRow[T Float](r floatRow, fr func(Case[Real[T]]) ([]Real[T], error), fc func(Case[Complex[T]]) ([]Complex[T], error)) ([][2]float64, error) {
	if r.kind == "c" {
		if fc == nil {
			panic("no complex function")
		}
		v, err := fc(Case[Complex[T]]{samplesOf[T, Complex[T]](r.x, true), samplesOf[T, Complex[T]](r.k, true), modeOf(r.mode), r.out, r.param})
		return outputsOf[T](v), err
	}
	if fr == nil {
		panic("no real function")
	}
	v, err := fr(Case[Real[T]]{samplesOf[T, Real[T]](r.x, false), samplesOf[T, Real[T]](r.k, false), modeOf(r.mode), r.out, r.param})
	return outputsOf[T](v), err
}

// replayRows checks the given rows of function; replayFloat reads them from the fixture.
func replayRows[T Float](t reporter, function string, all []floatRow, fr func(Case[Real[T]]) ([]Real[T], error), fc func(Case[Complex[T]]) ([]Complex[T], error)) Report {
	var rep Report
	var failures []string
	for _, r := range all {
		if r.function != function {
			continue
		}
		rep.Rows++
		at := fmt.Sprintf("%s %s(%s, %s, %s)", fileOf[T](), function, r.caseName, r.mode, r.param)
		got, err := runRow[T](r, fr, fc)
		switch {
		case r.err != "":
			rep.ErrorRows++
			if !errorMatches(r.err, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, r.err, err))
			}
		case err != nil:
			failures = append(failures, fmt.Sprintf("%s: unexpected error %v", at, err))
		default:
			failures = append(failures, floatChecks[T](r, got, &rep, at)...)
		}
	}
	return finish(t, function, rep, failures)
}

// replayFloat replays every row of function of the fixture file of T through fr (real
// rows) and fc (complex rows); a nil function must have no row of its kind.
func replayFloat[T Float](t *testing.T, function string, fr func(Case[Real[T]]) ([]Real[T], error), fc func(Case[Complex[T]]) ([]Complex[T], error)) Report {
	t.Helper()
	return replayRows(t, function, rows[T](), fr, fc)
}
