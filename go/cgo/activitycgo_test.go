//go:build cgo

package activitycgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	"github.com/ricemath/ricemath-activity-rust/go/internal/fixture"

	activity "github.com/ricemath/ricemath-activity-rust/go"
)

// Given an invalid binary composition, when called through C, then its Go error type and name agree.
func TestInvalidInput(t *testing.T) {
	_, err := MargulesLnGamma(1, 2, -1)
	var invalid *activity.InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "x1" {
		t.Fatalf("got %v", err)
	}
}

var (
	keys     = []string{"margules_ln_gamma", "margules_gibbs_excess", "van_laar_ln_gamma", "van_laar_gibbs_excess", "wilson_ln_gamma", "wilson_gibbs_excess", "nrtl_ln_gamma", "nrtl_gibbs_excess", "uniquac_ln_gamma", "uniquac_gibbs_excess", "regular_ln_gamma", "regular_gibbs_excess", "regular_flory_huggins_ln_gamma", "regular_flory_huggins_gibbs_excess", "unifac_ln_gamma", "unifac_gibbs_excess", "unifac_dortmund_ln_gamma", "unifac_dortmund_gibbs_excess"}
	cfloat64 = []any{MargulesLnGamma, MargulesGibbsExcess, VanLaarLnGamma, VanLaarGibbsExcess, WilsonLnGamma, WilsonGibbsExcess, NrtlLnGamma, NrtlGibbsExcess, UniquacLnGamma, UniquacGibbsExcess, RegularLnGamma, RegularGibbsExcess, RegularFloryHugginsLnGamma, RegularFloryHugginsGibbsExcess, UnifacLnGamma, UnifacGibbsExcess, UnifacDortmundLnGamma, UnifacDortmundGibbsExcess}
	cfloat32 = []any{MargulesLnGammaF32, MargulesGibbsExcessF32, VanLaarLnGammaF32, VanLaarGibbsExcessF32, WilsonLnGammaF32, WilsonGibbsExcessF32, NrtlLnGammaF32, NrtlGibbsExcessF32, UniquacLnGammaF32, UniquacGibbsExcessF32, RegularLnGammaF32, RegularGibbsExcessF32, RegularFloryHugginsLnGammaF32, RegularFloryHugginsGibbsExcessF32, UnifacLnGammaF32, UnifacGibbsExcessF32, UnifacDortmundLnGammaF32, UnifacDortmundGibbsExcessF32}
)

func pure[T activity.Float]() []any {
	return []any{activity.MargulesLnGamma[T], activity.MargulesGibbsExcess[T], activity.VanLaarLnGamma[T], activity.VanLaarGibbsExcess[T], activity.WilsonLnGamma[T], activity.WilsonGibbsExcess[T], activity.NrtlLnGamma[T], activity.NrtlGibbsExcess[T], activity.UniquacLnGamma[T], activity.UniquacGibbsExcess[T], activity.RegularLnGamma[T], activity.RegularGibbsExcess[T], activity.RegularFloryHugginsLnGamma[T], activity.RegularFloryHugginsGibbsExcess[T], activity.UnifacLnGamma[T], activity.UnifacGibbsExcess[T], activity.UnifacDortmundLnGamma[T], activity.UnifacDortmundGibbsExcess[T]}
}

type fixtureCase map[string][]float64

