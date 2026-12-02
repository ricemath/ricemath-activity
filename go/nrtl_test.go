package activity

import (
	"math"
	"slices"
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

// Given O/S fixtures, when all nine APIs run in both types, then bounds and error names hold.
func replayModels[T Float](t *testing.T) {
	cs := cases(t)
	for name, count := range map[string][2]int{"values": {874, 95}, "nrtl_dn": {21, 8}, "regular_dn": {28, 10}} {
		col, file := "i", fileOf[T]()
		if name != "values" {
			col = map[string]string{"nrtl_dn": "change", "regular_dn": "bad"}[name]
			file = "../data/" + name + strings.TrimPrefix(file, "values")
		}
		report := replayReport{}
		for _, r := range table(t, file, "function\tcase\tt\tx\t"+col+"\terror\to\tscale\tk").Rows {
			if !strings.HasPrefix(r[0], "nrtl_") && !strings.HasPrefix(r[0], "regular_") {
				continue
			}
			report.Rows++
			c, temp, x := cs[int(number(t, r[1]))], T(number(t, r[2])), conv[T](numbers(t, r[3]))
			bad := "-"
			if col != "i" {
				bad = r[4]
			}
			got, e := modelCall(c, temp, x, r[0], bad)
			if r[5] != "-" {
				report.ErrorRows++
				binaryCheck(t, errorMatches(r[5], e), r, e)
				continue
			}
			binaryCheck(t, e == nil, r, e)
			report.WorstError = math.Max(report.WorstError, replayValues(t, r, col != "i", got, strings.Join(r, " "), func(ok bool, f string, a ...any) {
				if !ok {
					t.Errorf(f, a...)
				}
			}))
			if !is32[T]() && (col != "i" || len(x) == 2 && float64(temp) > 200 && float64(temp) < 500) {
				checkModelProperties(t, c, float64(temp), toNumbers(x), r[0], toNumbers(got))
			}
		}
		binaryCheck(t, report.Rows == count[0] && report.ErrorRows == count[1], file, report)
		t.Logf("%s: %+v", file, report)
	}
}

func toNumbers[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

// Given multiple bad inputs, when NRTL runs, then errors.As identifies the first argument.
func TestNrtlLnGammaDnInputOrder(t *testing.T) {
	p, _ := NewInteraction[float64](2, nil, nil, nil, nil)
	for _, f := range []func(*Interaction[float64], []float64, float64, []float64, []float64, []float64) error{NrtlLnGamma[float64], NrtlLnGammaDn[float64]} {
		checkParameterError(t, f(&p, []float64{0, -1, 0, 0}, 0, nil, nil, nil), "alpha")
		checkParameterError(t, f(&p, []float64{0, 0, 0, 0}, 0, nil, nil, nil), "t")
		checkParameterError(t, f(&p, []float64{0, 0, 0, 0}, 300, nil, nil, nil), "x")
	}
}

// Given successful fixture cases, when perturbed, then scaling, rounding and thermodynamic properties hold.
func checkModelProperties(t *testing.T, c replayCase, temp float64, x []float64, key string, y []float64) {
	call := func(x []float64, key string) []float64 {
		v, e := modelCall(c, temp, x, key, "-")
		binaryCheck(t, e == nil, key, e)
		return v
	}
	scaled := slices.Clone(x)
	sum, largest := 0.0, 0.0
	for i := range x {
		sum += x[i]
		scaled[i] *= 2
	}
	binaryCheck(t, slices.Equal(y, call(scaled, key)), "scale", key)
	c32 := replayCase{}
	for k, v := range c {
		c32[k] = toNumbers(conv[float32](v))
	}
	x32 := conv[float32](x)
	small, e := modelCall(c32, float32(temp), x32, key, "-")
	wide, f := modelCall(c32, float64(float32(temp)), toNumbers(x32), key, "-")
	binaryCheck(t, e == nil && f == nil && slices.EqualFunc(small, wide, func(s float32, w float64) bool { return math.Float32bits(s) == math.Float32bits(float32(w)) }), "rounding", key, e, f)
	if strings.HasSuffix(key, "gibbs_excess") {
		mean := 0.0
		lg := call(x, strings.Replace(key, "gibbs_excess", "ln_gamma", 1))
		for i, v := range lg {
			mean += x[i] / sum * v
		}
		binaryCheck(t, math.Abs(mean-y[0]) < 1e-14, "Gibbs mean", key)
		return
	}
	if !strings.HasSuffix(key, "_dn") {
		return
	}
	for _, v := range y {
		largest = math.Max(largest, math.Abs(v))
	}
	bound, n := 256*float64(epsilon[float64]())*largest, len(x)
	for i := range x {
		row, col := 0.0, 0.0
		for j := range x {
			row += x[j] / sum * y[i*n+j]
			col += x[j] / sum * y[j*n+i]
			binaryCheck(t, math.Abs(y[i*n+j]-y[j*n+i]) <= bound, "symmetry", key)
			if x[j] < 1e-6 {
				continue
			}
			up, down := slices.Clone(x), slices.Clone(x)
			up[j] += 1e-6
			down[j] -= 1e-6
			u, d := call(up, strings.TrimSuffix(key, "_dn")), call(down, strings.TrimSuffix(key, "_dn"))
			binaryCheck(t, math.Abs(sum*(u[i]-d[i])/2e-6-y[i*n+j]) < 1e-6, "central difference", key)
		}
		binaryCheck(t, math.Abs(row) <= bound && math.Abs(col) <= bound, "Gibbs-Duhem", key)
	}
}
