package fluidchannel

import (
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const docsMarker = "<!-- expected output of go/example_test.go -->"

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := string(must(os.ReadFile("example_test.go")))
	var output []string
	for _, ex := range regexp.MustCompile(`(?s)\nfunc (\w+)\(\) \{.*?\n\}\n`).FindAllString(src, -1) {
		before, rest, found := strings.Cut(ex, "// docs:start\n")
		if !found {
			continue
		}
		code, after, _ := strings.Cut(rest, "// docs:end\n")
		var lines []string
		for _, l := range strings.Split(strings.TrimRight(code, "\n"), "\n") {
			lines = append(lines, strings.TrimPrefix(l, "\t"))
		}
		require(t, before != "" && strings.Contains(doc, "```go\n"+strings.Join(lines, "\n")), "code of the example is not in a go block", code)
		_, outs, _ := strings.Cut(after, "// Output:\n")
		for _, l := range strings.Split(strings.TrimRight(outs, "\n}"), "\n") {
			output = append(output, strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(l), "//")))
		}
	}
	_, block, found := strings.Cut(doc, docsMarker+"\n```text\n")
	require(t, found && len(output) > 0, "no expected output block")
	block, _, _ = strings.Cut(block, "```")
	got := strings.Split(strings.TrimRight(block, "\n"), "\n")
	require(t, len(got) == len(output), "output line count", len(got), len(output))
	for i := range got {
		require(t, got[i] == output[i], "output line", i+1, got[i], output[i])
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	require(t, len(rustGoFunctions[float64]()) == 40, "function count")
	for name := range rustGoFunctions[float64]() {
		require(t, strings.Contains(doc, "`"+name+"`"), "document lacks Rust name", name)
		require(t, strings.Contains(doc, "`"+goName(name)+"`"), "document lacks Go name", name)
	}
}

func goName(rust string) string {
	var b strings.Builder
	for _, p := range strings.Split(rust, "_") {
		switch p {
		case "gvf":
			b.WriteString("Gvf")
		case "v":
			b.WriteString("V")
		default:
			b.WriteString(strings.ToUpper(p[:1]) + p[1:])
		}
	}
	return b.String()
}

// readmeSections is the order of the second-level headings of go/README.md.
var readmeSections = []string{"Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy", "Release notes", "Help", "Technical notes"}

func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	require(t, err == nil, "read", name, err)
	return string(data)
}

// firstExample returns the code lines and the output lines of the first marked part of example_test.go.
func firstExample(t *testing.T) (code, output []string) {
	t.Helper()
	src := readLocal(t, "example_test.go")
	for _, ex := range regexp.MustCompile(`(?s)\nfunc (\w+)\(\) \{.*?\n\}\n`).FindAllString(src, -1) {
		_, rest, found := strings.Cut(ex, "// docs:start\n")
		if !found {
			continue
		}
		body, after, _ := strings.Cut(rest, "// docs:end\n")
		for _, l := range strings.Split(strings.TrimRight(body, "\n\t"), "\n") {
			code = append(code, strings.TrimPrefix(l, "\t"))
		}
		_, outs, _ := strings.Cut(after, "// Output:\n")
		for _, l := range strings.Split(strings.TrimRight(outs, "\n}"), "\n") {
			output = append(output, strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(l), "//")))
		}
		return code, output
	}
	t.Fatal("no marked example")
	return nil, nil
}

// fenced returns the lines of the first block with the given fence in text.
func fenced(text, fence string) []string {
	_, rest, found := strings.Cut(text, "```"+fence+"\n")
	if !found {
		return nil
	}
	block, _, _ := strings.Cut(rest, "```")
	return strings.Split(strings.TrimRight(block, "\n"), "\n")
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readLocal(t, "README.md")
	require(t, strings.HasPrefix(readme, "# fluidchannel, for Go\n\n[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-channel.svg)](https://pkg.go.dev/ricemath.com/fluid-channel)\n"), "title or badge")
	var got []string
	for _, l := range strings.Split(readme, "\n") {
		if h, ok := strings.CutPrefix(l, "## "); ok {
			got = append(got, h)
		}
	}
	require(t, strings.Join(got, ",") == strings.Join(readmeSections, ","), "sections", got)
}

