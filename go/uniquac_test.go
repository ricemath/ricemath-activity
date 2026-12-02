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
