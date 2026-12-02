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

func nrtlCall[T Float](c replayCase, temp T, x []T, mode, change string) ([]T, error) {
	n := int(c["n"][0])
	tau, e := NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if e != nil {
		return nil, e
	}
	a := conv[T](c["alpha"])
	switch change {
	case "alpha_short":
		a = a[:len(a)-1]
	case "alpha_negative":
		a[1] = -1
	case "alpha_nan":
		a[1] = T(math.NaN())
	}
	if mode == "gibbs_excess" {
		v, e := NrtlGibbsExcess(&tau, a, temp, x)
		return []T{v}, e
	}
	size := n
	if mode == "ln_gamma_dn" {
		size = n * n
	}
	w := 2 * n
	if change == "work" {
		w = 0
	}
	if change == "out" {
		size--
	}
	out := make([]T, rowLen(c, "out", size))
	work := make([]float64, rowLen(c, "work", w))
	f := NrtlLnGamma[T]
	if mode == "ln_gamma_dn" {
		f = NrtlLnGammaDn[T]
	}
	e = f(&tau, a, temp, x, work, out)
	return out, e
}

// Given generated O/S rows, when both types run, then bounds and named errors hold.
func TestNrtlLnGammaReplay(t *testing.T) {
	replayModels[float64](t, false)
	replayModels[float32](t, false)
}

func replayModels[T Float](t *testing.T, regular bool) {
	keys := map[string][2]int{"nrtl_ln_gamma": {286, 22}, "nrtl_gibbs_excess": {136, 19}}
	if regular {
		keys = map[string][2]int{"regular_ln_gamma": {152, 14}, "regular_gibbs_excess": {74, 13}, "regular_flory_huggins_ln_gamma": {152, 14}, "regular_flory_huggins_gibbs_excess": {74, 13}}
	}
	for key, count := range keys {
		r := replay[T](t, fileOf[T](), key, func(c replayCase, temp T, x []T) ([]T, error) {
			if regular {
				return regularCall(c, temp, x, strings.TrimPrefix(key, "regular_"), "-")
			}
			return nrtlCall(c, temp, x, strings.TrimPrefix(key, "nrtl_"), "-")
		})
		t.Logf("%s %s: %+v", fileOf[T](), key, r)
		binaryCheck(t, r.Rows == count[0] && r.ErrorRows == count[1], key, r)
	}
}

// Given derivative O/S rows, when replayed, then errors, rounding and thermodynamic properties hold.
func TestNrtlLnGammaDnReplay(t *testing.T) { replayDn[float64](t, false); replayDn[float32](t, false) }

func replayDn[T Float](t *testing.T, regular bool) {
	name, col := "nrtl_dn", "change"
	if regular {
		name, col = "regular_dn", "bad"
	}
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	cs := cases(t)
	rows, errs := 0, 0
	for _, r := range table(t, "../data/"+name+suffix, "function\tcase\tt\tx\t"+col+"\terror\to\tscale\tk").Rows {
		rows++
		c := cs[int(number(t, r[1]))]
		temp := T(number(t, r[2]))
		x := conv[T](numbers(t, r[3]))
		mode := strings.TrimPrefix(r[0], "nrtl_")
		if regular {
			mode = strings.TrimPrefix(r[0], "regular_")
		}
		call := nrtlCall[T]
		wide := nrtlCall[float64]
		if regular {
			call = regularCall[T]
			wide = regularCall[float64]
		}
		got, e := call(c, temp, x, mode, r[4])
		if r[5] != "-" {
			errs++
			binaryCheck(t, errorMatches(r[5], e), r, e)
			continue
		}
		binaryCheck(t, e == nil, r, e)
		checkDerivativeRow(t, c, temp, x, mode, r, got, call, wide)
	}
	wantRows, wantErrs := 21, 8
	if regular {
		wantRows, wantErrs = 28, 10
	}
	binaryCheck(t, rows == wantRows && errs == wantErrs, name, rows, errs)
	t.Logf("%s%s: rows=%d errors=%d", name, suffix, rows, errs)
}

func toNumbers[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

func derivativeProperties(t *testing.T, c replayCase, temp float64, x []float64, mode string, d []float64, call func(replayCase, float64, []float64, string, string) ([]float64, error)) {
	n := len(x)
	sum, largest := 0.0, 0.0
	for _, v := range x {
		sum += v
	}
	for _, v := range d {
		largest = math.Max(largest, math.Abs(v))
	}
	bound := 256 * float64(epsilon[float64]()) * largest
	for i := range x {
		row, col := 0.0, 0.0
		for j := range x {
			row += x[j] / sum * d[i*n+j]
			col += x[j] / sum * d[j*n+i]
			binaryCheck(t, math.Abs(d[i*n+j]-d[j*n+i]) <= bound, "symmetry", d)
		}
		binaryCheck(t, math.Abs(row) <= bound && math.Abs(col) <= bound, "Gibbs-Duhem", row, col)
		for j := range x {
			if x[j] < 1e-6 {
				continue
			}
			u, l := slices.Clone(x), slices.Clone(x)
			u[j] += 1e-6
			l[j] -= 1e-6
			up, e := call(c, temp, u, strings.TrimSuffix(mode, "_dn"), "-")
			down, f := call(c, temp, l, strings.TrimSuffix(mode, "_dn"), "-")
			binaryCheck(t, e == nil && f == nil, e, f)
			binaryCheck(t, math.Abs(sum*(up[i]-down[i])/2e-6-d[i*n+j]) < 1e-6, "central difference", d)
		}
	}
}

func checkDerivativeRow[T Float](t *testing.T, c replayCase, temp T, x []T, mode string, r []string, got []T, call func(replayCase, T, []T, string, string) ([]T, error), wide func(replayCase, float64, []float64, string, string) ([]float64, error)) {
	want := numbers(t, r[6])
	binaryCheck(t, len(got) == len(want), r)
	scaled := slices.Clone(x)
	for i := range scaled {
		scaled[i] *= 2
	}
	twice, e := call(c, temp, scaled, mode, "-")
	binaryCheck(t, e == nil && slices.Equal(got, twice), r, e)
	exact, e := wide(c, float64(temp), conv[float64](toNumbers(x)), mode, "-")
	binaryCheck(t, e == nil, r, e)
	for i, y := range got {
		binaryCheck(t, math.Abs(float64(y)-want[i]) <= number(t, r[7])*number(t, r[8])*float64(epsilon[T]()), r, got)
		binaryCheck(t, y == T(exact[i]), "rounding", r)
	}
	derivativeProperties(t, c, float64(temp), toNumbers(x), mode, exact, wide)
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