func require(t testing.TB, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func numbers(t testing.TB, field string) []float64 {
	v, err := fixture.Floats(field, ",")
	require(t, err == nil, err)
	return v
}

func num(t testing.TB, field string) float64 {
	if field == "-" {
		return math.NaN()
	}
	return numbers(t, field)[0]
}

func readTable(t testing.TB, file string) *fixture.Table {
	v, err := fixture.Read("../../tests/fixtures/" + file)
	require(t, err == nil, err)
	return v
}

func cases(t testing.TB) map[int]fixtureCase {
	out := map[int]fixtureCase{}
	for _, r := range readTable(t, "cases.tsv").Rows {
		id := int(num(t, r[0]))
		if out[id] == nil {
			out[id] = fixtureCase{}
		}
		out[id][r[1]] = numbers(t, r[2])
	}
	return out
}

func conv[T activity.Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

func length(c fixtureCase, key string, fallback int) int {
	if v := c[key]; len(v) > 0 {
		return int(v[0])
	}
	return fallback
}

// Reflection keeps one fixture adapter for the fixed f64/F32 exports and generic Go functions.
func call[T activity.Float](fn any, op int, c fixtureCase, temp T, x []T) ([]T, error) {
	if op < 4 {
		return reflectCall[T](fn, []any{T(c["a12"][0]), T(c["a21"][0]), x[0]}, nil)
	}
	n := length(c, "n", len(c["v"]))
	if n == 0 {
		n = len(x)
	}
	w := n
	if op < 8 {
		w = 2 * n
	}
	var args []any
	if op >= 14 {
		main := make([]int, len(c["main"]))
		for i, v := range c["main"] {
			main[i] = int(v)
		}
		g, err := activity.NewGroups(n, int(c["m"][0]), conv[T](c["R"]), conv[T](c["Q"]), main, conv[T](c["nu"]))
		if err != nil {
			return nil, err
		}
		args = append(args, &g)
		n = length(c, "pm", g.MainGroups())
		w = activity.UnifacWorkLen(g.Components(), g.Subgroups())
	}
	m, err := activity.NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if err != nil && (op < 10 || op >= 14) {
		return nil, err
	}
	switch {
	case op < 6 || op >= 14:
		args = append(args, &m)
	case op < 8:
		args = append(args, &m, conv[T](c["alpha"]))
	case op < 10:
		args = append(args, conv[T](c["r"]), conv[T](c["q"]), &m)
	default:
		args = append(args, conv[T](c["v"]), conv[T](c["delta"]))
	}
	args = append(args, temp, x)
	if op%2 == 0 && (op < 10 || op >= 14) || op >= 14 {
		args = append(args, make([]float64, length(c, "work", w)))
	}
	var out []T
	if op%2 == 0 {
		out = make([]T, length(c, "out", length(c, "n", len(x))))
		args = append(args, out)
	}
	return reflectCall[T](fn, args, out)
}

func reflectCall[T activity.Float](fn any, args []any, out []T) ([]T, error) {
	values := make([]reflect.Value, len(args))
	for i, arg := range args {
		values[i] = reflect.ValueOf(arg)
	}
	got := reflect.ValueOf(fn).Call(values)
	if last := got[len(got)-1]; !last.IsNil() {
		err, _ := last.Interface().(error)
		return nil, err
	}
	if len(got) == 2 {
		v := got[0]
		if v.Kind() != reflect.Array {
			return []T{assertValue[T](v)}, nil
		}
		return []T{assertValue[T](v.Index(0)), assertValue[T](v.Index(1))}, nil
	}
	return out, nil
}

// assertValue converts a reflected value to T and panics with a clear message on a type mismatch.
func assertValue[T any](v reflect.Value) T {
	r, ok := v.Interface().(T)
	if !ok {
		panic("unexpected result type")
	}
	return r
}

func matches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *activity.InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return want == "NoValue" && errors.Is(err, activity.ErrNoValue)
}

// Given every generated model row in both precisions, when both packages run,
// then each matches the oracle bound and their difference is at most twice that bound.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "values.tsv", cfloat64, math.Nextafter(1, 2)-1)
	agreement[float32](t, "values_f32.tsv", cfloat32, math.Pow(2, -23))
}

func agreement[T activity.Float](t *testing.T, file string, bindings []any, eps float64) {
	cs, goFns := cases(t), pure[T]()
	counts := make([]int, len(keys))
	equal, total := 0, 0
	for _, r := range readTable(t, file).Rows {
		op := -1
		for i, key := range keys {
			if key == r[0] {
				op = i
				break
			}
		}
		if op < 0 {
			continue
		}
		counts[op]++
		c, temp, x := cs[int(num(t, r[1]))], T(num(t, r[2])), conv[T](numbers(t, r[3]))
		a, e := call(bindings[op], op, c, temp, x)
		b, f := call(goFns[op], op, c, temp, x)
		if r[5] != "-" {
			require(t, matches(r[5], e) && matches(r[5], f), file, r, e, f)
			continue
		}
		require(t, e == nil && f == nil, file, r, e, f)
		i := int(num(t, r[4]))
		require(t, i >= 0 && i < len(a) && i < len(b), r, "output length")
		o, bound := num(t, r[6]), num(t, r[8])*eps*num(t, r[7])
		ya, yb := float64(a[i]), float64(b[i])
		require(t, math.Abs(ya-o) <= bound && math.Abs(yb-o) <= bound && math.Abs(ya-yb) <= 2*bound, file, r, ya, yb, bound)
		total++
		if math.Float64bits(ya) == math.Float64bits(yb) {
			equal++
		}
	}
	for i, n := range counts {
		require(t, n > 0, keys[i], "no rows")
	}
	t.Logf("%s: equal bits %d/%d successful rows; %v total rows per function", file, equal, total, counts)
}

