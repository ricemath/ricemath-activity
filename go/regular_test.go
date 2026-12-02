package activity

import (
	"math"
	"slices"
	"strings"
	"testing"
)

func regularCall[T Float](c replayCase, temp T, x []T, mode, bad string) ([]T, error) {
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
	flory := strings.HasPrefix(mode, "flory_huggins_")
	if strings.HasSuffix(mode, "gibbs_excess") {
		f := RegularGibbsExcess[T]
		if flory {
			f = RegularFloryHugginsGibbsExcess[T]
		}
		g, e := f(v, d, temp, x)
		return []T{g}, e
	}
	n := len(v)
	f := RegularLnGamma[T]
	if flory {
		f = RegularFloryHugginsLnGamma[T]
	}
	if strings.HasSuffix(mode, "_dn") {
		n *= n
		f = RegularLnGammaDn[T]
		if flory {
			f = RegularFloryHugginsLnGammaDn[T]
		}
	}
	if bad == "out" {
		n = 0
	}
	out := make([]T, rowLen(c, "out", n))
	e := f(v, d, temp, x, out)
	return out, e
}

// Given generated O/S rows, when both types run, then bounds and named errors hold.
func TestRegularLnGammaReplay(t *testing.T) {
	replayModels[float64](t, true)
	replayModels[float32](t, true)
}

func TestRegularLnGammaDnReplay(t *testing.T) { replayDn[float64](t, true); replayDn[float32](t, true) }

// Given Rust property cases, when each model runs, then means, scaling, ideal limits and f32 rounding hold.
func TestRegularLnGammaAndNrtlLnGammaProperties(t *testing.T) {
	cs := cases(t)
	for _, id := range []int{101, 401, 402} {
		c := cs[id]
		n := len(c["v"])
		call, small := regularCall[float64], regularCall[float32]
		modes := []string{"ln_gamma", "flory_huggins_ln_gamma"}
		if id == 101 {
			n = int(c["n"][0])
			call, small = nrtlCall[float64], nrtlCall[float32]
			modes = []string{"ln_gamma"}
		}
		for _, mode := range modes {
			for _, x0 := range []float64{0.1, 0.4, 0.7, 1} {
				x := make([]float64, n)
				for i := range x {
					x[i] = (1 - x0) / float64(n-1)
				}
				x[0] = x0
				lg, e := call(c, 330, x, mode, "-")
				g, f := call(c, 330, x, strings.Replace(mode, "ln_gamma", "gibbs_excess", 1), "-")
				binaryCheck(t, e == nil && f == nil, e, f)
				mean := 0.0
				for i := range x {
					mean += x[i] * lg[i]
				}
				binaryCheck(t, math.Abs(mean-g[0]) < 1e-14, "Gibbs mean", id, x, lg, g)
				xx := make([]float64, n)
				for i := range x {
					xx[i] = 2 * x[i]
				}
				scaled, e := call(c, 330, xx, mode, "-")
				binaryCheck(t, e == nil && slices.Equal(lg, scaled), "amounts scale", e)
				scaled, e = call(c, 330, xx, strings.Replace(mode, "ln_gamma", "gibbs_excess", 1), "-")
				binaryCheck(t, e == nil && g[0] == scaled[0], "energy scale", e)
				if x0 == 1 {
					binaryCheck(t, math.Abs(lg[0]) < 1e-14 && math.Abs(g[0]) < 1e-14, "pure", lg, g)
					continue
				}
				checkNumericDuhem(t, c, x, mode, call)
				checkModelRounding(t, c, x, mode, call, small)
			}
		}
	}
}

