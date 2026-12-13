package fluidchannel

import (
	"io/fs"
	"os"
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
var readmeSections = []string{"Install", "Example", "Functions", "Errors", "Accuracy", "Versions", "Documentation", "License"}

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
	require(t, strings.HasPrefix(readme, "# fluidchannel\n\n[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-channel.svg)](https://pkg.go.dev/ricemath.com/fluid-channel)\n"), "title or badge")
	var got []string
	for _, l := range strings.Split(readme, "\n") {
		if h, ok := strings.CutPrefix(l, "## "); ok {
			got = append(got, h)
		}
	}
	require(t, strings.Join(got, ",") == strings.Join(readmeSections, ","), "sections", got)
}

func TestReadmeHoldsTheExample(t *testing.T) {
	_, section, found := strings.Cut(readLocal(t, "README.md"), "## Example\n")
	require(t, found, "no example section")
	code, output := firstExample(t)
	var body []string
	in := false
	for _, l := range fenced(section, "go") {
		switch {
		case l == "func main() {":
			in = true
		case in && l == "}":
			in = false
		case in:
			body = append(body, strings.TrimPrefix(l, "\t"))
		}
	}
	require(t, len(body) == len(code), "example line count", len(body), len(code))
	for i := range code {
		require(t, body[i] == code[i], "example line", i+1, body[i], code[i])
	}
	got := fenced(section, "text")
	require(t, len(got) == len(output), "output line count", len(got), len(output))
	for i := range output {
		require(t, got[i] == output[i], "output line", i+1, got[i], output[i])
	}
}

func TestDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readLocal(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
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
