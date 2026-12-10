package activity

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"ricemath.com/activity/internal/fixture"
)

type (
	replayCase   map[string][]float64
	replayReport struct {
		Rows, ErrorRows int
		WorstError      float64
	}
)

func binaryCheck(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func table(t *testing.T, file, columns string) *fixture.Table {
	path := "testdata/fixtures/" + file
	if strings.HasPrefix(file, "tests/") {
		path = repoPath(t, file)
	}
	v, e := fixture.Read(path)
	binaryCheck(t, e == nil, e)
	if strings.Join(v.Columns, "\t") != columns {
		t.Fatalf("%s: column line", file)
	}
	return v
}

func numbers(t *testing.T, field string) []float64 {
	v, e := fixture.Floats(field, ",")
	binaryCheck(t, e == nil, e)
	return v
}

func number(t *testing.T, field string) float64 {
	if field == "-" {
		field = "NaN"
	}
	return numbers(t, field)[0]
}

func cases(t *testing.T) map[int]replayCase {
	out := map[int]replayCase{}
	for _, f := range table(t, "cases.tsv", "case\tfield\tvalues").Rows {
		id := int(number(t, f[0]))
		if out[id] == nil {
			out[id] = replayCase{}
		}
		out[id][f[1]] = numbers(t, f[2])
	}
	return out
}

func conv[T Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

func pairCall[T Float](f func(T, T, T) ([2]T, error)) func(T, T, T) ([]T, error) {
	return func(a, b, x T) ([]T, error) { v, e := f(a, b, x); return v[:], e }
}

func scalarCall[T Float](f func(T, T, T) (T, error)) func(T, T, T) ([]T, error) {
	return func(a, b, x T) ([]T, error) { v, e := f(a, b, x); return []T{v}, e }
}

func errorMatches(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(got, &e) && e.Name == name
	}
	return want == "NoValue" && errors.Is(got, ErrNoValue)
}

// replay checks case/temperature/composition calls: |y-o| <= k*eps*scale, including zero and NaN.
// Route S agrees in the generator; check n entries and error kind/name, aggregating all failures.
// Derivative vectors use scale*k*eps; WorstError is the absolute error.
func replay[T Float](t *testing.T, file, key string, f func(replayCase, T, []T) ([]T, error), errorf ...func(string, ...any)) replayReport {
	t.Helper()
	cs := cases(t)
	r := replayReport{}
	var failures []string
	check := func(ok bool, format string, args ...any) {
		if !ok {
			failures = append(failures, fmt.Sprintf(format, args...))
		}
	}
	vector := strings.Contains(file, "binary_dx")
	columns := "function\tcase\tt\tx\ti\terror\to\tscale\tk"
	if vector {
		columns = "function\tcase\tt\tx\tbad\terror\to\tscale\tk"
	}
	for _, row := range table(t, file, columns).Rows {
		if row[0] != key {
			continue
		}
		r.Rows++
		at := fmt.Sprintf("%s %s case %s t %s x %s i %s", file, key, row[1], row[2], row[3], row[4])
		c, ok := cs[int(number(t, row[1]))]
		binaryCheck(t, ok, at, "no case")
		x := conv[T](numbers(t, row[3]))
		if n := c["n"]; len(n) > 0 && row[5] == "-" {
			check(len(x) == int(n[0]), "%s: composition needs n entries", at)
		}
		got, e := f(c, T(number(t, row[2])), x)
		if row[5] != "-" {
			r.ErrorRows++
			check(errorMatches(row[5], e), "%s: expected %s got %v", at, row[5], e)
			continue
		}
		check(e == nil, "%s: unexpected error %v", at, e)
		r.WorstError = math.Max(r.WorstError, replayValues(t, row, vector, got, at, check))
	}
	check(r.Rows > 0, "%s: no rows of %s", file, key)
	if len(failures) > 0 {
		report := t.Errorf
		if len(errorf) > 0 {
			report = errorf[0]
		}
		report("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r
}

// Given wrong outputs or no rows, when replayed, then one aggregate error starts with failed rows.
func TestReplayGuard(t *testing.T) {
	for _, key := range []string{"margules_ln_gamma", "missing_function"} {
		var messages []string
		replay[float64](t, fileOf[float64](), key, func(c replayCase, _ float64, x []float64) ([]float64, error) {
			v, e := MargulesLnGamma(c["a12"][0], c["a21"][0], x[0])
			return []float64{v[0] * (1 + 1e-6), v[1] * (1 + 1e-6)}, e
		}, func(f string, a ...any) { messages = append(messages, fmt.Sprintf(f, a...)) })
		binaryCheck(t, len(messages) == 1 && strings.HasPrefix(messages[0], "failed rows"), messages)
	}
}

func replayValues[T Float](t *testing.T, row []string, vector bool, got []T, at string, check func(bool, string, ...any)) float64 {
	worst := 0.0
	want := numbers(t, row[6])
	bound := number(t, row[8]) * float64(epsilon[T]()) * number(t, row[7])
	if vector {
		bound = number(t, row[7]) * number(t, row[8]) * float64(epsilon[T]())
		check(len(got) == len(want), "%s: output length", at)
	}
	for i, o := range want {
		idx := i
		if !vector {
			idx = int(number(t, row[4]))
		}
		y := math.NaN()
		if idx >= 0 && idx < len(got) {
			y = float64(got[idx])
		}
		delta := math.Abs(y - o)
		worst = math.Max(worst, delta)
		check(delta <= bound, "%s: route O got %g oracle %g error %g bound %g", at, y, o, delta, bound)
	}
	return worst
}
