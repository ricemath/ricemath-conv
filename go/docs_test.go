package conv

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const docsOutputMarker = "<!-- expected output of go/example_test.go -->"

func checkGoExamples(doc, source string) error {
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		return fmt.Errorf("example_test.go: want two docs:start markers")
	}
	var outputs []string
	for _, part := range parts[1:] {
		code, rest, ok := strings.Cut(part, "// docs:end")
		if !ok {
			return fmt.Errorf("example_test.go: missing docs:end")
		}
		lines := strings.Split(strings.TrimRight(code, "\t\n "), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(doc, block) {
			return fmt.Errorf("docs/go.md: missing Go block starting with %q", lines[0])
		}
		_, output, ok := strings.Cut(rest, "// Output:\n")
		if !ok {
			return fmt.Errorf("example_test.go: missing Output block")
		}
		for _, line := range strings.Split(output, "\n") {
			line = strings.TrimPrefix(line, "\t")
			if !strings.HasPrefix(line, "// ") {
				break
			}
			outputs = append(outputs, strings.TrimPrefix(line, "// "))
		}
	}
	_, after, ok := strings.Cut(doc, docsOutputMarker+"\n\n```text\n")
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output marker and text block")
	}
	actual, _, ok := strings.Cut(after, "\n```")
	if !ok {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	got := strings.Split(actual, "\n")
	lineNumber := strings.Count(doc[:len(doc)-len(after)], "\n") + 1
	for i := range max(len(got), len(outputs)) {
		var have, want string
		if i < len(got) {
			have = got[i]
		}
		if i < len(outputs) {
			want = outputs[i]
		}
		if i >= len(got) || i >= len(outputs) || have != want {
			return fmt.Errorf("docs/go.md line %d: output got %q, want %q", lineNumber+i, have, want)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	if err := checkGoExamples(doc, source); err != nil {
		t.Fatal(err)
	}
	t.Run("changed output names its line", func(t *testing.T) {
		before, after, _ := strings.Cut(doc, docsOutputMarker)
		changed := before + docsOutputMarker + strings.Replace(after, "samples=1", "samples=2", 1)
		err := checkGoExamples(changed, source)
		if err == nil || !strings.Contains(err.Error(), "line ") || !strings.Contains(err.Error(), "samples=2") {
			t.Fatalf("changed output must fail with its line: %v", err)
		}
	})
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file := must(parser.ParseFile(token.NewFileSet(), "wiener_test.go", nil, 0))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			value := entry.Value
			switch v := value.(type) {
			case *ast.IndexListExpr:
				value = v.X
			case *ast.IndexExpr:
				value = v.X
			}
			name, ok := value.(*ast.Ident)
			if !ok {
				t.Fatalf("unexpected API map value: %T", value)
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("docs/go.md missing function %s", name.Name)
			}
			return false
		})
	}
	if count != 31 {
		t.Fatalf("want the 31-function API map, found %d entries", count)
	}
}

var readmeSections = []string{"# conv", "## Install", "## Example", "## Functions", "## Errors", "## Accuracy", "## Versions", "## Documentation", "## Licence"}

func firstExample(t *testing.T) (code []string, output []string) {
	t.Helper()
	source := string(must(os.ReadFile("example_test.go")))
	_, part, _ := strings.Cut(source, "// docs:start\n")
	body, rest, ok := strings.Cut(part, "// docs:end")
	if !ok {
		t.Fatal("example_test.go: missing docs:end")
	}
	for _, line := range strings.Split(strings.TrimRight(body, "\t\n "), "\n") {
		code = append(code, strings.TrimPrefix(line, "\t"))
	}
	_, out, _ := strings.Cut(rest, "// Output:\n")
	for _, line := range strings.Split(out, "\n") {
		line = strings.TrimPrefix(line, "\t")
		if !strings.HasPrefix(line, "// ") {
			break
		}
		output = append(output, strings.TrimPrefix(line, "// "))
	}
	return code, output
}

