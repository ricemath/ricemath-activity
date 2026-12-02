package activity

import (
	"math"
	"testing"
)

var unifacDortmund = unifacModel{"unifac_dortmund", UnifacDortmundLnGamma[float64], UnifacDortmundGibbsExcess[float64], UnifacDortmundLnGamma[float32], UnifacDortmundGibbsExcess[float32]}

func TestUnifacDortmundLnGammaReplayF64(t *testing.T)     { unifacReplay(t, "unifac_dortmund_ln_gamma", UnifacDortmundLnGamma[float64], UnifacDortmundGibbsExcess[float64], false) }
func TestUnifacDortmundLnGammaReplayF32(t *testing.T)     { unifacReplay(t, "unifac_dortmund_ln_gamma", UnifacDortmundLnGamma[float32], UnifacDortmundGibbsExcess[float32], false) }
func TestUnifacDortmundGibbsExcessReplayF64(t *testing.T) { unifacReplay(t, "unifac_dortmund_gibbs_excess", UnifacDortmundLnGamma[float64], UnifacDortmundGibbsExcess[float64], true) }
func TestUnifacDortmundGibbsExcessReplayF32(t *testing.T) { unifacReplay(t, "unifac_dortmund_gibbs_excess", UnifacDortmundLnGamma[float32], UnifacDortmundGibbsExcess[float32], true) }

func TestUnifacDortmundGibbsExcessIsTheMeanOfLnGamma(t *testing.T) { unifacDortmund.checkMean(t) }
func TestUnifacDortmundLnGammaGibbsDuhem(t *testing.T)             { unifacDortmund.checkDuhem(t) }
func TestUnifacDortmundLnGammaF32IsTheRoundedF64(t *testing.T)     { unifacDortmund.checkRounded(t) }
func TestUnifacDortmundLnGammaInputChecksInOrder(t *testing.T)     { unifacDortmund.checkInputOrder(t) }

// Given the same groups, when both models run, then they differ only by the combinatorial term.
func TestUnifacDortmundLnGammaResidualMatchesOriginal(t *testing.T) {
	r, q := make([]float64, 3), make([]float64, 3)
	for i := range 3 {
		for k := range 3 {
			r[i] += unifacNu[i*3+k] * unifacR[k]
			q[i] += unifacNu[i*3+k] * unifacQ[k]
		}
	}
	for _, x := range [][]float64{{0.2, 0.3, 0.5}, {0, 0, 1}, {0.01, 0.98, 0.01}} {
		modified, _ := unifacDortmund.mixture(t, x, []int{0, 0, 1}, 2)
		original, _ := unifacOriginal.mixture(t, x, []int{0, 0, 1}, 2)
		rs, qs, ws := 0.0, 0.0, 0.0
		for i := range x {
			rs, qs, ws = rs+x[i]*r[i], qs+x[i]*q[i], ws+x[i]*math.Pow(r[i], 0.75)
		}
		for i := range x {
			v, f, w := r[i]/rs, q[i]/qs, math.Pow(r[i], 0.75)/ws
			surface := (5 * q[i]) * ((1 - v/f) + math.Log(v/f))
			origC, modC := ((1-v)+math.Log(v))-surface, ((1-w)+math.Log(w))-surface
			binaryCheck(t, math.Abs((modified[i]-modC)-(original[i]-origC)) < 1e-14, i, modified[i], original[i])
		}
	}
}
