package activity

import (
	"math"
	"slices"
	"strings"
	"testing"
)

func uniquacCall[T Float](c replayCase, temp T, x []T, key string) ([]T, error) {
	n := rowLen(c, "n", len(x))
	tau, err := NewInteraction(n, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if err != nil {
		return nil, err
	}
	r, q := conv[T](c["r"]), conv[T](c["q"])
	if key == "uniquac_gibbs_excess" {
		v, e := UniquacGibbsExcess(r, q, &tau, temp, x)
		return []T{v}, e
	}
	size := n
	if strings.HasSuffix(key, "_dn") {
		size *= n
	}
	work, out := make([]float64, rowLen(c, "work", n)), make([]T, rowLen(c, "out", size))
	if strings.HasSuffix(key, "_dn") {
		err = UniquacLnGammaDn(r, q, &tau, temp, x, work, out)
	} else {
		err = UniquacLnGamma(r, q, &tau, temp, x, work, out)
	}
	return out, err
}

func replayUniquac[T Float](t *testing.T) {
	for _, item := range []struct {
		key          string
		rows, errors int
	}{{"uniquac_ln_gamma", 269, 23}, {"uniquac_gibbs_excess", 129, 21}} {
		report := replay(t, fileOf[T](), item.key, func(c replayCase, temp T, x []T) ([]T, error) { return uniquacCall(c, temp, x, item.key) })
		binaryCheck(t, report.Rows == item.rows && report.ErrorRows == item.errors, item.key, report)
		t.Logf("%s %s: %+v", fileOf[T](), item.key, report)
	}
}

// Given generated O/S references, when both types run, then values and named errors match.
func TestUniquacLnGammaAndUniquacGibbsExcessReplay(t *testing.T) {
	replayUniquac[float64](t)
	replayUniquac[float32](t)
}

func replayUniquacDn[T Float](t *testing.T) {
	file := "../data/uniquac_dn" + strings.TrimPrefix(fileOf[T](), "values")
	cs, report := cases(t), replayReport{}
	for _, row := range table(t, file, "function\tcase\tt\tx\tchange\terror\to\tscale\tk").Rows {
		c, temp, x := cs[int(number(t, row[1]))], T(number(t, row[2])), conv[T](numbers(t, row[3]))
		binaryCheck(t, row[0] == "uniquac_ln_gamma_dn", row)
		out, err := uniquacCall(c, temp, x, row[0])
		report.Rows++
		if row[5] != "-" {
			report.ErrorRows++
			binaryCheck(t, errorMatches(row[5], err), row, err)
			continue
		}
		binaryCheck(t, err == nil, row, err)
		report.WorstError = math.Max(report.WorstError, replayValues(t, row, true, out, strings.Join(row, " "), func(ok bool, f string, a ...any) {
			if !ok {
				t.Errorf(f, a...)
			}
		}))
		scaled := slices.Clone(x)
		for i := range scaled {
			scaled[i] *= 2
		}
		doubled, err := uniquacCall(c, temp, scaled, row[0])
		binaryCheck(t, err == nil && slices.Equal(out, doubled), "scale", row, err)
		// Round parameters to T before widening, as required by the f64 evaluation contract.
		wideCase := replayCase{}
		for k, v := range c {
			wideCase[k] = toNumbers(conv[T](v))
		}
		wide, err := uniquacCall(wideCase, float64(temp), toNumbers(x), row[0])
		binaryCheck(t, err == nil && slices.Equal(out, conv[T](wide)), "rounding", row, err)
		uniquacDerivativeProperties(t, wideCase, float64(temp), toNumbers(x), wide)
	}
	binaryCheck(t, report.Rows == 18 && report.ErrorRows == 7, file, report)
	t.Logf("%s: %+v", file, report)
}

// Given derivative O/S rows, when replayed, then rounding, scaling and thermodynamic identities hold.
func TestUniquacLnGammaDnReplayOSAndRounding(t *testing.T) {
	replayUniquacDn[float64](t)
	replayUniquacDn[float32](t)
}

func uniquacDerivativeProperties(t *testing.T, c replayCase, temp float64, x, y []float64) {
	n, sum, largest := len(x), 0.0, 0.0
	for _, v := range x {
		sum += v
	}
	for _, v := range y {
		largest = math.Max(largest, math.Abs(v))
	}
	bound := 256 * float64(epsilon[float64]()) * largest
	for i := range x {
		row, col := 0.0, 0.0
		for j := range x {
			row += x[j] / sum * y[i*n+j]
			col += x[j] / sum * y[j*n+i]
			binaryCheck(t, math.Abs(y[i*n+j]-y[j*n+i]) <= bound, "symmetry", i, j)
			if x[j] == 0 {
				continue
			}
			up, down := slices.Clone(x), slices.Clone(x)
			up[j] += 1e-6
			down[j] -= 1e-6
			u, e := uniquacCall(c, temp, up, "uniquac_ln_gamma")
			d, f := uniquacCall(c, temp, down, "uniquac_ln_gamma")
			binaryCheck(t, e == nil && f == nil, e, f)
			binaryCheck(t, math.Abs(sum*(u[i]-d[i])/2e-6-y[i*n+j]) <= 1e-6, "central difference", i, j)
		}
		binaryCheck(t, math.Abs(row) <= bound && math.Abs(col) <= bound, "Gibbs-Duhem", row, col, bound)
	}
}

func uniquacTernaryCase() replayCase {
	return replayCase{
		"n": {3}, "a": {0, 0.2, -0.1, 0.3, 0, 0.05, -0.4, 0.1, 0},
		"b": {0, -200, 100, -50, 0, -300, 150, -80, 0}, "r": {1.2, 1.5, 1.8}, "q": {1.1, 1.3, 1.6},
	}
}

func uniquacTernary(t *testing.T, x []float64) ([]float64, float64) {
	c := uniquacTernaryCase()
	lg, e := uniquacCall(c, 330.0, x, "uniquac_ln_gamma")
	g, f := uniquacCall(c, 330.0, x, "uniquac_gibbs_excess")
	binaryCheck(t, e == nil && f == nil, e, f)
	return lg, g[0]
}

// Given ternary amounts, when gamma and excess energy run, then the weighted mean agrees.
func TestUniquacGibbsExcessIsMeanOfLnGamma(t *testing.T) {
	for _, x := range [][]float64{{0.2, 0.3, 0.5}, {0.6, 0, 0.4}, {0.01, 0.98, 0.01}} {
		lg, g := uniquacTernary(t, x)
		mean := 0.0
		for i, v := range x {
			mean += v * lg[i]
		}
		binaryCheck(t, math.Abs(mean-g) <= 1e-14, x, mean, g)
	}
}

// Given ternary fractions, when centrally perturbed, then the Gibbs-Duhem sum is below 1e-8.
func TestUniquacLnGammaGibbsDuhem(t *testing.T) {
	const h = 1e-6
	for _, x0 := range []float64{0.1, 0.4, 0.7} {
		x := []float64{x0, 0.6 - x0/2, 0.4 - x0/2}
		up, _ := uniquacTernary(t, []float64{x[0] + h, x[1] - h/2, x[2] - h/2})
		down, _ := uniquacTernary(t, []float64{x[0] - h, x[1] + h/2, x[2] + h/2})
		sum := 0.0
		for i, v := range x {
			sum += v * (up[i] - down[i]) / (2 * h)
		}
		binaryCheck(t, math.Abs(sum) < 1e-8, x, sum)
	}
}

// Given amounts x and 2*x, when evaluated, then outputs have identical bits.
func TestUniquacLnGammaAmountsScale(t *testing.T) {
	lg, g := uniquacTernary(t, []float64{0.2, 0.3, 0.5})
	lg2, g2 := uniquacTernary(t, []float64{0.4, 0.6, 1})
	for i := range lg {
		binaryCheck(t, math.Float64bits(lg[i]) == math.Float64bits(lg2[i]), i)
	}
	binaryCheck(t, math.Float64bits(g) == math.Float64bits(g2), g, g2)
}

// Given equal sizes and no interactions, when evaluated, then activity, energy and derivatives vanish.
func TestUniquacLnGammaIdealLimitAndIdealDerivative(t *testing.T) {
	for _, item := range []struct {
		c    replayCase
		x    []float64
		keys []string
	}{
		{replayCase{"n": {3}, "r": {1.4, 1.4, 1.4}, "q": {1.1, 1.1, 1.1}}, []float64{0.2, 0.3, 0.5}, []string{"uniquac_ln_gamma", "uniquac_gibbs_excess"}},
		{replayCase{"n": {2}, "r": {1, 1}, "q": {1, 1}}, []float64{0.2, 0.8}, []string{"uniquac_ln_gamma_dn"}},
	} {
		for _, key := range item.keys {
			y, e := uniquacCall(item.c, 300.0, item.x, key)
			binaryCheck(t, e == nil, e)
			for _, v := range y {
				binaryCheck(t, math.Abs(v) <= 1e-15, key, y)
			}
		}
	}
}

// Given f32-rounded inputs, when computed in both types, then f32 equals rounded f64 bit for bit.
func TestUniquacLnGammaF32IsRoundedF64(t *testing.T) {
	c := uniquacTernaryCase()
	for k, v := range c {
		c[k] = toNumbers(conv[float32](v))
	}
	x := []float32{0.25, 0.25, 0.5}
	for _, key := range []string{"uniquac_ln_gamma", "uniquac_gibbs_excess", "uniquac_ln_gamma_dn"} {
		small, e := uniquacCall(c, float32(330), x, key)
		wide, f := uniquacCall(c, 330.0, toNumbers(x), key)
		binaryCheck(t, e == nil && f == nil, e, f)
		for i, v := range small {
			binaryCheck(t, math.Float32bits(v) == math.Float32bits(float32(wide[i])), key, i, v, wide[i])
		}
	}
}

// Given multiple invalid inputs, when called, then errors.As identifies the first bad argument in Rust order.
func TestUniquacLnGammaInputChecks(t *testing.T) {
	tau, e := NewInteraction(2, []float64{0, 0.1, 0.2, 0}, nil, nil, nil)
	binaryCheck(t, e == nil, e)
	r, q := []float64{1.5, 0.9}, []float64{1.2, 0.8}
	for _, item := range []struct {
		r, q []float64
		temp float64
		x    []float64
		w, o int
		want string
	}{
		{r, q, 300, []float64{1, 1}, 2, 2, ""},
		{[]float64{1.5}, []float64{0, math.NaN()}, 0, []float64{-1}, 0, 0, "r"},
		{[]float64{1.5, 0}, q, 0, []float64{-1, 1}, 0, 0, "r"},
		{[]float64{1.5, -1}, q, 300, []float64{1, 1}, 2, 2, "r"},
		{[]float64{1.5, math.NaN()}, q, 300, []float64{1, 1}, 2, 2, "r"},
		{[]float64{1.5, math.Inf(1)}, q, 300, []float64{1, 1}, 2, 2, "r"},
		{r, []float64{1.2}, 0, []float64{-1}, 0, 0, "q"},
		{r, []float64{1.2, 0}, 300, []float64{1, 1}, 2, 2, "q"},
		{r, []float64{1.2, math.NaN()}, 300, []float64{1, 1}, 2, 2, "q"},
		{r, []float64{1.2, 1.2, 1.2}, 300, []float64{1, 1}, 2, 2, "q"},
		{r, q, 0, []float64{-1, 1}, 0, 0, "t"},
		{r, q, 300, []float64{-1, 1}, 0, 0, "x"},
		{r, q, 300, []float64{1, 1}, 1, 2, "work"},
		{r, q, 300, []float64{1, 1}, 2, 1, "out"},
	} {
		err := UniquacLnGamma(item.r, item.q, &tau, item.temp, item.x, make([]float64, item.w), make([]float64, item.o))
		if item.want == "" {
			binaryCheck(t, err == nil, err)
		} else {
			binaryCheck(t, errorMatches("InvalidInput:"+item.want, err), item.want, err)
		}
	}
}

// Given invalid energy inputs, when called, then errors retain the Rust argument names.
func TestUniquacGibbsExcessInputChecks(t *testing.T) {
	tau, e := NewInteraction(2, []float64{0, 0.1, 0.2, 0}, nil, nil, nil)
	binaryCheck(t, e == nil, e)
	r, q := []float64{1.5, 0.9}, []float64{1.2, 0.8}
	for _, item := range []struct {
		r, q []float64
		temp float64
		x    []float64
		want string
	}{
		{[]float64{1}, q, 300, []float64{1, 1}, "r"},
		{r, []float64{1.2, math.Inf(1)}, 300, []float64{1, 1}, "q"},
		{r, q, math.NaN(), []float64{1, 1}, "t"},
		{r, q, 300, []float64{0, 0}, "x"},
	} {
		_, err := UniquacGibbsExcess(item.r, item.q, &tau, item.temp, item.x)
		binaryCheck(t, errorMatches("InvalidInput:"+item.want, err), item.want, err)
	}
}
