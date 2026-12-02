package activity

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-activity-rust/go/internal/fixture"
)

type (
	replayCase   map[string][]float64
	replayReport struct {
		Rows, ErrorRows int
		WorstError      float64
	}
)

type replayTester interface {
	Helper()
	Errorf(string, ...any)
	Fatalf(string, ...any)
}

// fileOf selects the original fixture for the result type.
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func table(t replayTester, file, columns string) *fixture.Table {
	t.Helper()
	v, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		t.Fatalf("%s: %v", file, e)
	}
	if strings.Join(v.Columns, "\t") != columns {
		t.Fatalf("%s: column line", file)
	}
	return v
}

func numbers(t replayTester, field string) []float64 {
	t.Helper()
	v, e := fixture.Floats(field, ",")
	if e != nil {
		t.Fatalf("bad value %q: %v", field, e)
	}
	return v
}

func number(t replayTester, field string) float64 {
	v, _, e := fixture.Float(field)
	if e != nil {
		t.Fatalf("bad number: %v", e)
	}
	if field == "-" {
		return math.NaN()
	}
	return v
}

// cases reads named parameter lists; a missing field has an empty slice.
func cases(t replayTester) map[int]replayCase {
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

// conv rounds fixture values to the argument type, exactly for fixture inputs.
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

// replay accepts the shared case/temperature/composition shape for later models.
// Route O uses |y-o| <= k*eps*scale, including exact zero and NaN rejection.
// Route S agrees in the generator. Check n entries, error kind/name, and aggregate all failures.
// Derivative tables contain output vectors and use scale*k*eps.
func replay[T Float](t replayTester, file, key string, f func(replayCase, T, []T) ([]T, error)) replayReport {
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
		check(ok, "%s: no case", at)
		if !ok {
			continue
		}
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
			r.WorstError = math.Max(r.WorstError, delta/(float64(epsilon[T]())*number(t, row[7])))
			check(delta <= bound, "%s: route O got %g oracle %g error %g bound %g", at, y, o, delta, bound)
		}
	}
	check(r.Rows > 0, "%s: no rows of %s", file, key)
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Helper() {}
func (c *replayCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}
func (c *replayCapture) Fatalf(f string, a ...any) { panic(fmt.Sprintf(f, a...)) }

// Given wrong outputs or no rows, when replayed, then one aggregate error starts with failed rows.
func TestReplayGuard(t *testing.T) {
	for _, key := range []string{"margules_ln_gamma", "missing_function"} {
		sink := &replayCapture{}
		replay[float64](sink, fileOf[float64](), key, func(c replayCase, _ float64, x []float64) ([]float64, error) {
			v, e := MargulesLnGamma(c["a12"][0], c["a21"][0], x[0])
			return []float64{v[0] * (1 + 1e-6), v[1] * (1 + 1e-6)}, e
		})
		if len(sink.messages) != 1 || !strings.HasPrefix(sink.messages[0], "failed rows") {
			t.Fatal(sink.messages)
		}
	}
}
