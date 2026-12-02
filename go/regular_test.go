package activity

import (
	"math"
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
