package activity

import (
	"errors"
	"math"
	"testing"
)

type (
	unifacLn[T Float] func(*Groups[T], *Interaction[T], T, []T, []float64, []T) error
	unifacGe[T Float] func(*Groups[T], *Interaction[T], T, []T, []float64) (T, error)
	unifacModel       struct {
		key  string
		ln64 unifacLn[float64]
		ge64 unifacGe[float64]
		ln32 unifacLn[float32]
		ge32 unifacGe[float32]
	}
)

var (
	unifacOriginal = unifacModel{"unifac", UnifacLnGamma[float64], UnifacGibbsExcess[float64], UnifacLnGamma[float32], UnifacGibbsExcess[float32]}
	unifacR        = []float64{0.9, 0.67, 1.0}
	unifacQ        = []float64{0.85, 0.54, 1.2}
	unifacNu       = []float64{2, 4, 0, 1, 1, 1, 0, 2, 2}
)

func unifacCase[T Float](c replayCase, t T, x []T, ln unifacLn[T], ge unifacGe[T], gibbs bool) ([]T, error) {
	n, m := int(c["n"][0]), int(c["m"][0])
	main := make([]int, len(c["main"]))
	for i, v := range c["main"] {
		main[i] = int(v)
	}
	groups, e := NewGroups(n, m, conv[T](c["R"]), conv[T](c["Q"]), main, conv[T](c["nu"]))
	if e != nil {
		return nil, e
	}
	pm := rowLen(c, "pm", m)
	psi, e := NewInteraction(pm, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if e != nil {
		return nil, e
	}
	work := make([]float64, rowLen(c, "work", UnifacWorkLen(n, len(c["R"]))))
	if gibbs {
		v, e := ge(&groups, &psi, t, x, work)
		return []T{v}, e
	}
	out := make([]T, rowLen(c, "out", n))
	return out, ln(&groups, &psi, t, x, work, out)
}

func unifacReplay[T Float](t *testing.T, key string, ln unifacLn[T], ge unifacGe[T], gibbs bool) {
	want := [2]int{180, 20}
	if gibbs {
		want = [2]int{83, 18}
	}
	r := replay(t, fileOf[T](), key, func(c replayCase, temp T, x []T) ([]T, error) {
		return unifacCase(c, temp, x, ln, ge, gibbs)
	})
	binaryCheck(t, r.Rows == want[0] && r.ErrorRows == want[1], key, r)
	t.Logf("%s %s: %+v", fileOf[T](), key, r)
}

func (m unifacModel) mixture(t *testing.T, x []float64, main []int, groupCount int) ([]float64, float64) {
	groups, e := NewGroups(3, groupCount, unifacR, unifacQ, main, unifacNu)
	binaryCheck(t, e == nil, e)
	b := []float64(nil)
	if groupCount == 2 {
		b = []float64{0, -200, 100, 0}
	}
	psi, e := NewInteraction(groupCount, nil, b, nil, nil)
	binaryCheck(t, e == nil, e)
	work, out := make([]float64, 12), make([]float64, 3)
	g, f := m.ge64(&groups, &psi, 330, x, work)
	binaryCheck(t, m.ln64(&groups, &psi, 330, x, work, out) == nil && f == nil, "mixture")
	return out, g
}

func (m unifacModel) checkMean(t *testing.T) {
	for _, x := range [][]float64{{0.2, 0.3, 0.5}, {0, 0, 1}, {0.01, 0.98, 0.01}} {
		lg, g := m.mixture(t, x, []int{0, 0, 1}, 2)
		mean := 0.0
		for i := range x {
			mean += x[i] * lg[i]
		}
		binaryCheck(t, math.Abs(mean-g) < 1e-14, m.key, x, mean, g)
	}
}

func (m unifacModel) checkDuhem(t *testing.T) {
	h := 1e-6
	for _, x0 := range []float64{0.1, 0.4, 0.7} {
		x := []float64{x0, 0.6 - x0/2, 0.4 - x0/2}
		up, _ := m.mixture(t, []float64{x[0] + h, x[1] - h/2, x[2] - h/2}, []int{0, 0, 1}, 2)
		down, _ := m.mixture(t, []float64{x[0] - h, x[1] + h/2, x[2] + h/2}, []int{0, 0, 1}, 2)
		sum := 0.0
		for i := range x {
			sum += x[i] * (up[i] - down[i]) / (2 * h)
		}
		binaryCheck(t, math.Abs(sum) < 1e-8, m.key, sum)
	}
}

func (m unifacModel) checkRounded(t *testing.T) {
	r, q, nu := conv[float32](unifacR), conv[float32](unifacQ), conv[float32](unifacNu)
	g32, e := NewGroups(3, 2, r, q, []int{0, 0, 1}, nu)
	binaryCheck(t, e == nil, e)
	g64, e := NewGroups(3, 2, toNumbers(r), toNumbers(q), []int{0, 0, 1}, toNumbers(nu))
	binaryCheck(t, e == nil, e)
	b32 := []float32{0, -200.1, 100.2, 0}
	p32, _ := NewInteraction(2, nil, b32, nil, nil)
	p64, _ := NewInteraction(2, nil, toNumbers(b32), nil, nil)
	x32 := []float32{0.1, 0.3, 0.6}
	w, o32, o64 := make([]float64, 12), make([]float32, 3), make([]float64, 3)
	binaryCheck(t, m.ln32(&g32, &p32, 330, x32, w, o32) == nil && m.ln64(&g64, &p64, 330, toNumbers(x32), w, o64) == nil, "calls")
	for i := range o32 {
		binaryCheck(t, math.Float32bits(o32[i]) == math.Float32bits(float32(o64[i])), "ln gamma", i)
	}
	a, e1 := m.ge32(&g32, &p32, 330, x32, w)
	b, e2 := m.ge64(&g64, &p64, 330, toNumbers(x32), w)
	binaryCheck(t, e1 == nil && e2 == nil && math.Float32bits(a) == math.Float32bits(float32(b)), "gibbs", a, b)
}

func (m unifacModel) checkInputOrder(t *testing.T) {
	groups, _ := NewGroups(3, 2, unifacR, unifacQ, []int{0, 0, 1}, unifacNu)
	good, _ := NewInteraction[float64](2, nil, nil, nil, nil)
	bad, _ := NewInteraction[float64](1, nil, nil, nil, nil)
	w, out := make([]float64, 12), make([]float64, 3)
	neg, one := []float64{-1, -1, -1}, []float64{1, 1, 1}
	for _, c := range []struct {
		psi      *Interaction[float64]
		t        float64
		x        []float64
		wl, ol   int
		expected string
	}{{&bad, 0, neg, 0, 0, "psi"}, {&good, 0, neg, 0, 0, "t"}, {&good, 300, neg, 0, 0, "x"}, {&good, 300, one, 11, 0, "work"}, {&good, 300, one, 12, 2, "out"}} {
		var ie *InvalidInputError
		e := m.ln64(&groups, c.psi, c.t, c.x, w[:c.wl], out[:c.ol])
		binaryCheck(t, errors.As(e, &ie) && ie.Name == c.expected, m.key, c.expected, e)
		if c.expected != "out" {
			_, e = m.ge64(&groups, c.psi, c.t, c.x, w[:c.wl])
			binaryCheck(t, errors.As(e, &ie) && ie.Name == c.expected, m.key, c.expected, e)
		}
	}
}

func TestUnifacWorkLen(t *testing.T) {
	binaryCheck(t, UnifacWorkLen(2, 3) == 11 && UnifacWorkLen(0, 0) == 0, "3*g+n")
}

func TestUnifacLnGammaReplayF64(t *testing.T) {
	unifacReplay(t, "unifac_ln_gamma", UnifacLnGamma[float64], UnifacGibbsExcess[float64], false)
}

func TestUnifacLnGammaReplayF32(t *testing.T) {
	unifacReplay(t, "unifac_ln_gamma", UnifacLnGamma[float32], UnifacGibbsExcess[float32], false)
}

func TestUnifacGibbsExcessReplayF64(t *testing.T) {
	unifacReplay(t, "unifac_gibbs_excess", UnifacLnGamma[float64], UnifacGibbsExcess[float64], true)
}

func TestUnifacGibbsExcessReplayF32(t *testing.T) {
	unifacReplay(t, "unifac_gibbs_excess", UnifacLnGamma[float32], UnifacGibbsExcess[float32], true)
}

func TestUnifacGibbsExcessIsTheMeanOfLnGamma(t *testing.T) { unifacOriginal.checkMean(t) }
func TestUnifacLnGammaGibbsDuhem(t *testing.T)             { unifacOriginal.checkDuhem(t) }
func TestUnifacLnGammaF32IsTheRoundedF64(t *testing.T)     { unifacOriginal.checkRounded(t) }
func TestUnifacLnGammaInputChecksInOrder(t *testing.T)     { unifacOriginal.checkInputOrder(t) }

// Given one main group, when ln gamma runs, then the residual is zero and ln gamma is the combinatorial part.
func TestUnifacLnGammaOneMainGroupHasZeroResidual(t *testing.T) {
	x := []float64{0.2, 0.3, 0.5}
	lg, _ := unifacOriginal.mixture(t, x, []int{0, 0, 0}, 1)
	r, q := make([]float64, 3), make([]float64, 3)
	rs, qs := 0.0, 0.0
	for i := range x {
		for k := range 3 {
			r[i] += unifacNu[i*3+k] * unifacR[k]
			q[i] += unifacNu[i*3+k] * unifacQ[k]
		}
		rs, qs = rs+x[i]*r[i], qs+x[i]*q[i]
	}
	for i := range x {
		v, f := r[i]/rs, q[i]/qs
		comb := ((1 - v) + math.Log(v)) - (5*q[i])*((1-v/f)+math.Log(v/f))
		binaryCheck(t, math.Abs(lg[i]-comb) < 1e-15, i, lg[i], comb)
	}
}
