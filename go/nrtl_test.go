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
	n := len(c["v"])
	nrtl, dn, energy := strings.HasPrefix(key, "nrtl_"), strings.HasSuffix(key, "_dn"), strings.HasSuffix(key, "gibbs_excess")
	if nrtl {
		n = int(c["n"][0])
	}
	size, w := n, 2*n
	if dn {
		size *= n
	}
	if bad == "out" {
		size--
	}
	if bad == "work" {
		w = 0
	}
	out := make([]T, rowLen(c, "out", size))
	if nrtl {
		tau, e := NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
		if e != nil {
			return nil, e
		}
		a := conv[T](c["alpha"])
		switch bad {
		case "alpha_short":
			a = a[:len(a)-1]
		case "alpha_negative":
			a[1] = -1
		case "alpha_nan":
			a[1] = T(math.NaN())
		}
		if energy {
			v, e := NrtlGibbsExcess(&tau, a, temp, x)
			return []T{v}, e
		}
		f := map[bool]func(*Interaction[T], []T, T, []T, []float64, []T) error{false: NrtlLnGamma[T], true: NrtlLnGammaDn[T]}[dn]
		e = f(&tau, a, temp, x, make([]float64, rowLen(c, "work", w)), out)
		return out, e
	}
	v, d := conv[T](c["v"]), conv[T](c["delta"])
	switch bad {
	case "v":
		v[0] = T(math.NaN())
	case "delta":
		d[0] = T(math.NaN())
	case "t":
		temp = T(math.NaN())
	case "x":
		x[0] = T(math.NaN())
	}
	if energy {
		f := map[string]func([]T, []T, T, []T) (T, error){"regular_gibbs_excess": RegularGibbsExcess[T], "regular_flory_huggins_gibbs_excess": RegularFloryHugginsGibbsExcess[T]}[key]
		g, e := f(v, d, temp, x)
		return []T{g}, e
	}
	f := map[string]func([]T, []T, T, []T, []T) error{"regular_ln_gamma": RegularLnGamma[T], "regular_flory_huggins_ln_gamma": RegularFloryHugginsLnGamma[T], "regular_ln_gamma_dn": RegularLnGammaDn[T], "regular_flory_huggins_ln_gamma_dn": RegularFloryHugginsLnGammaDn[T]}[key]
	e := f(v, d, temp, x, out)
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
			if e == nil {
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
			checkModelProperties(t, c, float64(temp), toNumbers(x), r[0], toNumbers(got))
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
