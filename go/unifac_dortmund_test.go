package activity

import (
	"testing"
)

var unifacDortmund = unifacModel{"unifac_dortmund", UnifacDortmundLnGamma[float64], UnifacDortmundGibbsExcess[float64], UnifacDortmundLnGamma[float32], UnifacDortmundGibbsExcess[float32]}

func TestUnifacDortmundLnGammaReplayF64(t *testing.T) {
	unifacReplay(t, "unifac_dortmund_ln_gamma", UnifacDortmundLnGamma[float64], UnifacDortmundGibbsExcess[float64], false)
}

func TestUnifacDortmundLnGammaReplayF32(t *testing.T) {
	unifacReplay(t, "unifac_dortmund_ln_gamma", UnifacDortmundLnGamma[float32], UnifacDortmundGibbsExcess[float32], false)
}

func TestUnifacDortmundGibbsExcessReplayF64(t *testing.T) {
	unifacReplay(t, "unifac_dortmund_gibbs_excess", UnifacDortmundLnGamma[float64], UnifacDortmundGibbsExcess[float64], true)
}

func TestUnifacDortmundGibbsExcessReplayF32(t *testing.T) {
	unifacReplay(t, "unifac_dortmund_gibbs_excess", UnifacDortmundLnGamma[float32], UnifacDortmundGibbsExcess[float32], true)
}

func TestUnifacDortmundGibbsExcessIsTheMeanOfLnGamma(t *testing.T) { unifacDortmund.checkMean(t) }
func TestUnifacDortmundLnGammaGibbsDuhem(t *testing.T)             { unifacDortmund.checkDuhem(t) }
func TestUnifacDortmundLnGammaF32IsTheRoundedF64(t *testing.T)     { unifacDortmund.checkRounded(t) }
func TestUnifacDortmundLnGammaInputChecksInOrder(t *testing.T)     { unifacDortmund.checkInputOrder(t) }
