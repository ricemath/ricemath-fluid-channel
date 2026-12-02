package fluidchannel

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-channel-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-fluid-channel-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		value, sentinel error
		text            string
		target          any
	}{
		{&InvalidInputError{"depth", "must be finite"}, ErrInvalidInput, "invalid input depth: must be finite", new(*InvalidInputError)},
		{&OutOfRangeError{"dx", "outside method"}, ErrOutOfRange, "out of range dx: outside method", new(*OutOfRangeError)},
		{&NoValueError{"not finite"}, ErrNoValue, "no value: not finite", new(*NoValueError)},
		{&NoConvergenceError{"iteration limit"}, ErrNoConvergence, "no convergence: iteration limit", new(*NoConvergenceError)},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			wrapped := fmt.Errorf("calculation: %w", tc.value)
			if tc.value.Error() != tc.text {
				t.Fatal(tc.value.Error())
			}
			for _, sentinel := range []error{ErrInvalidInput, ErrOutOfRange, ErrNoValue, ErrNoConvergence, errors.New("other")} {
				if errors.Is(wrapped, sentinel) != errors.Is(sentinel, tc.sentinel) {
					t.Fatalf("wrong match for %v", sentinel)
				}
			}
			if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.value) {
				t.Fatal("typed error fields lost")
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	want := strings.Split("function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\terror\to\to_dec\tscale\tk\tx\tmono", "\t")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 2342 || !reflect.DeepEqual(table.Columns, want) {
			t.Fatalf("%s: wrong rows or columns", name)
		}
		for i, name := range want {
			if table.Col(name) != i {
				t.Fatalf("missing column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureFailures(t *testing.T) {
	for _, text := range []string{"a\tb\nonly-one\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		path := filepath.Join(t.TempDir(), "malformed.tsv")
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted malformed table")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "0", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("nan")
			}
		case "inf", "-inf":
			if !ok || err != nil || !math.IsInf(v, 0) {
				t.Fatal("inf")
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted bad number")
			}
		default:
			if !ok || err != nil {
				t.Fatal("finite number")
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1/2/3", "/")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2, 3}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", "/"); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1/bad", "1/-"} {
		if _, err := fixture.Floats(field, "/"); err == nil {
			t.Fatal("accepted bad list")
		}
	}
}
