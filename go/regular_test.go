package activity

import (
	"math"
	"slices"
	"strings"
	"testing"
)

// Given activities and derivatives, when perturbed, then scaling, rounding, Gibbs mean, symmetry and Gibbs-Duhem hold.
func TestRegularLnGammaAndNrtlLnGammaProperties(t *testing.T) {
	cs := cases(t)
	for _, id := range []int{101, 401, 402} {
		for _, prefix := range []string{"nrtl_", "regular_", "regular_flory_huggins_"} {
			if (id == 101) != strings.HasPrefix(prefix, "nrtl") {
				continue
			}
			for _, x := range [][]float64{{0.1, 0.9}, {0.4, 0.6}, {0.7, 0.3}, {0, 1}, {1, 0}} {
				for _, suffix := range []string{"ln_gamma", "gibbs_excess", "ln_gamma_dn"} {
					c := replayCase{}
					for k, v := range cs[id] {
						c[k] = toNumbers(conv[float32](v))
					}
					key := prefix + suffix
					y, e := modelCall(c, 330.0, x, key, "-")
					binaryCheck(t, e == nil, key, e)
					checkModelProperties(t, c, 330, x, key, y)
				}
			}
		}
	}
}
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
