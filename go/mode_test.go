package conv

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

type recorder struct{ msgs []string }

func (r *recorder) Errorf(format string, args ...any) {
	r.msgs = append(r.msgs, fmt.Sprintf(format, args...))
}

func logReport(t *testing.T, name string, r Report) {
	t.Helper()
	t.Logf("%s: rows %d, error rows %d, x rows %d, worst %g", name, r.Rows, r.ErrorRows, r.XRows, r.Worst)
}

func wantCounts(t *testing.T, name string, got Report, rows, errRows, xRows int) {
	t.Helper()
	logReport(t, name, got)
	if got.Rows != rows || got.ErrorRows != errRows || got.XRows != xRows {
		t.Errorf("%s: counts %d,%d,%d, want %d,%d,%d", name, got.Rows, got.ErrorRows, got.XRows, rows, errRows, xRows)
	}
}

// Given exact.tsv, when the 7 length helpers replay, then every row passes with the counts of the Rust test.
func TestReplayLengthHelpersReplayTheirRows(t *testing.T) {
	wantCounts(t, "output_len", replayLenMode(t, "output_len", OutputLen), 330, 57, 164)
	wantCounts(t, "fft_len", replayLen2(t, "fft_len", FftLen), 110, 6, 0)
	wantCounts(t, "fft_scratch_len", replayLen2(t, "fft_scratch_len", FftScratchLen), 110, 8, 0)
	wantCounts(t, "oa_block_len", replayLen2(t, "oa_block_len", OaBlockLen), 110, 6, 0)
	wantCounts(t, "oa_scratch_len", replayLen2(t, "oa_scratch_len", OaScratchLen), 110, 7, 0)
	wantCounts(t, "stream_scratch_len", replayLen2(t, "stream_scratch_len", StreamScratchLen), 110, 8, 0)
	wantCounts(t, "wiener_scratch_len", replayLen1(t, "wiener_scratch_len", WienerScratchLen), 11, 5, 0)
}

func isPow2(n uint) bool { return n != 0 && n&(n-1) == 0 }

// Given small lengths, when the helpers run, then they follow their definitions.
func TestOutputLenLengthsFollowTheirDefinitions(t *testing.T) {
	for nx := uint(1); nx < 40; nx++ {
		for nk := uint(1); nk < 40; nk++ {
			full := nx + nk - 1
			if v, err := OutputLen(nx, nk, ModeFull); v != full || err != nil {
				t.Fatalf("full(%d,%d) = %d, %v", nx, nk, v, err)
			}
			if v, err := OutputLen(nx, nk, ModeSame); v != nx || err != nil {
				t.Fatalf("same(%d,%d) = %d, %v", nx, nk, v, err)
			}
			l := must(FftLen(nx, nk))
			if !isPow2(l) || l < full || l >= 2*full {
				t.Fatalf("FftLen(%d,%d) = %d", nx, nk, l)
			}
			if v, err := FftScratchLen(nx, nk); v != 2*l+l/2 || err != nil {
				t.Fatalf("FftScratchLen(%d,%d) = %d, %v", nx, nk, v, err)
			}
			b := must(OaBlockLen(nx, nk))
			if !isPow2(b) || b < nk || b > l {
				t.Fatalf("OaBlockLen(%d,%d) = %d", nx, nk, b)
			}
			if v, err := OaScratchLen(nx, nk); v != 2*b+b/2 || err != nil {
				t.Fatalf("OaScratchLen(%d,%d) = %d, %v", nx, nk, v, err)
			}
		}
	}
}

func windowIs(t *testing.T, nx, nk uint, mode Mode, start, length uint) {
	t.Helper()
	s, n, err := window(nx, nk, mode)
	if s != start || n != length || err != nil {
		t.Errorf("window(%d,%d,%v) = %d,%d,%v; want %d,%d", nx, nk, mode, s, n, err, start, length)
	}
}

func invalidName(err error, name string) bool {
	var e *InvalidInputError
	return errors.As(err, &e) && e.Name == name
}

