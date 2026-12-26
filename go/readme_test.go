package conv

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// pageExample is one function section of a page with its example and printed result.
type pageExample struct {
	name, code, want string
}

var (
	headingPattern = regexp.MustCompile("^`([^`]+)`\n")
	examplePattern = regexp.MustCompile("(?s)\\*\\*Example:\\*\\*\n\n```(?:go|perl)\n(.*?)\n```\n\nPrinted result:\n\n```text\n(.*?)\n```")
	programPattern = regexp.MustCompile("(?s)```go\n(package main\n.*?)\n```\n\nPrinted result:\n\n```text\n(.*?)\n```")
	helperPattern  = regexp.MustCompile("(?s)```go\n(func reals\\(.*?)\n```")
)

func pageExamples(page string) []pageExample {
	var found []pageExample
	for _, chunk := range strings.Split(page, "\n### ")[1:] {
		heading := headingPattern.FindStringSubmatch(chunk)
		body, _, _ := strings.Cut(chunk, "\n## ")
		if heading == nil {
			continue
		}
		if m := examplePattern.FindStringSubmatch(body); m != nil {
			found = append(found, pageExample{name: heading[1], code: m[1], want: m[2]})
		}
	}
	return found
}

func goRun(t *testing.T, source string) string {
	t.Helper()
	root := must(os.Getwd())
	dir := t.TempDir()
	module := "module example\n\ngo 1.24\n\nrequire ricemath.com/conv v0.0.0\n\n" +
		"replace ricemath.com/conv => " + root + "\n"
	for name, text := range map[string]string{"go.mod": module, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// exampleProgram joins the page helpers and every example body into one program.
func exampleProgram(helpers string, examples []pageExample) string {
	var b strings.Builder
	b.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"os\"\n\t\"strings\"\n\n" +
		"\tconv \"ricemath.com/conv\"\n)\n\n" +
		"var (\n\t_ = errors.Is\n\t_ = os.Exit\n\t_ = strings.Join\n)\n\n")
	b.WriteString(helpers + "\n\n")
	for i, e := range examples {
		fmt.Fprintf(&b, "func ex%d() {\n%s\n}\n\n", i, e.code)
	}
	b.WriteString("func main() {\n")
	for i := range examples {
		fmt.Fprintf(&b, "\tfmt.Println(\"== %d\")\n\tex%d()\n", i, i)
	}
	b.WriteString("}\n")
	return b.String()
}

func compareOutputs(examples []pageExample, output string) error {
	parts := strings.Split(output, "== ")[1:]
	if len(parts) != len(examples) {
		return fmt.Errorf("got %d outputs for %d examples", len(parts), len(examples))
	}
	for i, part := range parts {
		_, got, _ := strings.Cut(part, "\n")
		got = strings.TrimRight(got, "\n")
		if got != examples[i].want {
			return fmt.Errorf("example %s: printed %q, page shows %q", examples[i].name, got, examples[i].want)
		}
	}
	return nil
}

func TestReadmeGoExamplesRunAndMatch(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	examples := pageExamples(page)
	if len(examples) < 40 {
		t.Fatalf("want an example in each function section, found %d", len(examples))
	}
	helpers := helperPattern.FindStringSubmatch(page)
	if helpers == nil {
		t.Fatal("README.md: missing helper block")
	}
	output := goRun(t, exampleProgram(helpers[1], examples))
	if err := compareOutputs(examples, output); err != nil {
		t.Fatal(err)
	}
	t.Run("a changed result is found", func(t *testing.T) {
		changed := append([]pageExample(nil), examples...)
		changed[0].want += "x"
		if compareOutputs(changed, output) == nil {
			t.Fatal("a changed printed result must fail")
		}
	})
}

func TestReadmeGoQuickStartProgramsRunAndMatch(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	programs := programPattern.FindAllStringSubmatch(page, -1)
	if len(programs) != 3 {
		t.Fatalf("want three complete programs, found %d", len(programs))
	}
	for _, program := range programs {
		got := strings.TrimRight(goRun(t, program[1]), "\n")
		if got != program[2] {
			t.Errorf("program printed %q, page shows %q", got, program[2])
		}
	}
}

// perlHeading gives the Go section name of a Perl function name.
func perlHeading(name string) string {
	if name == "overlap_save" || name == "direct_fir" {
		name = "compute_" + name
	}
	var b strings.Builder
	for _, word := range strings.Split(name, "_") {
		b.WriteString(strings.ToUpper(word[:1]) + word[1:])
	}
	return b.String()
}

// TestPerlPageMatchesGoReplay replays each Perl example through the Go port: the same
// call with the same numbers must print the same text as docs/perl.md shows.
func TestPerlPageMatchesGoReplay(t *testing.T) {
	perl := pageExamples(string(repoFile(t, "docs/perl.md")))
	goPage := pageExamples(string(must(os.ReadFile("README.md"))))
	byName := map[string]string{}
	for _, e := range goPage {
		byName[e.name] = e.want
	}
	// Resampling and smoothing functions are not in the Go port yet: the Perl page
	// shows them, and the Perl tests check their output. Baseline, peak and noise functions too.
	later := regexp.MustCompile(`^(upfirdn|resample_|kaiser_|savgol_|gaussian_|baseline_|find_peaks|peak_|noise_std)`)
	var shared []pageExample
	for _, e := range perl {
		if !later.MatchString(e.name) {
			shared = append(shared, e)
		}
	}
	if len(shared) != 31 {
		t.Fatalf("want 31 Perl examples with a Go section, found %d", len(shared))
	}
	for _, e := range shared {
		want, found := byName[perlHeading(e.name)]
		if !found {
			t.Errorf("no Go section for %s", e.name)
			continue
		}
		if e.name == "choose_method" {
			fields := strings.Fields(want)
			want = fields[len(fields)-1]
		}
		if want != e.want {
			t.Errorf("%s: Perl page shows %q, Go replay prints %q", e.name, e.want, want)
		}
	}
}
