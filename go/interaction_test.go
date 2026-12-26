package activity

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/activity/internal/fixture"
)

func checkParameterError(t *testing.T, err error, name string) {
	t.Helper()
	if name == "" && err == nil {
		return
	}
	var invalid *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("got %v, want InvalidInput:%s", err, name)
	}
}

func TestInteractionChecks(t *testing.T) {
	z := make([]float64, 4)
	for _, tc := range []struct {
		n          int
		a, b, e, f []float64
		name       string
	}{
		{2, z, z, z, z, ""},
		{1, nil, nil, nil, nil, ""},
		{0, nil, nil, nil, nil, "n"},
		{2, z[:3], nil, nil, nil, "a"},
		{2, nil, []float64{0, 1, 1, -1}, nil, nil, "b"},
		{2, nil, nil, []float64{0, math.NaN(), 0, 0}, nil, "e"},
		{2, nil, nil, nil, []float64{0, math.Inf(1), 0, 0}, "f"},
		{2, z[:3], z[:3], z[:3], z[:3], "a"},
	} {
		_, err := NewInteraction(tc.n, tc.a, tc.b, tc.e, tc.f)
		checkParameterError(t, err, tc.name)
	}
}

func TestInteractionRejectsOverflowingDimension(t *testing.T) {
	for _, n := range []int{math.MaxInt, 1<<32 + 1, 1<<31 + 1<<30} {
		_, err := NewInteraction(n, []float64{0}, nil, nil, nil)
		checkParameterError(t, err, "n")
		_, err = NewInteraction[float64](n, nil, nil, nil, nil)
		checkParameterError(t, err, "n")
	}
}

func TestInteractionEvalOrder(t *testing.T) {
	a, b, e, f := []float64{0, 0.5, 0, 0}, []float64{0, 300, 0, 0}, []float64{0, 0.25, 0, 0}, []float64{0, 0.001, 0, 0}
	m, err := NewInteraction(2, a, b, e, f)
	checkParameterError(t, err, "")
	temp := 300.0
	ln := math.Log(temp)
	want := ((a[1] + b[1]/temp) + float64(e[1]*ln)) + float64(f[1]*temp)
	if m.Count() != 2 || math.Float64bits(m.eval(0, 1, temp, ln)) != math.Float64bits(want) || m.eval(1, 0, temp, ln) != 0 || m.eval(5, 5, temp, ln) != 0 {
		t.Fatal("evaluation order")
	}
	onlyB, err := NewInteraction(2, nil, b, nil, nil)
	if err != nil || onlyB.eval(0, 1, temp, ln) != 1 {
		t.Fatal("missing tables", err)
	}
}

func TestInteractionFloatHelpers(t *testing.T) {
	type single float32
	if !is32[single]() || is32[float64]() || epsilon[float32]() != float32(0x1p-23) || epsilon[float64]() != 0x1p-52 || mantissaDigits[single]() != 24 || mantissaDigits[float64]() != 53 {
		t.Fatal("float constants")
	}
	v := 0.1
	if fromF64[float32](v) != float32(v) || toF64(float32(0.5)) != 0.5 || isFinite(math.NaN()) || isFinite(math.Inf(1)) || !isFinite(float32(1)) {
		t.Fatal("conversions and finiteness")
	}
}

func TestInteractionReplay(t *testing.T) {
	replayParameters[float64](t, false)
	replayParameters[float32](t, false)
}

func parameterCases[T Float](t *testing.T) map[string]map[string][]T {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/cases.tsv")
	checkParameterError(t, err, "")
	cases := make(map[string]map[string][]T)
	for _, row := range table.Rows {
		values, parseErr := fixture.Floats(row[2], ",")
		checkParameterError(t, parseErr, "")
		if cases[row[0]] == nil {
			cases[row[0]] = make(map[string][]T)
		}
		converted := make([]T, len(values))
		for i, v := range values {
			converted[i] = T(v)
		}
		cases[row[0]][row[1]] = converted
	}
	return cases
}

func replayParameters[T Float](t *testing.T, groups bool) {
	t.Helper()
	cases := parameterCases[T](t)
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	refs, err := fixture.Read("testdata/fixtures/" + file)
	checkParameterError(t, err, "")
	seen := make(map[string]bool)
	good, bad := 0, 0
	for _, row := range refs.Rows {
		id := row[1]
		c := cases[id]
		if seen[id] || len(c["n"]) == 0 || groups != (len(c["R"]) > 0) {
			continue
		}
		seen[id] = true
		n := int(c["n"][0])
		var got error
		if groups {
			main := make([]int, len(c["main"]))
			for i, v := range c["main"] {
				main[i] = int(v)
			}
			_, got = NewGroups(n, int(c["m"][0]), c["R"], c["Q"], main, c["nu"])
		} else {
			_, got = NewInteraction(n, c["a"], c["b"], c["e"], c["f"])
		}
		if got != nil {
			var invalid *InvalidInputError
			if !errors.As(got, &invalid) || row[5] != "InvalidInput:"+invalid.Name {
				t.Fatalf("case %s: %v, reference %s", id, got, row[5])
			}
			bad++
		} else {
			names := ",n,a,b,e,f,"
			if groups {
				names = ",n,m,r,q,main,nu,"
			}
			if strings.HasPrefix(row[5], "InvalidInput:") && strings.Contains(names, ","+strings.TrimPrefix(row[5], "InvalidInput:")+",") {
				t.Fatalf("case %s: missed %s", id, row[5])
			}
			good++
		}
	}
	if good == 0 || bad == 0 {
		t.Fatalf("empty replay: %d successes %d errors", good, bad)
	}
	t.Logf("%s groups=%v: %d successful constructors, %d error cases", file, groups, good, bad)
}
