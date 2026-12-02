// Package fixture reads the shared oracle tables without changing their values.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table contains tab-separated column names and data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different field count.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // The caller selects the fixture path; arbitrary paths are part of this test helper's API.
	if err != nil {
		return nil, err
	}
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("%s:%d: got %d fields, want %d", path, line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("%s: %w", path, err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("%s: missing header", path)
	}
	return table, nil
}

// Col returns the column index, or -1 when name is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a numeric field; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, text := range fields {
		v, ok, err := Float(text)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("missing number in list %q", field)
		}
		values[i] = v
	}
	return values, nil
}
