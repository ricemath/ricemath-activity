package activity

import (
	"errors"
	"math"
	"testing"
)

func vleCall[T Float](c replayCase, temp T, z []T, dew bool) ([]T, error) {
	n := rowLen(c, "n", len(z))
	lambda, err := NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if err != nil {
		return nil, err
	}
	w := make([]float64, n)
	gamma := func(x, lg []T) error { return WilsonLnGamma(&lambda, temp, x, w, lg) }
	out, psat := make([]T, rowLen(c, "out", n)), conv[T](c["psat"])
	var p T
	if dew {
		p, err = DewPressure(psat, z, gamma, make([]T, rowLen(c, "work", n)), out)
	} else {
		p, err = BubblePressure(psat, z, gamma, out)
	}
	return append([]T{p}, out...), err
}

func replayVLE[T Float](t *testing.T) {
	counts := map[string][2]int{"bubble_pressure": {113, 7}, "dew_pressure": {114, 8}}
	if is32[T]() {
		counts = map[string][2]int{"bubble_pressure": {109, 9}, "dew_pressure": {110, 10}}
	}
	for key, count := range counts {
		r := replay(t, fileOf[T](), key, func(c replayCase, temp T, z []T) ([]T, error) { return vleCall(c, temp, z, key == "dew_pressure") })
		binaryCheck(t, r.Rows == count[0] && r.ErrorRows == count[1], key, r)
		t.Logf("%s %s: %+v", fileOf[T](), key, r)
	}
}

// Given both generated files, when bubble and dew functions replay, then all pressure, fraction and error rows agree.
func TestBubblePressureDewPressureReplay(t *testing.T) { replayVLE[float64](t); replayVLE[float32](t) }

// Given liquid mixtures including pure endpoints, when bubble/dew/bubble runs, then pressures and compositions round trip.
func TestBubblePressureDewPressureRoundTrips(t *testing.T) {
	lambda, err := NewInteraction(2, []float64{0, 0.2, -0.1, 0}, nil, nil, nil)
	binaryCheck(t, err == nil, err)
	gamma := func(x, lg []float64) error { return WilsonLnGamma(&lambda, 330, x, make([]float64, 2), lg) }
	for _, x := range [][]float64{{0.2, 0.8}, {0, 1}, {1, 0}, {0.7, 0.3}} {
		y, back, work, vapor := make([]float64, 2), make([]float64, 2), make([]float64, 3), make([]float64, 2)
		p, e := BubblePressure([]float64{20, 80}, x, gamma, y)
		binaryCheck(t, e == nil && math.Abs(y[0]+y[1]-1) < 1e-15, e, y)
		pd, e := DewPressure([]float64{20, 80}, y, gamma, work, back)
		binaryCheck(t, e == nil && math.Abs(pd-p) <= 1e-13*p, e, p, pd)
		pb, e := BubblePressure([]float64{20, 80}, back, gamma, vapor)
		binaryCheck(t, e == nil && math.Abs(pb-pd) <= 1e-13*pd, e, pb, pd)
		for i := range x {
			binaryCheck(t, math.Abs(x[i]-back[i]) < 1e-12 && math.Abs(y[i]-vapor[i]) < 1e-12, x, back, y, vapor)
		}
		binaryCheck(t, work[2] == 0, work)
	}
}

// Given ideal Wilson interactions, when bubble pressure runs, then Raoult pressure and normalized vapor result.
func TestBubblePressureRaoultLimit(t *testing.T) {
	c := replayCase{"n": {3}, "psat": {20, 50, 80}}
	out, err := vleCall(c, 300.0, []float64{0.2, 0.3, 0.5}, false)
	expected := 0.2*20 + 0.3*50 + 0.5*80
	binaryCheck(t, err == nil && math.Abs(out[0]-expected) <= 1e-15*expected, err, out)
	binaryCheck(t, math.Abs(out[1]+out[2]+out[3]-1) < 1e-15, out)
}

// Given invalid inputs, when VLE runs, then validation precedes closure invocation in signature order.
func TestBubblePressureDewPressureInputChecksBeforeClosure(t *testing.T) {
	fail := func(_, _ []float64) error { t.Fatal("closure called before validation"); return nil }
	for _, psat := range [][]float64{nil, {0, 1}, {-1, 1}, {math.NaN(), 1}, {math.Inf(1), 1}} {
		_, err := BubblePressure(psat, nil, fail, nil)
		binaryCheck(t, errorMatches("InvalidInput:psat", err), err)
		_, err = DewPressure(psat, nil, fail, nil, nil)
		binaryCheck(t, errorMatches("InvalidInput:psat", err), err)
	}
	for _, z := range [][]float64{nil, {-1, 2}, {0, 0}, {math.NaN(), 1}, {math.Inf(1), 1}, {math.MaxFloat64, math.MaxFloat64}} {
		_, err := BubblePressure([]float64{1, 1}, z, fail, nil)
		binaryCheck(t, errorMatches("InvalidInput:x", err), err)
		_, err = DewPressure([]float64{1, 1}, z, fail, nil, nil)
		binaryCheck(t, errorMatches("InvalidInput:y", err), err)
	}
	_, err := BubblePressure([]float64{1, 1}, []float64{1, 1}, fail, nil)
	binaryCheck(t, errorMatches("InvalidInput:y", err), err)
	_, err = DewPressure([]float64{1, 1}, []float64{1, 1}, fail, nil, nil)
	binaryCheck(t, errorMatches("InvalidInput:work", err), err)
	_, err = DewPressure([]float64{1, 1}, []float64{1, 1}, fail, make([]float64, 2), nil)
	binaryCheck(t, errorMatches("InvalidInput:x", err), err)
}

// Given closure errors, nonfinite logarithms or oscillation, when VLE runs, then errors propagate or report the exact iteration limit.
func TestBubblePressureDewPressureNonfiniteAndIterationLimit(t *testing.T) {
	out, work := make([]float64, 2), make([]float64, 2)
	sentinel := &NotConvergedError{Steps: 0}
	fail := func(_, _ []float64) error { return sentinel }
	bad := func(_, lg []float64) error {
		for i := range lg {
			lg[i] = math.Inf(1)
		}
		return nil
	}
	for _, c := range []struct {
		callback func([]float64, []float64) error
		want     error
	}{{fail, sentinel}, {bad, ErrNoValue}} {
		_, a := BubblePressure([]float64{1, 1}, []float64{1, 1}, c.callback, out)
		_, b := DewPressure([]float64{1, 1}, []float64{1, 1}, c.callback, work, out)
		binaryCheck(t, errors.Is(a, c.want) && errors.Is(b, c.want), a, b)
	}
	calls := 0
	oscillate := func(_, lg []float64) error {
		calls++
		for i := range lg {
			lg[i] = -1
			if calls%2 == 0 {
				lg[i] = 1
			}
		}
		return nil
	}
	_, err := DewPressure([]float64{1, 1}, []float64{1, 1}, oscillate, work, out)
	var limit *NotConvergedError
	binaryCheck(t, errors.As(err, &limit) && limit.Steps == DewSteps && calls == int(DewSteps), err, calls)
}