// Given zero interactions or equal solubilities, when evaluated, then ideal limits and size entropy hold.
func TestRegularFloryHugginsLnGammaAndNrtlLnGammaIdeal(t *testing.T) {
	p, _ := NewInteraction[float64](2, nil, nil, nil, nil)
	o, d := make([]float64, 2), make([]float64, 4)
	a := []float64{0.3, 0.3, 0.3, 0.3}
	x := []float64{0, 1}
	binaryCheck(t, NrtlLnGamma(&p, a, 300, x, make([]float64, 4), o) == nil && slices.Equal(o, []float64{0, 0}), o)
	binaryCheck(t, NrtlLnGammaDn(&p, a, 300, x, make([]float64, 4), d) == nil && slices.Equal(d, []float64{0, 0, 0, 0}), d)
	g, e := NrtlGibbsExcess(&p, a, 300, x)
	binaryCheck(t, e == nil && g == 0, g, e)
	v, delta, x := []float64{1e-4, 2e-4}, []float64{17000, 17000}, []float64{0.25, 0.75}
	binaryCheck(t, RegularLnGamma(v, delta, 300, x, o) == nil && slices.Equal(o, []float64{0, 0}), o)
	g, e = RegularGibbsExcess(v, delta, 300, x)
	binaryCheck(t, e == nil && g == 0, g, e)
	binaryCheck(t, RegularFloryHugginsLnGamma(v, delta, 300, x, o) == nil, o)
	mean := 0.0
	for i := range o {
		r := v[i] / 1.75e-4
		binaryCheck(t, math.Abs(o[i]-(math.Log(r)+1-r)) < 1e-14, o)
		mean += x[i] * math.Log(r)
	}
	g, e = RegularFloryHugginsGibbsExcess(v, delta, 300, x)
	binaryCheck(t, e == nil && math.Abs(g-mean) < 1e-14, g, e)
	delta = []float64{15000, 22000}
	v[1] = v[0]
	binaryCheck(t, RegularLnGamma(v, delta, 300, x, o) == nil, o)
	z := make([]float64, 2)
	binaryCheck(t, RegularFloryHugginsLnGamma(v, delta, 300, x, z) == nil && slices.Equal(o, z), o, z)
	g, e = RegularGibbsExcess(v, delta, 300, x)
	h, f := RegularFloryHugginsGibbsExcess(v, delta, 300, x)
	binaryCheck(t, e == nil && f == nil && g == h, g, h)
}

func checkNumericDuhem(t *testing.T, c replayCase, x []float64, mode string, call func(replayCase, float64, []float64, string, string) ([]float64, error)) {
	up, down := slices.Clone(x), slices.Clone(x)
	up[0] += 1e-6
	up[1] -= 1e-6
	down[0] -= 1e-6
	down[1] += 1e-6
	u, e := call(c, 330, up, mode, "-")
	d, f := call(c, 330, down, mode, "-")
	binaryCheck(t, e == nil && f == nil, e, f)
	gd := 0.0
	for i := range x {
		gd += x[i] * (u[i] - d[i]) / 2e-6
	}
	binaryCheck(t, math.Abs(gd) < 1e-8, "numeric Gibbs-Duhem", gd)
}

func checkModelRounding(t *testing.T, c replayCase, x []float64, mode string, call func(replayCase, float64, []float64, string, string) ([]float64, error), small func(replayCase, float32, []float32, string, string) ([]float32, error)) {
	c32 := replayCase{}
	for k, v := range c {
		c32[k] = toNumbers(conv[float32](v))
	}
	for _, key := range []string{mode, strings.Replace(mode, "ln_gamma", "gibbs_excess", 1)} {
		s, e := small(c32, 330, conv[float32](x), key, "-")
		w, f := call(c32, 330, toNumbers(conv[float32](x)), key, "-")
		binaryCheck(t, e == nil && f == nil, e, f)
		for i := range s {
			binaryCheck(t, s[i] == float32(w[i]), "rounding", key)
		}
	}
}

// Given invalid volumes, solubilities, temperature, amounts or output, when every variant runs, then Rust's argument order holds.
func TestRegularLnGammaInputOrder(t *testing.T) {
	v, d, x := []float64{1e-4, 2e-4}, []float64{10000, 20000}, []float64{1, 1}
	for _, mode := range []string{"ln_gamma", "flory_huggins_ln_gamma", "gibbs_excess", "flory_huggins_gibbs_excess", "ln_gamma_dn", "flory_huggins_ln_gamma_dn"} {
		for _, bad := range [][]float64{nil, {1e-4, 0}, {1e-4, -1}, {1e-4, math.NaN()}, {1e-4, math.Inf(1)}} {
			_, e := regularCall(replayCase{"v": bad, "delta": {-1}}, 0, []float64{-1}, mode, "-")
			checkParameterError(t, e, "v")
		}
		for _, bad := range [][]float64{nil, {-1, 0}, {math.NaN(), 0}, {math.Inf(1), 0}} {
			_, e := regularCall(replayCase{"v": v, "delta": bad}, 0, []float64{-1}, mode, "-")
			checkParameterError(t, e, "delta")
		}
		c := replayCase{"v": v, "delta": d}
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
			_, e := regularCall(c, bad, nil, mode, "-")
			checkParameterError(t, e, "t")
		}
		for _, bad := range [][]float64{nil, {-1, 1}, {math.NaN(), 1}, {math.Inf(1), 1}, {0, 0}, {math.MaxFloat64, math.MaxFloat64}} {
			_, e := regularCall(c, 300, bad, mode, "-")
			checkParameterError(t, e, "x")
		}
		if !strings.HasSuffix(mode, "gibbs_excess") {
			_, e := regularCall(c, 300, x, mode, "out")
			checkParameterError(t, e, "out")
		}
	}
}