// checkReadmeExample compares the Example section of a README with the first marked example.
func checkReadmeExample(readme string, code, output []string) error {
	_, section, ok := strings.Cut(readme, "\n## Example\n")
	if !ok {
		return fmt.Errorf("README.md: no Example section")
	}
	section, _, _ = strings.Cut(section, "\n## ")
	_, afterGo, ok := strings.Cut(section, "```go\n")
	if !ok {
		return fmt.Errorf("README.md: no go block in Example")
	}
	goBlock, rest, ok := strings.Cut(afterGo, "\n```")
	if !ok {
		return fmt.Errorf("README.md: no go block in Example")
	}
	var have []string
	inMain := false
	for _, line := range strings.Split(goBlock, "\n") {
		switch {
		case line == "func main() {":
			inMain = true
		case inMain && line == "}":
			inMain = false
		case inMain:
			have = append(have, strings.TrimPrefix(line, "\t"))
		}
	}
	if len(have) != len(code) {
		return fmt.Errorf("README.md: example has %d lines, want %d", len(have), len(code))
	}
	for i := range code {
		if have[i] != code[i] {
			return fmt.Errorf("README.md: example line %d is %q, want %q", i+1, have[i], code[i])
		}
	}
	_, text, ok := strings.Cut(rest, "```text\n")
	if !ok {
		return fmt.Errorf("README.md: no text block in Example")
	}
	text, _, _ = strings.Cut(text, "\n```")
	got := strings.Split(text, "\n")
	for i := range max(len(got), len(output)) {
		var a, b string
		if i < len(got) {
			a = got[i]
		}
		if i < len(output) {
			b = output[i]
		}
		if a != b {
			return fmt.Errorf("README.md Example output line %d: got %q, want %q", i+1, a, b)
		}
	}
	return nil
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	readme := string(must(os.ReadFile("README.md")))
	at := 0
	for _, name := range readmeSections {
		i := strings.Index(readme[at:], "\n"+name+"\n")
		if i < 0 && at == 0 && strings.HasPrefix(readme, name+"\n") {
			i = -1
		} else if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", name)
		}
		at += i + 1 + len(name)
	}
}

func TestReadmeHoldsFirstMarkedExample(t *testing.T) {
	readme := string(must(os.ReadFile("README.md")))
	code, output := firstExample(t)
	if err := checkReadmeExample(readme, code, output); err != nil {
		t.Fatal(err)
	}
	t.Run("changed output names its line", func(t *testing.T) {
		changed := strings.Replace(readme, "samples=1\n```", "samples=2\n```", 1)
		err := checkReadmeExample(changed, code, output)
		if err == nil || !strings.Contains(err.Error(), "line 1") || !strings.Contains(err.Error(), "samples=2") {
			t.Fatalf("changed output must fail with its line: %v", err)
		}
	})
}

var linkPattern = regexp.MustCompile(`\]\(([^)\s]+)\)`)

func TestDocLinksAreRelativeOrHTTPS(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := string(must(fs.ReadFile(os.DirFS("."), name)))
		for _, m := range linkPattern.FindAllStringSubmatch(text, -1) {
			link := m[1]
			if strings.HasPrefix(link, "https://") || strings.HasPrefix(link, "#") {
				continue
			}
			if strings.Contains(link, "://") || strings.HasPrefix(link, "/") || strings.HasPrefix(link, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, link)
				continue
			}
			file, _, _ := strings.Cut(link, "#")
			if _, err := fs.Stat(os.DirFS("."), file); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	text := string(must(os.ReadFile("CHANGELOG.md")))
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if m == nil || m[1] != Version {
		t.Fatalf("CHANGELOG.md top version is %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Fatalf("CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

func TestNoReplaceLineInGoFolder(t *testing.T) {
	module := "ricemath.com" + "/conv"
	oldPath := "github.com/ricemath/" + "ricemath-conv-rust/go"
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		// Test files may write a temporary go.mod for a program they run.
		switch filepath.Ext(path) {
		case ".md", ".go", ".mod", ".yml":
		default:
			return nil
		}
		if strings.HasSuffix(path, "_test.go") {
			return nil
		}
		for i, line := range strings.Split(string(must(fs.ReadFile(os.DirFS("."), path))), "\n") {
			if strings.Contains(line, oldPath) || (strings.Contains(line, "replace") && strings.Contains(line, module)) {
				t.Errorf("%s line %d names a replace line or the old path", path, i+1)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