// Given modes, when window runs, then it returns the start and length of the Rust unit test.
func TestOutputLenWindows(t *testing.T) {
	windowIs(t, 10, 4, ModeFull, 0, 13)
	windowIs(t, 10, 4, ModeSame, 1, 10)
	windowIs(t, 10, 5, ModeSame, 2, 10)
	windowIs(t, 10, 4, ModeValid, 3, 7)
	windowIs(t, 3, 7, ModeSame, 3, 3)
	if _, err := OutputLen(3, 7, ModeValid); !invalidName(err, "nk") {
		t.Errorf("valid with nk > nx: %v", err)
	}
	if _, err := OutputLen(math.MaxUint, 2, ModeFull); !errors.Is(err, ErrNoValue) {
		t.Errorf("overflow: %v", err)
	}
	if v, err := OutputLen(math.MaxUint, 1, ModeFull); v != math.MaxUint || err != nil {
		t.Errorf("max: %d, %v", v, err)
	}
}

// Given bad lengths, when the helpers run, then they give the errors of the Rust unit test.
func TestFftLenChecksAndOverflow(t *testing.T) {
	if _, err := FftLen(math.MaxUint, 1); !errors.Is(err, ErrNoValue) {
		t.Errorf("FftLen overflow: %v", err)
	}
	if _, err := OutputLen(0, 3, ModeFull); !invalidName(err, "nx") {
		t.Errorf("nx 0: %v", err)
	}
	if _, err := OutputLen(5, 0, ModeFull); !invalidName(err, "nk") {
		t.Errorf("nk 0: %v", err)
	}
	if _, err := StreamScratchLen(1, 0); !invalidName(err, "block") {
		t.Errorf("block 0: %v", err)
	}
	// Keep FftLen representable while 8*nk or its next power of two overflows.
	for _, nk := range []uint{math.MaxUint/8 + 1, math.MaxUint/16 + 2} {
		want := must(FftLen(1, nk))
		if v, err := OaBlockLen(1, nk); err != nil || v != want {
			t.Errorf("OaBlockLen(1,%d) fallback: %d, %v; want %d", nk, v, err, want)
		}
	}
}

// Given the types, when String runs, then it gives the fixture texts, and the decoders agree.
func TestModeMethodStrings(t *testing.T) {
	for _, s := range []string{"full", "same", "valid"} {
		if modeOf(s).String() != s {
			t.Errorf("mode %s", s)
		}
	}
	for _, s := range []string{"direct", "fft", "overlap_add"} {
		if methodName(methodOf(s)) != s {
			t.Errorf("method %s", s)
		}
	}
	if Mode(9).String() != "unknown" || Method(9).String() != "unknown" || modeOf("-") != ModeFull {
		t.Error("unknown values")
	}
	if fileOf[float64]() != "values.tsv" || fileOf[float32]() != "values_f32.tsv" {
		t.Error("fileOf")
	}
	if len(rows[float64]()) == 0 || len(rows[float32]()) == 0 {
		t.Error("float rows are empty")
	}
}

func guardRow(o float64) floatRow {
	return floatRow{
		function: "f", caseName: "c", kind: "r", mode: "full", param: "-", x: []float64{1},
		k: []float64{1}, o: []float64{o}, tol: "elem", factor: 4, scale: []float64{1},
	}
}

func echo(scale float64) func(Case[Real[float64]]) ([]Real[float64], error) {
	return func(Case[Real[float64]]) ([]Real[float64], error) { return []Real[float64]{{Value: 3 * scale}}, nil }
}

// Given a function that returns o*(1+1e-6), when the replay checks it, then the row fails and the message starts with failed rows.
func TestReplayRejectsWrongResults(t *testing.T) {
	rows := []floatRow{guardRow(3)}
	good := &recorder{}
	if rep := replayRows(good, "f", rows, echo(1), nil); len(good.msgs) != 0 || rep.Rows != 1 {
		t.Errorf("exact result rejected: %v", good.msgs)
	}
	bad := &recorder{}
	replayRows(bad, "f", rows, echo(1+1e-6), nil)
	if len(bad.msgs) != 1 || !strings.HasPrefix(bad.msgs[0], "failed rows") {
		t.Errorf("wrong result accepted: %v", bad.msgs)
	}
	none := &recorder{}
	replayRows(none, "g", rows, echo(1), nil)
	if len(none.msgs) != 1 || !strings.HasPrefix(none.msgs[0], "no rows") {
		t.Errorf("missing function accepted: %v", none.msgs)
	}
	wrongErr := &recorder{}
	replayExact(wrongErr, "fft_len", func([]string) (string, error) { return "1", nil })
	if len(wrongErr.msgs) != 1 || !strings.HasPrefix(wrongErr.msgs[0], "failed rows") {
		t.Errorf("wrong exact function accepted: %v", wrongErr.msgs)
	}
}
