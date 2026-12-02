package activity

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-activity-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-activity-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "t", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "overflow"}
	notConverged := &NotConvergedError{Steps: 200}
	cases := []struct {
		err      error
		sentinel error
		text     string
	}{
		{invalid, ErrInvalidInput, "invalid input t: must be finite"},
		{noValue, ErrNoValue, "no value: overflow"},
		{notConverged, ErrNotConverged, "not converged after 200 steps"},
	}
	for _, tc := range cases {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Errorf("got %q, want %q", tc.err.Error(), tc.text)
		}
		for _, target := range []error{ErrInvalidInput, ErrNoValue, ErrNotConverged, errors.New("other")} {
			if errors.Is(wrapped, target) != errors.Is(target, tc.sentinel) {
				t.Errorf("Is(%v, %v)", wrapped, target)
			}
		}
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	var gotNotConverged *NotConvergedError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInput fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValue fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", notConverged), &gotNotConverged) || *gotNotConverged != *notConverged {
		t.Fatal("NotConverged fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		file   string
		rows   int
		header string
	}{
		{"cases.tsv", 407, "case\tfield\tvalues"},
		{"values.tsv", 2651, "function\tcase\tt\tx\ti\terror\to\tscale\tk"},
		{"values_f32.tsv", 2643, "function\tcase\tt\tx\ti\terror\to\tscale\tk"},
	} {
		table, err := fixture.Read("../tests/fixtures/" + tc.file)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Split(tc.header, "\t")) {
			t.Fatalf("%s: rows=%d columns=%v", tc.file, len(table.Rows), table.Columns)
		}
		for i, name := range table.Columns {
			if table.Col(name) != i {
				t.Fatal("column lookup", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		data  string
		valid bool
	}{
		{"# comment\r\na\tb\r\n# skipped\r\nx\t\r\n", true},
		{"a\tb\nx\n", false},
		{"a\tb\nx\ty\tz\n", false},
		{"# no header\n", false},
		{"", false},
	} {
		if err := os.WriteFile(path, []byte(tc.data), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err == nil) != tc.valid {
			t.Fatalf("Read(%q): %v", tc.data, err)
		}
		if tc.valid && (len(table.Rows) != 1 || table.Rows[0][1] != "") {
			t.Fatal("empty field lost")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("absent value", ok, err)
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("NaN", v, ok, err)
			}
		case "inf", "-inf":
			if !ok || err != nil || !math.IsInf(v, 0) || (v < 0) != (field == "-inf") {
				t.Fatal("infinity", v, ok, err)
			}
		case "1.25":
			if !ok || err != nil || v != 1.25 {
				t.Fatal("number", v, ok, err)
			}
		case "bad":
			if err == nil {
				t.Fatal("invalid number accepted")
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	for _, tc := range []struct {
		field, sep string
		want       []float64
		bad        bool
	}{
		{"-", ",", nil, false},
		{"1;2", ";", []float64{1, 2}, false},
		{"1,bad", ",", nil, true},
		{"1,-", ",", nil, true},
		{"", ",", nil, true},
	} {
		got, err := fixture.Floats(tc.field, tc.sep)
		if (err != nil) != tc.bad || !reflect.DeepEqual(got, tc.want) {
			t.Fatalf("Floats(%q): %v, %v", tc.field, got, err)
		}
	}
}