var pageExample = regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```")

// TestDocsPageExamples runs each example block of go/README.md and compares its output with the block after it.
func TestDocsPageExamples(t *testing.T) {
	dir := t.TempDir()
	root, err := filepath.Abs(".")
	require(t, err == nil, "abs", err)
	mod := fmt.Sprintf("module docrun\n\ngo 1.24\n\nrequire ricemath.com/fluid-channel v0.0.0\n\nreplace ricemath.com/fluid-channel => %s\n", root)
	require(t, os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600) == nil, "write go.mod")
	runGo := func(sub string) string {
		cmd := exec.Command("go", "run", "./"+sub)
		cmd.Dir = dir
		out, err := cmd.CombinedOutput()
		require(t, err == nil, "go run", sub, err, string(out))
		return string(out)
	}
	var calls, funcs strings.Builder
	var wants []string
	programs := 0
	for _, m := range pageExample.FindAllStringSubmatch(readLocal(t, "README.md"), -1) {
		code, want := m[1], m[2]
		if strings.HasPrefix(code, "package main") {
			sub := fmt.Sprintf("prog%d", programs)
			programs++
			require(t, os.Mkdir(filepath.Join(dir, sub), 0o700) == nil, "mkdir", sub)
			require(t, os.WriteFile(filepath.Join(dir, sub, "main.go"), []byte(code), 0o600) == nil, "write", sub)
			require(t, runGo(sub) == want, "output of program", sub, want)
			continue
		}
		i := len(wants)
		wants = append(wants, want)
		fmt.Fprintf(&funcs, "func ex%d() {\n%s}\n\n", i, code)
		fmt.Fprintf(&calls, "\tfmt.Println(\"--- %d\")\n\tex%d()\n", i, i)
	}
	require(t, programs == 2 && len(wants) >= 40, "example count", programs, len(wants))
	src := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tfc \"ricemath.com/fluid-channel\"\n)\n\nvar _ = errors.Is\n\n" + funcs.String() + "func main() {\n" + calls.String() + "}\n"
	require(t, os.Mkdir(filepath.Join(dir, "snips"), 0o700) == nil, "mkdir snips")
	require(t, os.WriteFile(filepath.Join(dir, "snips", "main.go"), []byte(src), 0o600) == nil, "write snips")
	parts := strings.Split(runGo("snips"), "--- ")[1:]
	require(t, len(parts) == len(wants), "part count", len(parts), len(wants))
	for i, p := range parts {
		_, got, _ := strings.Cut(p, "\n")
		require(t, got == wants[i], "output of example", i, got, wants[i])
	}
}

func TestDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readLocal(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			require(t, !strings.Contains(target, "://") && !strings.HasPrefix(target, "/") && !strings.HasPrefix(target, ".."), name, "link is not relative or https", target)
			_, err := os.Stat(strings.SplitN(target, "#", 2)[0])
			require(t, err == nil, name, "link to a missing file", target)
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	text := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	require(t, len(m) > 1 && m[1] == Version, "top version of the changelog", m)
	require(t, strings.Contains(text, "go/v<version>"), "tag form")
}

func TestNoReplaceLine(t *testing.T) {
	replace := regexp.MustCompile(`replace\s+ricemath\.com/fluid-channel`)
	entries, err := os.ReadDir(".")
	require(t, err == nil, "read dir", err)
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" {
			continue
		}
		text := readLocal(t, e.Name())
		require(t, !replace.MatchString(text), e.Name(), "has a replace line")
		require(t, !strings.Contains(text, "github.com/ricemath/ricemath-fluid-channel-rust/go"), e.Name(), "names the old path")
	}
}