// Given eight simultaneous callers with distinct valid and invalid inputs,
// when C runs repeatedly, then each receives its own value or named error.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(id int) {
			defer wg.Done()
			<-start
			x := float64(id) / 8
			if id%2 != 0 {
				x = -float64(id)
			}
			want, e := activity.MargulesLnGamma(1.2, 0.7, x)
			for j := 0; j < 64; j++ {
				got, f := MargulesLnGamma(1.2, 0.7, x)
				if e != nil {
					if !matches("InvalidInput:x1", f) {
						t.Errorf("caller %d: %v", id, f)
					}
				} else if f != nil || got != want {
					t.Errorf("caller %d: %v %v", id, got, f)
				}
			}
		}(i)
	}
	close(start)
	wg.Wait()
}

// Given caller-owned interaction tables, when accessed for C marshaling, then values and absent fields are retained.
func TestInteractionAccessorsAndWorkLen(t *testing.T) {
	a, b, e, f := []float64{0, 1, 2, 0}, []float64{0, 3, 4, 0}, []float64{0, 5, 6, 0}, []float64{0, 7, 8, 0}
	m, err := activity.NewInteraction(2, a, b, e, f)
	require(t, err == nil, err)
	require(t, reflect.DeepEqual(m.A(), a) && reflect.DeepEqual(m.B(), b) && reflect.DeepEqual(m.E(), e) && reflect.DeepEqual(m.F(), f), m)
	z, err := activity.NewInteraction[float64](1, nil, nil, nil, nil)
	require(t, err == nil && z.A() == nil && z.B() == nil && z.E() == nil && z.F() == nil, err)
	for _, n := range []int{1, 2, 8} {
		for _, g := range []int{1, 3, 9} {
			require(t, UnifacWorkLen(n, g) == activity.UnifacWorkLen(n, g), n, g)
		}
	}
}

func firstRow(b *testing.B, key string) (c fixtureCase, temperature float64, amounts []float64) {
	b.Helper()
	cs := cases(b)
	for _, r := range readTable(b, "values.tsv").Rows {
		if r[0] == key && r[5] == "-" {
			return cs[int(num(b, r[1]))], num(b, r[2]), numbers(b, r[3])
		}
	}
	b.Fatal("no successful fixture row", key)
	return nil, 0, nil
}

func benchmarkMargules(b *testing.B, cgo bool) {
	c, _, x := firstRow(b, "margules_ln_gamma")
	fn := activity.MargulesLnGamma[float64]
	if cgo {
		fn = MargulesLnGamma
	}
	a, d := c["a12"][0], c["a21"][0]
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		_, err := fn(a, d, x[0])
		if err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkBubble(b *testing.B, cgo bool) {
	c, temp, x := firstRow(b, "bubble_pressure")
	m, err := activity.NewInteraction(int(c["n"][0]), c["a"], c["b"], c["e"], c["f"])
	require(b, err == nil, err)
	fn := activity.WilsonLnGamma[float64]
	if cgo {
		fn = WilsonLnGamma
	}
	w, y := make([]float64, len(x)), make([]float64, len(x))
	callback := func(x, out []float64) error { return fn(&m, temp, x, w, out) }
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		_, err := activity.BubblePressure(c["psat"], x, callback, y)
		if err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkBubblePressureGo(b *testing.B)   { benchmarkBubble(b, false) }
func BenchmarkBubblePressureCgo(b *testing.B)  { benchmarkBubble(b, true) }
func BenchmarkMargulesLnGammaGo(b *testing.B)  { benchmarkMargules(b, false) }
func BenchmarkMargulesLnGammaCgo(b *testing.B) { benchmarkMargules(b, true) }
