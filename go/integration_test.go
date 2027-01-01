package conv

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

// Normalize snake_case mechanically; only the two stream convenience calls
// have different Go names. Precision suffixes are C ABI specializations of Go generics.
func integrationGoName(name string) string {
	name = strings.TrimSuffix(name, "_f32")
	if name == "overlap_save" || name == "direct_fir" {
		name = "compute_" + name
	}
	var out strings.Builder
	for _, word := range strings.Split(name, "_") {
		out.WriteString(strings.ToUpper(word[:1]) + word[1:])
	}
	return out.String()
}

func integrationExports(t *testing.T) map[string]bool {
	t.Helper()
	names := make(map[string]bool)
	files := must(filepath.Glob("*.go"))
	for _, path := range files {
		if strings.HasSuffix(path, "_test.go") {
			continue
		}
		file := must(parser.ParseFile(token.NewFileSet(), path, nil, 0))
		for _, decl := range file.Decls {
			if fn, ok := decl.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
				names[fn.Name.Name] = true
			}
		}
	}
	return names
}

func integrationCFunctions(header string) []string {
	cfn := regexp.MustCompile(`(?m)^(?:int32_t|const char \*)\s*rm_conv_([a-z0-9_]+)\(`)
	declared := make(map[string]bool)
	for _, fn := range cfn.FindAllStringSubmatch(header, -1) {
		declared[fn[1]] = true
	}
	var names []string
	for name := range declared {
		// The forms of this language come with its own task. Only exclude a
		// second form when its plain C function is declared too.
		if (strings.HasSuffix(name, "_ratio") && declared[strings.TrimSuffix(name, "_ratio")]) ||
			(strings.HasSuffix(name, "_i64") && declared[strings.TrimSuffix(name, "_i64")]) {
			continue
		}
		names = append(names, name)
	}
	slices.Sort(names)
	return names
}

// Given new C forms, coverage defers only forms with a declared plain function.
func TestReferenceNumberFormsRequirePlainFunction(t *testing.T) {
	header := `int32_t rm_conv_example(void);
int32_t rm_conv_example_f32(void);
int32_t rm_conv_example_ratio(void);
int32_t rm_conv_example_i64(void);
int32_t rm_conv_orphan_ratio(void);
int32_t rm_conv_orphan_i64(void);
int32_t rm_conv_future(void);`
	want := []string{"example", "example_f32", "future", "orphan_i64", "orphan_ratio"}
	if got := integrationCFunctions(header); !slices.Equal(got, want) {
		t.Fatalf("C reference functions: %v, want %v", got, want)
	}
}

