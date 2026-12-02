package activity

import "testing"

func TestRegularLnGammaAndNrtlLnGammaReplay(t *testing.T) {
	replayModels[float64](t)
	replayModels[float32](t)
}
