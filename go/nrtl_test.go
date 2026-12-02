package activity

import (
	"math"
	"strings"
	"testing"
)

func rowLen(c replayCase, key string, n int) int {
	if v := c[key]; len(v) > 0 {
		return int(v[0])
	}
	return n
}

// modelCall adapts all nine public APIs to the fixture replay signature.
func modelCall[T Float](c replayCase, temp T, x []T, key, bad string) ([]T, error) {
	n := rowLen(c, "n", len(c["v"]))
	size, w := n, 2*n
	if strings.HasSuffix(key, "_dn") {
		size *= n
	}
	if bad == "out" {
		size--
	}
	if bad == "work" {
		w = 0
	}
	out, work := make([]T, rowLen(c, "out", size)), make([]float64, rowLen(c, "work", w))
	a, v, d := conv[T](c["alpha"]), conv[T](c["v"]), conv[T](c["delta"])
	tau, e := NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if e != nil && strings.HasPrefix(key, "nrtl_") {
		return nil, e
	}
	switch bad {
	case "alpha_short":
		a = a[:len(a)-1]
	case "alpha_negative":
		a[1] = -1
	case "alpha_nan":
		a[1] = T(math.NaN())
	case "v", "delta", "x":
		map[string][]T{"v": v, "delta": d, "x": x}[bad][0] = T(math.NaN())
	case "t":
		temp = T(math.NaN())
	}
	energy := func(g T, e error) error { out = []T{g}; return e }
	f := map[string]func() error{
		"nrtl_ln_gamma":                      func() error { return NrtlLnGamma(&tau, a, temp, x, work, out) },
		"nrtl_ln_gamma_dn":                   func() error { return NrtlLnGammaDn(&tau, a, temp, x, work, out) },
		"nrtl_gibbs_excess":                  func() error { return energy(NrtlGibbsExcess(&tau, a, temp, x)) },
		"regular_ln_gamma":                   func() error { return RegularLnGamma(v, d, temp, x, out) },
		"regular_ln_gamma_dn":                func() error { return RegularLnGammaDn(v, d, temp, x, out) },
		"regular_gibbs_excess":               func() error { return energy(RegularGibbsExcess(v, d, temp, x)) },
		"regular_flory_huggins_ln_gamma":     func() error { return RegularFloryHugginsLnGamma(v, d, temp, x, out) },
		"regular_flory_huggins_ln_gamma_dn":  func() error { return RegularFloryHugginsLnGammaDn(v, d, temp, x, out) },
		"regular_flory_huggins_gibbs_excess": func() error { return energy(RegularFloryHugginsGibbsExcess(v, d, temp, x)) },
	}[key]
	e = f()
	return out, e
}

// Given generated O/S rows, when both precisions run, then bounds and named errors hold.
func TestNrtlLnGammaAndRegularLnGammaReplay(t *testing.T) {
	replayModels[float64](t)
	replayModels[float32](t)
}

func replayModels[T Float](t *testing.T) {
	for key, count := range map[string][2]int{"nrtl_ln_gamma": {286, 22}, "nrtl_gibbs_excess": {136, 19}, "regular_ln_gamma": {152, 14}, "regular_gibbs_excess": {74, 13}, "regular_flory_huggins_ln_gamma": {152, 14}, "regular_flory_huggins_gibbs_excess": {74, 13}} {
		r := replay[T](t, fileOf[T](), key, func(c replayCase, temp T, x []T) ([]T, error) {
			y, e := modelCall(c, temp, x, key, "-")
			if e == nil && !is32[T]() && len(x) == 2 && float64(temp) > 200 && float64(temp) < 500 {
				checkModelProperties(t, c, float64(temp), toNumbers(x), key, toNumbers(y))
			}
			return y, e
		})
		t.Logf("%s %s: %+v", fileOf[T](), key, r)
		binaryCheck(t, r.Rows == count[0] && r.ErrorRows == count[1], key, r)
	}
	for name, count := range map[string][2]int{"nrtl": {21, 8}, "regular": {28, 10}} {
		col := "change"
		if name == "regular" {
			col = "bad"
		}
		file := "../data/" + name + "_dn" + strings.TrimPrefix(fileOf[T](), "values")
		rows, errs := 0, 0
		for _, r := range table(t, file, "function\tcase\tt\tx\t"+col+"\terror\to\tscale\tk").Rows {
			rows++
			c := cases(t)[int(number(t, r[1]))]
			temp, x := T(number(t, r[2])), conv[T](numbers(t, r[3]))
			got, e := modelCall(c, temp, x, r[0], r[4])
			if r[5] != "-" {
				errs++
				binaryCheck(t, errorMatches(r[5], e), r, e)
				continue
			}
			binaryCheck(t, e == nil, r, e)
			replayValues(t, r, true, got, strings.Join(r, " "), func(ok bool, f string, a ...any) {
				if !ok {
					t.Errorf(f, a...)
				}
			})
			if !is32[T]() {
				checkModelProperties(t, c, float64(temp), toNumbers(x), r[0], toNumbers(got))
			}
		}
		binaryCheck(t, rows == count[0] && errs == count[1], name, rows, errs)
		t.Logf("%s: rows=%d errors=%d", file, rows, errs)
	}
}

func toNumbers[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

// Given several invalid arguments, when activities or derivatives run, then the first Rust argument wins through errors.As.
func TestNrtlLnGammaDnInputOrder(t *testing.T) {
	p, _ := NewInteraction[float64](2, nil, nil, nil, nil)
	good := []float64{0, 0.3, 0.2, 0}
	x := []float64{1, 1}
	for _, f := range []func(*Interaction[float64], []float64, float64, []float64, []float64, []float64) error{NrtlLnGamma[float64], NrtlLnGammaDn[float64]} {
		for _, a := range [][]float64{good[:3], {0, -1, 0, 0}, {0, math.NaN(), 0, 0}, {0, math.Inf(1), 0, 0}} {
			checkParameterError(t, f(&p, a, 0, nil, nil, nil), "alpha")
		}
		checkParameterError(t, f(&p, good, 0, nil, nil, nil), "t")
		for _, bad := range [][]float64{nil, {-1, 1}, {math.NaN(), 1}, {math.Inf(1), 1}, {0, 0}, {math.MaxFloat64, math.MaxFloat64}} {
			checkParameterError(t, f(&p, good, 300, bad, nil, nil), "x")
		}
		checkParameterError(t, f(&p, good, 300, x, make([]float64, 3), nil), "work")
		checkParameterError(t, f(&p, good, 300, x, make([]float64, 4), nil), "out")
	}
}
