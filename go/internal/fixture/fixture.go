// Package fixture reads the shared generated TSV fixtures without changing tolerances.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table contains the header and the fields of each data row.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a tab-separated table, skipping lines that start with #.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Fixture paths are supplied by the caller, not restricted to one directory.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	scanner.Buffer(make([]byte, 4096), len(data)+1)
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row has %d fields; want %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the named column index, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash denotes an absent value.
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
	for i, field := range fields {
		v, ok, err := Float(field)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i, err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list item %d is absent", i)
		}
		values[i] = v
	}
	return values, nil
}
