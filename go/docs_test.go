package fluidchannel

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

const docsMarker = "<!-- expected output of go/example_test.go -->"

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(must(os.ReadFile("../docs/go.md")))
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
	doc := string(must(os.ReadFile("../docs/go.md")))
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
