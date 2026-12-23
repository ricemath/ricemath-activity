package activity

import "math"

// UnifacDtWorkLen returns 7*g float64 entries for either UNIFAC temperature derivative or enthalpy. g is the subgroup count.
func UnifacDtWorkLen(g int) int { return 7 * g }

// UnifacDnWorkLen returns 6*g float64 entries for either UNIFAC composition derivative. g is the subgroup count.
func UnifacDnWorkLen(g int) int { return 6 * g }

func groupDerivativeInputs[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, need, outLen, size int) (float64, error) {
	if err := modelLength("psi", p.n, groups.m, true); err != nil {
		return 0, err
	}
	s, err := modelInputs(groups.n, []string{"t", "x"}, []T{t}, x)
	if err != nil {
		return 0, err
	}
	if err = modelLength("work", len(work), need, false); err != nil {
		return 0, err
	}
	if outLen >= 0 {
		err = modelLength("out", outLen, size, true)
	}
	return s, err
}

func groupDotStep[T Float](groups *Groups[T], p *Interaction[T], t float64, amounts func(int) float64, w []float64) {
	g := groups.Subgroups()
	th, d, dd := w[:g], w[g:2*g], w[2*g:3*g]
	unifacGroupSums(groups, p, t, amounts, th, d)
	for k, mk := range groups.main {
		acc := 0.0
		for m, mm := range groups.main {
			acc += float64((th[m] * math.Exp(p.eval(mm, mk, t, math.Log(t)))) * p.evalDt(mm, mk, t))
		}
		dd[k] = acc
	}
}

func groupGammaDot[T Float](groups *Groups[T], p *Interaction[T], t float64, w []float64, k int) float64 {
	g := groups.Subgroups()
	th, d, dd := w[:g], w[g:2*g], w[2*g:3*g]
	acc := 0.0
	for m, mm := range groups.main {
		weight := th[m] * math.Exp(p.eval(groups.main[k], mm, t, math.Log(t)))
		acc += float64(weight*(p.evalDt(groups.main[k], mm, t)-dd[m]/d[m])) / d[m]
	}
	return float64(groups.q[k]) * (-dd[k]/d[k] - acc)
}

func unifacTemperature[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, out []T) (T, error) {
	g, outLen := groups.Subgroups(), -1
	if out != nil {
		outLen = len(out)
	}
	s, err := groupDerivativeInputs(groups, p, t, x, work, UnifacDtWorkLen(g), outLen, groups.n)
	if err != nil {
		return 0, err
	}
	tf := float64(t)
	groupDotStep(groups, p, tf, func(k int) float64 {
		acc := 0.0
		for j, xj := range x {
			acc += float64((float64(xj) / s) * float64(groups.nu[j*g+k]))
		}
		return acc
	}, work[:3*g])
	for k := range g {
		work[6*g+k] = groupGammaDot(groups, p, tf, work[:3*g], k)
	}
	return derivativeOutput(t, x, s, out, func(i int) float64 {
		row := groups.nu[i*g : (i+1)*g]
		pure := work[3*g : 6*g]
		groupDotStep(groups, p, tf, func(k int) float64 { return float64(row[k]) }, pure)
		acc := 0.0
		for k, nu := range row {
			acc += float64(float64(nu) * (work[6*g+k] - groupGammaDot(groups, p, tf, pure, k)))
		}
		return acc
	})
}

// UnifacLnGammaDt writes d ln gamma/dT in 1/K at fixed amounts. Inputs follow UnifacLnGamma; work needs UnifacDtWorkLen(g), out n entries. InvalidInputError checks psi, t, x, work, out in order; ErrNoValue marks nonfinite results.
func UnifacLnGammaDt[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, out []T) error {
	if out == nil {
		out = []T{}
	}
	_, err := unifacTemperature(groups, p, t, x, work, out)
	return err
}

// UnifacExcessEnthalpy returns molar excess enthalpy in J/mol. Inputs and errors follow UnifacLnGammaDt without out; work needs UnifacDtWorkLen(g).
func UnifacExcessEnthalpy[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64) (T, error) {
	return unifacTemperature(groups, p, t, x, work, nil)
}

// UnifacDortmundLnGammaDt writes Dortmund d ln gamma/dT in 1/K. Inputs, scratch and errors follow UnifacLnGammaDt; both models have the same temperature derivative.
func UnifacDortmundLnGammaDt[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, out []T) error {
	return UnifacLnGammaDt(groups, p, t, x, work, out)
}

