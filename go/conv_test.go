package conv

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conv-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for line := range strings.SplitSeq(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if strings.TrimPrefix(line, "version = ") != `"`+Version+`"` {
				t.Fatalf("version mismatch: %s", line)
			}
			return
		}
	}
	t.Fatal("missing Cargo version")
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "x", Reason: "must not be empty"}
	missing := &NoValueError{Reason: "a length does not fit in usize"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input x: must not be empty"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: a length does not fit in usize"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) {
			t.Fatalf("wrong error behavior: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name, header string
		rows         int
	}{
		{"exact.tsv", "function args error value x", 1991},
		{"values.tsv", "function case kind mode param x k out error o tol scale xr", 702},
		{"values_f32.tsv", "function case kind mode param x k out error o tol scale xr", 702},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.header)) {
				t.Fatalf("wrong table: %d rows, columns %v", len(table.Rows), table.Columns)
			}
			for i, column := range table.Columns {
				if table.Col(column) != i {
					t.Fatalf("wrong column index: %s", column)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureInvalidTables(t *testing.T) {
	for _, content := range []string{"a\tb\n1\n", "a\n1\t2\n", "# no header\n"} {
		path := filepath.Join(t.TempDir(), "invalid.tsv")
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("invalid table accepted")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent.tsv")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-", "invalid"} {
		v, ok, err := fixture.Float(field)
		if field == "invalid" {
			if err == nil {
				t.Fatal("invalid number accepted")
			}
			continue
		}
		if err != nil || ok != (field != "-") {
			t.Fatalf("parse %q: %v, %v", field, ok, err)
		}
		if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) ||
			(field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && math.Float64bits(v) != math.Float64bits(1.25)) {
			t.Fatalf("wrong value for %q", field)
		}
	}
}

func TestFixtureFloatLists(t *testing.T) {
	values, err := fixture.Floats("1.25;inf;-inf;nan", ";")
	if err != nil || len(values) != 4 || math.Float64bits(values[0]) != math.Float64bits(1.25) ||
		!math.IsInf(values[1], 1) || !math.IsInf(values[2], -1) || !math.IsNaN(values[3]) {
		t.Fatalf("wrong list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("absent list has values")
	}
	if _, err := fixture.Floats("1,invalid", ","); err == nil {
		t.Fatal("invalid list accepted")
	}
}
