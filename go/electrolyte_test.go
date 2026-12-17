package activity

import (
	"errors"
	"io/fs"
	"math"
	"regexp"
	"testing"
)

// electrolyteSalt makes the salt from the arguments of a Pitzer row.
func electrolyteSalt(a []float64) PitzerSalt[float64] {
	return PitzerSalt[float64]{
		APhi: a[0], Beta0: a[1], Beta1: a[2], CPhi: a[3], Alpha: a[4],
		ZM: uint32(a[6]), ZX: uint32(a[7]), NuM: uint32(a[8]), NuX: uint32(a[9]),
	}
}

func electrolyteCalls() map[string]func([]float64) (float64, error) {
	return map[string]func([]float64) (float64, error){
		"dhll_ln_gamma": func(a []float64) (float64, error) { return DhllLnGamma(a[0], uint32(a[1]), uint32(a[2]), a[3]) },
		"edh_ln_gamma": func(a []float64) (float64, error) {
			return EdhLnGamma(a[0], a[1], uint32(a[2]), uint32(a[3]), a[4])
		},
		"davies_ln_gamma": func(a []float64) (float64, error) { return DaviesLnGamma(a[0], uint32(a[1]), uint32(a[2]), a[3]) },
		"pitzer_ln_gamma": func(a []float64) (float64, error) { return PitzerLnGamma(electrolyteSalt(a), a[10]) },
		"pitzer_osmotic_coefficient": func(a []float64) (float64, error) {
			return PitzerOsmoticCoefficient(electrolyteSalt(a), a[10])
		},
	}
}

// Given the mpmath table of the Rust test, when each row is called, then the result is within its rule.
func TestElectrolyteMatchesTheMpmathValues(t *testing.T) {
	calls, seen := electrolyteCalls(), map[string]bool{}
	for _, row := range table(t, "tests/data/electrolyte.tsv", "function\targs\tvalue").Rows {
		call, ok := calls[row[0]]
		binaryCheck(t, ok, "unknown function", row[0])
		want := number(t, row[2])
		got, err := call(numbers(t, row[1]))
		binaryCheck(t, err == nil, row, err)
		binaryCheck(t, math.Abs(got-want) <= 1e-12*math.Max(math.Abs(want), 1), row, got)
		seen[row[0]] = true
	}
	binaryCheck(t, len(seen) == 5, seen)
}

// Given the Rust module, when its public function set changes, then a missing Go port fails.
func TestElectrolyteEveryRustFunctionHasAGoFunction(t *testing.T) {
	source, err := fs.ReadFile(repoDir(t, "src"), "electrolyte.rs")
	binaryCheck(t, err == nil, err)
	found := regexp.MustCompile(`(?m)^pub (?:const )?fn ([a-z0-9_]+)`).FindAllStringSubmatch(string(source), -1)
	calls := electrolyteCalls()
	binaryCheck(t, len(found) == len(calls), found)
	for _, m := range found {
		binaryCheck(t, calls[m[1]] != nil, m[1])
	}
}

func electrolyteInvalid(t *testing.T, want string, err error) {
	t.Helper()
	var e *InvalidInputError
	binaryCheck(t, errors.As(err, &e) && e.Name == want, want, err)
}

// Given inputs outside the range, when called, then InvalidInputError has the Rust name.
func TestElectrolyteInvalidInputs(t *testing.T) {
	calls := electrolyteCalls()
	nan, inf := math.NaN(), math.Inf(1)
	for _, c := range []struct {
		function, name string
		args           []float64
	}{
		{"dhll_ln_gamma", "a", []float64{0, 1, 1, 0.1}},
		{"dhll_ln_gamma", "a", []float64{nan, 1, 1, 0.1}},
		{"dhll_ln_gamma", "z_plus", []float64{1, 0, 1, 0.1}},
		{"dhll_ln_gamma", "z_minus", []float64{1, 1, 0, 0.1}},
		{"dhll_ln_gamma", "ionic_strength", []float64{1, 1, 1, -0.1}},
		{"edh_ln_gamma", "ba", []float64{1, -1, 1, 1, 0.1}},
		{"edh_ln_gamma", "ionic_strength", []float64{1, 1, 1, 1, inf}},
		{"davies_ln_gamma", "a", []float64{-1, 1, 1, 0.1}},
		{"davies_ln_gamma", "ionic_strength", []float64{1, 1, 1, nan}},
	} {
		_, err := calls[c.function](c.args)
		electrolyteInvalid(t, c.name, err)
	}
}

func electrolyteGood() []float64 { return []float64{0.39, 0.1, 0.2, 0, 2, 1.2, 1, 1, 1, 1, 1} }

// Given a bad salt or molality, when called, then InvalidInputError has the Rust name.
func TestElectrolyteInvalidSalt(t *testing.T) {
	for _, c := range []struct {
		at    int
		value float64
		name  string
	}{
		{0, 0, "a_phi"},
		{1, math.NaN(), "beta0"},
		{2, math.Inf(1), "beta1"},
		{3, math.NaN(), "c_phi"},
		{4, 0, "alpha"},
		{6, 0, "z_m"},
		{7, 0, "z_x"},
		{8, 0, "nu_m"},
		{9, 0, "nu_x"},
		{9, 2, "nu_x"},
		{10, -1, "molality"},
		{10, math.NaN(), "molality"},
	} {
		a := electrolyteGood()
		a[c.at] = c.value
		for _, function := range []string{"pitzer_ln_gamma", "pitzer_osmotic_coefficient"} {
			_, err := electrolyteCalls()[function](a)
			electrolyteInvalid(t, c.name, err)
		}
	}
}

// Given overflow or float32 inputs, when called, then the Rust behavior holds.
func TestElectrolyteOverflowAndFloat32(t *testing.T) {
	_, e1 := DhllLnGamma(math.MaxFloat64, 3, 3, 4)
	_, e2 := DhllLnGamma(float32(1e30), 3, 3, 1e30)
	_, e3 := PitzerLnGamma(electrolyteSalt(electrolyteGood()), math.MaxFloat64)
	for _, err := range []error{e1, e2, e3} {
		binaryCheck(t, errors.Is(err, ErrNoValue), err)
	}
	a, i := float32(1.17), float32(0.3)
	wide, err := DaviesLnGamma(float64(a), 2, 1, float64(i))
	binaryCheck(t, err == nil, err)
	narrow, err := DaviesLnGamma(a, 2, 1, i)
	binaryCheck(t, err == nil && narrow == float32(wide), narrow, wide, err)
}
