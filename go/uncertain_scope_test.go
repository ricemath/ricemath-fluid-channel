package fluidchannel

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// scopeGoName turns a Rust function name into the Go name.
func scopeGoName(snake string) string {
	special := map[string]string{"dcm": "DCM", "scm": "SCM", "mpm": "MPM", "eb": "EB"}
	var b strings.Builder
	for _, w := range strings.Split(snake, "_") {
		if s, ok := special[w]; ok {
			b.WriteString(s)
		} else {
			b.WriteString(strings.ToUpper(w[:1]) + w[1:])
		}
	}
	return b.String()
}

// TestUncertainScopeIsComplete checks that every function that docs/uncertainty-scope.md puts in
// scope has a U form and a Propagate form in the Go source.
func TestUncertainScopeIsComplete(t *testing.T) {
	doc, err := os.ReadFile(filepath.Join("..", "docs", "uncertainty-scope.md"))
	if err != nil {
		t.Skip("docs/uncertainty-scope.md is not next to this module")
	}
	var src strings.Builder
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b, rerr := os.ReadFile(filepath.Clean(f))
		if rerr != nil {
			t.Fatal(rerr)
		}
		src.Write(b)
	}
	row := regexp.MustCompile("(?m)^\\| `[a-z_]+/([a-z_0-9]+)` \\| in scope")
	n := 0
	for _, m := range row.FindAllStringSubmatch(string(doc), -1) {
		name := m[1]
		if strings.HasSuffix(name, "_u") || strings.HasSuffix(name, "_propagate") {
			continue
		}
		n++
		g := scopeGoName(name)
		for _, form := range []string{"func " + g + "U[", "func " + g + "Propagate["} {
			if !strings.Contains(src.String(), form) {
				t.Errorf("%s: missing %s", name, form)
			}
		}
	}
	if n < 50 {
		t.Errorf("only %d functions found in the scope table", n)
	}
}

// TestUncertainDocExample keeps the plain and uncertain calls of docs/go.md equal in value.
func TestUncertainDocExample(t *testing.T) {
	plain, perr := FlowArea(NewSectionRectangular(3.0), 0.5)
	if perr != nil {
		t.Fatal(perr)
	}
	u := FlowAreaU(
		SectionU[float64]{Kind: SectionRectangular, Width: Measured[float64]{Value: 3.0, StdDev: 0.03}},
		Measured[float64]{Value: 0.5, StdDev: 0.01},
	)
	if plain != u.Value || !(u.StdDev > 0) || u.Err != nil {
		t.Errorf("plain %v, uncertain %v", plain, u)
	}
}