// UnifacDortmundExcessEnthalpy returns Dortmund molar excess enthalpy in J/mol. Inputs, scratch and errors follow UnifacExcessEnthalpy; both models have the same enthalpy.
func UnifacDortmundExcessEnthalpy[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64) (T, error) {
	return UnifacExcessEnthalpy(groups, p, t, x, work)
}

func groupDnState[T Float](groups *Groups[T], p *Interaction[T], t float64, x []T, s float64, w []float64) {
	g := groups.Subgroups()
	th, d, nb := w[:g], w[g:2*g], w[2*g:3*g]
	for k := range g {
		acc := 0.0
		for j, xj := range x {
			acc += float64((float64(xj) / s) * float64(groups.nu[j*g+k]))
		}
		nb[k] = acc
	}
	unifacGroupSums(groups, p, t, func(k int) float64 { return nb[k] }, th, d)
}

func groupDnColumn[T Float](groups *Groups[T], p *Interaction[T], t float64, j int, w []float64) {
	g := groups.Subgroups()
	th, d, nb := w[:g], w[g:2*g], w[2*g:3*g]
	dth, dd, dg := w[3*g:4*g], w[4*g:5*g], w[5*g:6*g]
	den, sq := 0.0, 0.0
	for k, q := range groups.q {
		den += float64(float64(q) * nb[k])
		sq += float64(float64(q) * (float64(groups.nu[j*g+k]) - nb[k]))
	}
	for k, q := range groups.q {
		dth[k] = (float64(float64(q)*(float64(groups.nu[j*g+k])-nb[k])) - float64(th[k]*sq)) / den
	}
	for k, mk := range groups.main {
		acc := 0.0
		for m, mm := range groups.main {
			acc += float64(dth[m] * math.Exp(p.eval(mm, mk, t, math.Log(t))))
		}
		dd[k] = acc
	}
	for k, mk := range groups.main {
		acc := 0.0
		for m, mm := range groups.main {
			psi := math.Exp(p.eval(mk, mm, t, math.Log(t)))
			acc += (dth[m]*psi)/d[m] - ((th[m]*psi)*dd[m])/(d[m]*d[m])
		}
		dg[k] = float64(groups.q[k]) * (-dd[k]/d[k] - acc)
	}
}

func groupCombDn[T Float](groups *Groups[T], i, j int, z [3]float64, dortmund bool) float64 {
	r, q := unifacSizes(groups, i)
	rj, qj := unifacSizes(groups, j)
	dr, dq := rj-z[0], qj-z[1]
	v := r / z[0]
	u := v / (q / z[1])
	du := u * (dq/z[1] - dr/z[0])
	second := (5 * q) * ((1/u - 1) * du)
	first := 0.0
	if dortmund {
		w := math.Pow(r, 0.75) / z[2]
		dw := -w * ((math.Pow(rj, 0.75) - z[2]) / z[2])
		first = (1/w - 1) * dw
	} else {
		dv := -v * (dr / z[0])
		first = (1/v - 1) * dv
	}
	return first - second
}

func unifacComposition[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, out []T, dortmund bool) error {
	g, n := groups.Subgroups(), groups.n
	s, err := groupDerivativeInputs(groups, p, t, x, work, UnifacDnWorkLen(g), len(out), n*n)
	if err != nil {
		return err
	}
	rs, qs, ws := unifacSizeSums(groups, x, s)
	groupDnState(groups, p, float64(t), x, s, work)
	for j := range n {
		groupDnColumn(groups, p, float64(t), j, work)
		for i := range n {
			acc := groupCombDn(groups, i, j, [3]float64{rs, qs, ws}, dortmund)
			for k, nu := range groups.nu[i*g : (i+1)*g] {
				acc += float64(float64(nu) * work[5*g+k])
			}
			out[i*n+j], err = binaryValue[T](acc)
			if err != nil {
				return err
			}
		}
	}
	return nil
}

// UnifacLnGammaDn writes dimensionless sum(x)*d ln gamma_i/dN_j, row-major, including zero amounts. Inputs follow UnifacLnGamma; work needs UnifacDnWorkLen(g), out n*n entries. InvalidInputError checks psi, t, x, work, out; ErrNoValue marks nonfinite results.
func UnifacLnGammaDn[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, out []T) error {
	return unifacComposition(groups, p, t, x, work, out, false)
}

// UnifacDortmundLnGammaDn writes the Dortmund dimensionless row-major amount derivative matrix. Inputs, scratch and errors follow UnifacLnGammaDn.
func UnifacDortmundLnGammaDn[T Float](groups *Groups[T], p *Interaction[T], t T, x []T, work []float64, out []T) error {
	return unifacComposition(groups, p, t, x, work, out, true)
}
