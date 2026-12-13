package activity

import "math"

// UnifacWorkLen returns the dimensionless scratch length 3*g + n in float64 entries
// for either original UNIFAC function. It cannot fail.
func UnifacWorkLen(n, g int) int { return 3*g + n }

// unifacChecked checks psi, t, x and work in this order and returns t and sum(x).
func unifacChecked[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64) (temperature, amountSum float64, err error) {
	if e := modelLength("psi", psi.Count(), groups.MainGroups(), true); e != nil {
		return 0, 0, e
	}
	if e := positiveSlice("t", []T{t}); e != nil {
		return 0, 0, e
	}
	if e := modelLength("x", len(x), groups.Components(), true); e != nil {
		return 0, 0, e
	}
	s := 0.0
	for _, v := range x {
		if !isFinite(v) || v < 0 {
			return 0, 0, invalid("x", "must be finite and at least 0")
		}
		s += toF64(v)
	}
	if !isFinite(s) || s <= 0 {
		return 0, 0, invalid("x", "the sum must be finite and greater than 0")
	}
	if e := modelLength("work", len(work), UnifacWorkLen(groups.Components(), groups.Subgroups()), false); e != nil {
		return 0, 0, e
	}
	return toF64(t), s, nil
}

// unifacGroupSums writes Theta_k and D_k for the group amounts, in subgroup order.
func unifacGroupSums[T Float](groups *Groups[T], psi *Interaction[T], t float64, amounts func(int) float64, theta, d []float64) {
	q, main := groups.Q(), groups.Main()
	den := 0.0
	for k, qk := range q {
		den += float64(toF64(qk) * amounts(k))
	}
	for k, qk := range q {
		theta[k] = float64(toF64(qk)*amounts(k)) / den
	}
	lnT := math.Log(t)
	for k, mk := range main {
		acc := 0.0
		for m, mm := range main {
			acc += float64(theta[m] * math.Exp(psi.eval(mm, mk, t, lnT)))
		}
		d[k] = acc
	}
}

func unifacGroupGamma[T Float](groups *Groups[T], psi *Interaction[T], t float64, theta, d []float64, k int) float64 {
	mk, acc := groups.Main()[k], 0.0
	for m, mm := range groups.Main() {
		acc += float64(theta[m]*math.Exp(psi.eval(mk, mm, t, math.Log(t)))) / d[m]
	}
	return toF64(groups.Q()[k]) * ((1.0 - math.Log(d[k])) - acc)
}

// unifacResidual writes ln gamma_i^R into work[3g..3g+n]; inputs are checked by callers.
func unifacResidual[T Float](groups *Groups[T], psi *Interaction[T], t float64, x []T, s float64, work []float64) {
	g, n := groups.Subgroups(), groups.Components()
	theta, d, mix, out := work[:g], work[g:2*g], work[2*g:3*g], work[3*g:3*g+n]
	nu := groups.Nu()
	unifacGroupSums(groups, psi, t, func(k int) float64 {
		acc := 0.0
		for j, xj := range x {
			acc += float64((toF64(xj) / s) * toF64(nu[j*g+k]))
		}
		return acc
	}, theta, d)
	for k := range mix {
		mix[k] = unifacGroupGamma(groups, psi, t, theta, d, k)
	}
	for i := range out {
		row := nu[i*g : (i+1)*g]
		unifacGroupSums(groups, psi, t, func(k int) float64 { return toF64(row[k]) }, theta, d)
		acc := 0.0
		for k, v := range row {
			acc += float64(toF64(v) * (mix[k] - unifacGroupGamma(groups, psi, t, theta, d, k)))
		}
		out[i] = acc
	}
}

func unifacSizes[T Float](groups *Groups[T], i int) (volume, surface float64) {
	g, r, q := groups.Subgroups(), 0.0, 0.0
	for k, nu := range groups.Nu()[i*g : (i+1)*g] {
		r += float64(toF64(nu) * toF64(groups.R()[k]))
		q += float64(toF64(nu) * toF64(groups.Q()[k]))
	}
	return r, q
}

func unifacSizeSums[T Float](groups *Groups[T], x []T, s float64) (volumeSum, surfaceSum, dortmundSum float64) {
	rs, qs, ws := 0.0, 0.0, 0.0
	for j, xj := range x {
		r, q := unifacSizes(groups, j)
		xn := toF64(xj) / s
		rs += float64(xn * r)
		qs += float64(xn * q)
		ws += float64(xn * math.Pow(r, 0.75))
	}
	return rs, qs, ws
}

// unifacCombinatorial returns ln gamma_i^C; dortmund selects the r^(3/4) volume fraction W_i.
func unifacCombinatorial[T Float](groups *Groups[T], i int, sums [3]float64, dortmund bool) float64 {
	r, q := unifacSizes(groups, i)
	v, f := r/sums[0], q/sums[1]
	w := v
	if dortmund {
		w = math.Pow(r, 0.75) / sums[2]
	}
	return ((1.0 - w) + math.Log(w)) - float64((5.0*q)*((1.0-v/f)+math.Log(v/f)))
}

// unifacRun is the shared body: out receives ln gamma_i, or the mean is returned when out is nil.
func unifacRun[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64, out []T, dortmund bool) (T, error) {
	tf, s, e := unifacChecked(groups, psi, t, x, work)
	if e != nil {
		return 0, e
	}
	if out != nil {
		if e := modelLength("out", len(out), groups.Components(), true); e != nil {
			return 0, e
		}
	}
	unifacResidual(groups, psi, tf, x, s, work)
	rs, qs, ws := unifacSizeSums(groups, x, s)
	acc := 0.0
	for i, xi := range x {
		lg := unifacCombinatorial(groups, i, [3]float64{rs, qs, ws}, dortmund) + work[3*groups.Subgroups()+i]
		if out == nil {
			acc += float64((toF64(xi) / s) * lg)
		} else if out[i], e = binaryValue[T](lg); e != nil {
			return 0, e
		}
	}
	if out != nil {
		return 0, nil
	}
	return binaryValue[T](acc)
}

// UnifacLnGamma writes dimensionless ln gamma_i = ln gamma_i^C + ln gamma_i^R of
// original UNIFAC into out. psi holds ln psi over the main groups; t is in K, t > 0;
// x holds n finite non-negative amounts with a positive sum, normalized internally;
// work needs UnifacWorkLen(n, g) entries; out has exactly n entries.
// It returns InvalidInputError for psi, t, x, work or out (checked in this order)
// and NoValueError for a non-finite result. out is unspecified on error.
func UnifacLnGamma[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64, out []T) error {
	if out == nil {
		out = []T{}
	}
	_, e := unifacRun(groups, psi, t, x, work, out, false)
	return e
}

// UnifacGibbsExcess returns dimensionless gE/(R t) = sum_i (x_i/sum(x)) ln gamma_i of
// original UNIFAC. Units and inputs are those of UnifacLnGamma without out.
// It returns InvalidInputError for psi, t, x or work (in this order) and
// NoValueError for a non-finite result.
func UnifacGibbsExcess[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64) (T, error) {
	return unifacRun(groups, psi, t, x, work, nil, false)
}
