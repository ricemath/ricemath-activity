package activity

import (
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func wilsonCall[T Float](c replayCase, temp T, x []T, energy bool) ([]T, error) {
	n := rowLen(c, "n", len(x))
	lambda, err := NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if err != nil {
		return nil, err
	}
	if energy {
		v, e := WilsonGibbsExcess(&lambda, temp, x)
		return []T{v}, e
	}
	out := make([]T, rowLen(c, "out", n))
	err = WilsonLnGamma(&lambda, temp, x, make([]float64, rowLen(c, "work", n)), out)
	return out, err
}

func replayWilson[T Float](t *testing.T) {
	for key, count := range map[string][2]int{"wilson_ln_gamma": {237, 19}, "wilson_gibbs_excess": {111, 17}} {
		r := replay(t, fileOf[T](), key, func(c replayCase, temp T, x []T) ([]T, error) {
			return wilsonCall(c, temp, x, strings.HasSuffix(key, "gibbs_excess"))
		})
		binaryCheck(t, r.Rows == count[0] && r.ErrorRows == count[1], key, r)
		t.Logf("%s %s: %+v", fileOf[T](), key, r)
	}
}

// Given both generated fixture files, when Wilson functions run, then all O/S rows and error names agree.
func TestWilsonLnGammaWilsonGibbsExcessReplay(t *testing.T) {
	replayWilson[float64](t)
	replayWilson[float32](t)
}

func wilsonTernary(t *testing.T, x []float64) ([]float64, float64) {
	t.Helper()
	c := wilsonParameters()
	lg, err := wilsonCall(c, 330.0, x, false)
	binaryCheck(t, err == nil, err)
	g, err := wilsonCall(c, 330.0, x, true)
	binaryCheck(t, err == nil, err)
	return lg, g[0]
}

func wilsonParameters() replayCase {
	return replayCase{"n": {3}, "a": {0, 0.2, -0.1, 0.3, 0, 0.05, -0.4, 0.1, 0}, "b": {0, -200, 100, -50, 0, -300, 150, -80, 0}}
}

// Given ternary mixtures, when energy and logarithms run, then energy equals their composition mean.
func TestWilsonGibbsExcessMean(t *testing.T) {
	for _, x := range [][]float64{{0.2, 0.3, 0.5}, {0.6, 0, 0.4}, {0.01, 0.98, 0.01}} {
		lg, g := wilsonTernary(t, x)
		mean := 0.0
		for i := range x {
			mean += float64(x[i] * lg[i])
		}
		binaryCheck(t, math.Abs(mean-g) <= 1e-15*math.Max(math.Abs(g), 1), x, mean, g)
	}
}

// Given central composition differences, when logarithms change, then the Gibbs-Duhem weighted sum vanishes.
func TestWilsonLnGammaGibbsDuhem(t *testing.T) {
	const h = 1e-6
	for _, x0 := range []float64{0.1, 0.4, 0.7} {
		x := []float64{x0, 0.6 - x0/2, 0.4 - x0/2}
		up, _ := wilsonTernary(t, []float64{x[0] + h, x[1] - h/2, x[2] - h/2})
		down, _ := wilsonTernary(t, []float64{x[0] - h, x[1] + h/2, x[2] + h/2})
		sum := 0.0
		for i := range x {
			sum += (x[i] * (up[i] - down[i])) / (2 * h)
		}
		binaryCheck(t, math.Abs(sum) < 1e-8, x, sum)
	}
}

// Given scaled and permuted amounts, when Wilson runs, then bits are scale invariant and values permute.
func TestWilsonLnGammaScaleAndPermutation(t *testing.T) {
	lg, g := wilsonTernary(t, []float64{0.2, 0.3, 0.5})
	lg2, g2 := wilsonTernary(t, []float64{0.4, 0.6, 1})
	binaryCheck(t, slices.EqualFunc(lg, lg2, func(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }) && math.Float64bits(g) == math.Float64bits(g2), "scale")
	c, p := wilsonParameters(), []int{1, 0, 2}
	for _, key := range []string{"a", "b"} {
		old := slices.Clone(c[key])
		for k := range old {
			c[key][k] = old[p[k/3]*3+p[k%3]]
		}
	}
	out, err := wilsonCall(c, 330.0, []float64{0.3, 0.2, 0.5}, false)
	binaryCheck(t, err == nil, err)
	for i, j := range p {
		binaryCheck(t, math.Abs(out[i]-lg[j]) < 1e-15, i, out, lg)
	}
}

// Given zero interaction energies, when Wilson runs, then both dimensionless outputs vanish.
func TestWilsonLnGammaWilsonGibbsExcessIdealLimit(t *testing.T) {
	c, x := replayCase{"n": {3}}, []float64{0.2, 0.3, 0.5}
	for _, energy := range []bool{false, true} {
		out, err := wilsonCall(c, 300.0, x, energy)
		binaryCheck(t, err == nil, err)
		for _, v := range out {
			binaryCheck(t, math.Abs(v) < 1e-15, out)
		}
	}
}

// Given exactly widened float32 inputs, when both types run, then float32 equals rounded float64 bits.
func TestWilsonLnGammaWilsonGibbsExcessRounding(t *testing.T) {
	c := wilsonParameters()
	for k, v := range c {
		c[k] = toNumbers(conv[float32](v))
	}
	for _, energy := range []bool{false, true} {
		small, e := wilsonCall(c, float32(330), []float32{0.25, 0.25, 0.5}, energy)
		wide, f := wilsonCall(c, 330.0, []float64{0.25, 0.25, 0.5}, energy)
		binaryCheck(t, e == nil && f == nil, e, f)
		binaryCheck(t, slices.EqualFunc(small, wide, func(a float32, b float64) bool { return math.Float32bits(a) == math.Float32bits(float32(b)) }), small, wide)
	}
}

// Given multiple invalid arguments, when Wilson runs, then the first invalid argument wins.
func TestWilsonLnGammaInputChecks(t *testing.T) {
	lambda, err := NewInteraction(2, []float64{0, 0.1, 0.2, 0}, nil, nil, nil)
	binaryCheck(t, err == nil, err)
	for _, c := range []struct {
		temp float64
		x    []float64
		w, o int
		name string
	}{
		{300, []float64{1, 1}, 2, 2, ""},
		{0, []float64{-1, 1}, 0, 0, "t"},
		{300, []float64{-1, 1}, 0, 0, "x"},
		{300, []float64{1, 1}, 1, 0, "work"},
		{300, []float64{1, 1}, 2, 1, "out"},
	} {
		err = WilsonLnGamma(&lambda, c.temp, c.x, make([]float64, c.w), make([]float64, c.o))
		binaryCheck(t, c.name == "" && err == nil || errorMatches("InvalidInput:"+c.name, err), c, err)
	}
	_, err = WilsonGibbsExcess(&lambda, math.NaN(), []float64{1, 1})
	binaryCheck(t, errorMatches("InvalidInput:t", err), err)
}

// Given the eight Rust model modules, when their public function set changes, then a missing or extra Go mapping fails.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"margules_ln_gamma": MargulesLnGamma[float64], "margules_gibbs_excess": MargulesGibbsExcess[float64],
		"margules_ln_gamma_dx": MargulesLnGammaDx[float64], "margules_stability": MargulesStability[float64],
		"van_laar_ln_gamma": VanLaarLnGamma[float64], "van_laar_gibbs_excess": VanLaarGibbsExcess[float64],
		"van_laar_ln_gamma_dx": VanLaarLnGammaDx[float64], "van_laar_stability": VanLaarStability[float64],
		"nrtl_ln_gamma": NrtlLnGamma[float64], "nrtl_gibbs_excess": NrtlGibbsExcess[float64], "nrtl_ln_gamma_dn": NrtlLnGammaDn[float64],
		"regular_ln_gamma": RegularLnGamma[float64], "regular_gibbs_excess": RegularGibbsExcess[float64], "regular_ln_gamma_dn": RegularLnGammaDn[float64],
		"regular_flory_huggins_ln_gamma": RegularFloryHugginsLnGamma[float64], "regular_flory_huggins_gibbs_excess": RegularFloryHugginsGibbsExcess[float64], "regular_flory_huggins_ln_gamma_dn": RegularFloryHugginsLnGammaDn[float64],
		"unifac_ln_gamma": UnifacLnGamma[float64], "unifac_gibbs_excess": UnifacGibbsExcess[float64], "unifac_work_len": UnifacWorkLen,
		"unifac_dortmund_ln_gamma": UnifacDortmundLnGamma[float64], "unifac_dortmund_gibbs_excess": UnifacDortmundGibbsExcess[float64],
		"uniquac_ln_gamma": UniquacLnGamma[float64], "uniquac_gibbs_excess": UniquacGibbsExcess[float64], "uniquac_ln_gamma_dn": UniquacLnGammaDn[float64],
		"bubble_pressure": BubblePressure[float64], "dew_pressure": DewPressure[float64],
		"wilson_ln_gamma": WilsonLnGamma[float64], "wilson_gibbs_excess": WilsonGibbsExcess[float64],
	}
	names := map[string]bool{}
	declaration := regexp.MustCompile(`(?m)^pub (?:const )?fn ([A-Za-z_][A-Za-z0-9_]*)`)
	for _, module := range []string{"binary", "nrtl", "regular", "unifac", "unifac_dortmund", "uniquac", "vle", "wilson"} {
		source, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		binaryCheck(t, err == nil, err)
		sourceText, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range declaration.FindAllStringSubmatch(sourceText, -1) {
			names[match[1]] = true
		}
	}
	binaryCheck(t, len(names) == 29 && len(ports) == len(names), names, len(ports))
	for name, value := range ports {
		binaryCheck(t, names[name] && reflect.TypeOf(value).Kind() == reflect.Func, name)
	}
}
