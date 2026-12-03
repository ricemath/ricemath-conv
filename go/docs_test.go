package conv

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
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
	doc := string(must(os.ReadFile("../docs/go.md")))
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
	doc := string(must(os.ReadFile("../docs/go.md")))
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