func integrationReferenceAPI(t *testing.T) map[string]string {
	t.Helper()
	names := make(map[string]string)
	// Public modules come from lib.rs, not a persisted or hand-maintained module inventory.
	modules := regexp.MustCompile(`(?m)^pub mod ([a-z_]+);`)
	functions := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range modules.FindAllSubmatch(repoFile(t, "src/lib.rs"), -1) {
		path := "src/" + string(module[1]) + ".rs"
		source, _, _ := strings.Cut(string(repoFile(t, path)), "#[cfg(test)]")
		for _, fn := range functions.FindAllStringSubmatch(source, -1) {
			names[integrationGoName(fn[1])] = path + ":" + fn[1]
		}
	}
	// Numeric C declarations count, including new helpers and both float precisions.
	// error_kind/error_kind_name encode C return codes; Go exposes typed errors
	// instead (TestErrors). version maps to Version, a Go constant (TestVersion).
	header := string(repoFile(t, "capi/include/ricemath_conv.h"))
	abi := map[string]bool{"error_kind": false, "error_kind_name": false, "version": false}
	for _, name := range integrationCFunctions(header) {
		if _, ok := abi[name]; ok {
			abi[name] = true
			continue
		}
		names[integrationGoName(name)] = "C header:rm_conv_" + name
	}
	for name, seen := range abi {
		if !seen {
			t.Errorf("missing explicit ABI mapping %s", name)
		}
	}
	// Pending parity: the Rust resampling functions that the Go follow-up task
	// adds. Remove this list and the loop when that task lands. The same holds for the
	// Rust smoothing functions (Savitzky-Golay and Gaussian filters).
	for _, name := range []string{"KaiserFilterLen", "KaiserLowpass", "ResampleFourier", "ResampleFourierU", "ResamplePoly", "ResamplePolyKaiser", "ResamplePolyLen", "ResamplePolyU", "Upfirdn", "UpfirdnLen", "UpfirdnU"} {
		delete(names, name)
	}
	for _, name := range []string{"SavgolCoeffsWorkLen", "SavgolFilterWorkLen", "SavgolCoeffs", "SavgolFilter", "SavgolFilterU", "GaussianKernelLen", "GaussianKernel", "GaussianFilter1d", "GaussianFilter1dU", "GaussianFilter2d", "GaussianFilter3d"} {
		delete(names, name)
	}
	// The same holds for the Rust baseline functions.
	for _, name := range []string{"BaselineTwoRanges", "BaselinePolynomial", "BaselineAslsWorkLen", "BaselineAsls", "BaselineBlank", "BaselineBlankU"} {
		delete(names, name)
	}
	// The same holds for the Rust peak functions.
	for _, name := range []string{"FindPeaksWorkLen", "FindPeaks", "PeakArea", "PeakAreaBaseline", "PeakAreaU", "PeakAreaBaselineU", "PeakResolution", "PeakResolutionU", "NoiseStd", "PeakSnr", "PeakSnrU"} {
		delete(names, name)
	}
	if len(names) == 0 {
		t.Fatal("empty reference inventory")
	}
	return names
}

func integrationMissing(exports map[string]bool, reference map[string]string) []string {
	var missing []string
	for name, source := range reference {
		if !exports[name] {
			missing = append(missing, source+" requires exported Go function "+name)
		}
	}
	slices.Sort(missing)
	return missing
}

// Given the Rust public modules and C header, every numeric API has a Go export.
func TestCompleteReferenceAPI(t *testing.T) {
	exports, reference := integrationExports(t), integrationReferenceAPI(t)
	if missing := integrationMissing(exports, reference); len(missing) != 0 {
		t.Fatal(missing)
	}
	for _, name := range []string{"AmplitudePhase", "CircularConvolve3dU"} {
		if !exports[name] {
			t.Errorf("missing Go uncertainty extension %s", name)
		}
	}
	for from, want := range map[string]string{"convolve_3d_u_f32": "Convolve3dU", "u3_work_len": "U3WorkLen", "overlap_save": "ComputeOverlapSave"} {
		if got := integrationGoName(from); got != want {
			t.Errorf("%s: %s != %s", from, got, want)
		}
	}
	// Exercise the same comparison after an export deletion and an unmapped API addition.
	delete(exports, "ConvolveU")
	reference["FutureHelper"] = "synthetic reference addition"
	if missing := integrationMissing(exports, reference); len(missing) != 2 {
		t.Fatalf("missing mappings escaped detection: %v", missing)
	}
	t.Logf("%d source-derived numeric APIs mapped", len(reference)-1)
}

// Given the reference inventory, each new function documents inputs, units and results.
func TestCompleteUncertaintyDocumentation(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	for name := range integrationReferenceAPI(t) {
		if !strings.Contains(page, "`"+name+"`") {
			t.Errorf("README missing %s", name)
		}
		if !strings.HasSuffix(name, "U") && !strings.Contains(name, "3d") && !strings.Contains(name, "Exact") && name != "UWorkLen" {
			continue
		}
		marker := "### `" + name + "`\n"
		_, section, ok := strings.Cut(page, marker)
		section, _, _ = strings.Cut(section, "\n### ")
		for _, field := range []string{"**Inputs", "**Units", "**Result"} {
			if !ok || !strings.Contains(section, field) {
				t.Errorf("%s missing %s", name, field)
			}
		}
	}
	for _, phrase := range []string{"independent", "per-sample", "first-derivative", "zero amplitude", "ComplexVariance"} {
		if !strings.Contains(page, phrase) {
			t.Errorf("README missing assumption %s", phrase)
		}
	}
}
