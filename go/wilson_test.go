package activity

import (
	"io/fs"
	"math"
	"regexp"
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

func replayWilsonVLE[T Float](t *testing.T) {
	for key, count := range map[string][2]int{"wilson_ln_gamma": {237, 19}, "wilson_gibbs_excess": {111, 17}, "bubble_pressure": {113, 7}, "dew_pressure": {114, 8}} {
		vle := strings.HasSuffix(key, "pressure")
		if vle && is32[T]() {
			count[0] -= 4
			count[1] += 2
		}
		r := replay(t, fileOf[T](), key, func(c replayCase, temp T, x []T) ([]T, error) {
			if vle {
				return vleCall(c, temp, x, key == "dew_pressure")
			}
			return wilsonCall(c, temp, x, key == "wilson_gibbs_excess")
		})
		binaryCheck(t, r.Rows == count[0] && r.ErrorRows == count[1], key, r)
		t.Logf("%s %s: %+v", fileOf[T](), key, r)
	}
}

// Given generated references, when both types replay all four functions, then values and named errors agree.
func TestWilsonLnGammaWilsonGibbsExcessBubblePressureDewPressureReplay(t *testing.T) {
	replayWilsonVLE[float64](t)
	replayWilsonVLE[float32](t)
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
		"wilson_ln_gamma_dt":              WilsonLnGammaDt[float64],
		"wilson_excess_enthalpy":          WilsonExcessEnthalpy[float64],
		"wilson_ln_gamma_dn":              WilsonLnGammaDn[float64],
		"nrtl_ln_gamma_dt":                NrtlLnGammaDt[float64],
		"nrtl_excess_enthalpy":            NrtlExcessEnthalpy[float64],
		"uniquac_ln_gamma_dt":             UniquacLnGammaDt[float64],
		"uniquac_excess_enthalpy":         UniquacExcessEnthalpy[float64],
		"unifac_ln_gamma_dt":              UnifacLnGammaDt[float64],
		"unifac_excess_enthalpy":          UnifacExcessEnthalpy[float64],
		"unifac_ln_gamma_dn":              UnifacLnGammaDn[float64],
		"unifac_dortmund_ln_gamma_dt":     UnifacDortmundLnGammaDt[float64],
		"unifac_dortmund_excess_enthalpy": UnifacDortmundExcessEnthalpy[float64],
		"unifac_dortmund_ln_gamma_dn":     UnifacDortmundLnGammaDn[float64],
		"unifac_dt_work_len":              UnifacDtWorkLen,
		"unifac_dn_work_len":              UnifacDnWorkLen,
	}
	names := map[string]bool{}
	declaration := regexp.MustCompile(`(?m)^pub (?:const )?fn ([A-Za-z_][A-Za-z0-9_]*)`)
	for _, module := range []string{"binary", "nrtl", "regular", "unifac", "unifac_dortmund", "uniquac", "vle", "wilson", "derivatives_t", "derivatives_n", "unifac_derivatives"} {
		source, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		binaryCheck(t, err == nil, err)
		sourceText, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range declaration.FindAllStringSubmatch(sourceText, -1) {
			names[match[1]] = true
		}
	}
	binaryCheck(t, len(names) == 44 && len(ports) == len(names), names, len(ports))
	for name, value := range ports {
		binaryCheck(t, names[name] && value != nil, name)
	}
}
