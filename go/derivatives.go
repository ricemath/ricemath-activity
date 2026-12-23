package activity

import "math"

func (m Interaction[T]) evalDt(i, j int, t float64) float64 {
	k := i*m.n + j
	return (-entry(m.b, k)/(t*t) + entry(m.e, k)/t) + entry(m.f, k)
}

func derivativeInputs[T Float](p *Interaction[T], t T, x []T, work []float64, need, outLen, size int) (float64, error) {
	s, err := modelInputs(p.n, []string{"t", "x"}, []T{t}, x)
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

func derivativeOutput[T Float](t T, x []T, s float64, out []T, dot func(int) float64) (T, error) {
	acc := 0.0
	for i, xi := range x {
		d := dot(i)
		if !isFinite(d) {
			return 0, ErrNoValue
		}
		if out != nil {
			v, err := binaryValue[T](d)
			if err != nil {
				return 0, err
			}
			out[i] = v
		} else {
			acc += float64((float64(xi) / s) * d)
		}
	}
	if out != nil {
		return 0, nil
	}
	return binaryValue[T](((-8.31446261815324 * float64(t)) * float64(t)) * acc)
}

func wilsonTemperature[T Float](p *Interaction[T], t T, x []T, work []float64, out []T) (T, error) {
	n, outLen := p.n, -1
	if out != nil {
		outLen = len(out)
	}
	s, err := derivativeInputs(p, t, x, work, 2*n, outLen, n)
	if err != nil {
		return 0, err
	}
	tf, lt := float64(t), math.Log(float64(t))
	for i := range x {
		work[i], work[n+i] = 0, 0
		for j, xj := range x {
			w := (float64(xj) / s) * math.Exp(p.eval(i, j, tf, lt))
			work[i] += w
			work[n+i] += float64(w * p.evalDt(i, j, tf))
		}
	}
	return derivativeOutput(t, x, s, out, func(i int) float64 {
		acc := -work[n+i] / work[i]
		for j, xj := range x {
			w := (float64(xj) / s) * math.Exp(p.eval(j, i, tf, lt)) / work[j]
			acc -= float64(w * (p.evalDt(j, i, tf) - work[n+j]/work[j]))
		}
		return acc
	})
}

// WilsonLnGammaDt writes d ln gamma/dT in 1/K at fixed amounts. Inputs follow WilsonLnGamma; work needs 2*n and out n entries. InvalidInputError names t, x, work or out; ErrNoValue marks nonfinite results.
func WilsonLnGammaDt[T Float](p *Interaction[T], t T, x []T, work []float64, out []T) error {
	if out == nil {
		out = []T{}
	}
	_, err := wilsonTemperature(p, t, x, work, out)
	return err
}

// WilsonExcessEnthalpy returns molar excess enthalpy in J/mol. Inputs and errors follow WilsonLnGammaDt, without out; work needs 2*n entries.
func WilsonExcessEnthalpy[T Float](p *Interaction[T], t T, x []T, work []float64) (T, error) {
	return wilsonTemperature(p, t, x, work, nil)
}

// WilsonLnGammaDn writes dimensionless sum(x)*d ln gamma_i/dN_j, row-major. Inputs follow WilsonLnGamma; work needs n and out n*n entries. InvalidInputError names t, x, work or out; ErrNoValue marks nonfinite results.
func WilsonLnGammaDn[T Float](p *Interaction[T], t T, x []T, work []float64, out []T) error {
	n := p.n
	s, err := derivativeInputs(p, t, x, work, n, len(out), n*n)
	if err != nil {
		return err
	}
	tf, lt := float64(t), math.Log(float64(t))
	lambda := func(i, j int) float64 { return math.Exp(p.eval(i, j, tf, lt)) }
	for i := range x {
		work[i] = wilsonSum(p, tf, lt, x, s, i)
	}
	for index := range out {
		i, k := index/n, index%n
		acc := -(lambda(i, k)-work[i])/work[i] - lambda(k, i)/work[k]
		for j, xj := range x {
			acc += float64(((float64(xj) / s) * lambda(j, i) / work[j]) * (lambda(j, k) / work[j]))
		}
		out[index], err = binaryValue[T](acc)
		if err != nil {
			return err
		}
	}
	return nil
}

func nrtlTemperature[T Float](p *Interaction[T], alpha, da []T, t T, x []T, work []float64, out []T) (T, error) {
	n := p.n
	if err := modelLength("alpha", len(alpha), n*n, true); err != nil {
		return 0, err
	}
	for _, a := range alpha {
		if !isFinite(a) || a < 0 {
			return 0, invalid("alpha", "must be finite and at least 0")
		}
	}
	if err := modelLength("alpha_dt", len(da), n*n, true); err != nil {
		return 0, err
	}
	for _, a := range da {
		if !isFinite(a) {
			return 0, invalid("alpha_dt", "must be finite")
		}
	}
	outLen := -1
	if out != nil {
		outLen = len(out)
	}
	s, err := derivativeInputs(p, t, x, work, 4*n, outLen, n)
	if err != nil {
		return 0, err
	}
	tf, lt := float64(t), math.Log(float64(t))
	pair := func(i, j int) (float64, float64, float64, float64) {
		e, de := p.eval(i, j, tf, lt), p.evalDt(i, j, tf)
		a, d := float64(alpha[i*n+j]), float64(da[i*n+j])
		g := math.Exp(-a * e)
		return e, de, g, -g * (float64(d*e) + float64(a*de))
	}
	for j := range x {
		den, num, dd, dc := 0.0, 0.0, 0.0, 0.0
		for k, xk := range x {
			e, de, g, dg := pair(k, j)
			xn := float64(xk) / s
			den += float64(xn * g)
			num += float64((xn * e) * g)
			dd += float64(xn * dg)
			dc += float64(xn * (float64(de*g) + float64(e*dg)))
		}
		work[4*j], work[4*j+1], work[4*j+2], work[4*j+3] = den, num, dd, dc
	}
	ratio := func(j int) (float64, float64) {
		r := work[4*j+1] / work[4*j]
		return r, (work[4*j+3] - float64(r*work[4*j+2])) / work[4*j]
	}
	return derivativeOutput(t, x, s, out, func(i int) float64 {
		_, acc := ratio(i)
		for j, xj := range x {
			e, de, g, dg := pair(i, j)
			den := work[4*j]
			w := (float64(xj) / s) * g / den
			dw := (float64((float64(xj)/s)*dg) - float64(w*work[4*j+2])) / den
			r, dr := ratio(j)
			acc += float64(dw*(e-r)) + float64(w*(de-dr))
		}
		return acc
	})
}

// NrtlLnGammaDt writes d ln gamma/dT in 1/K. alpha is n*n finite nonnegative values at t; alphaDt is n*n finite values in 1/K. Other inputs follow NrtlLnGamma; work needs 4*n and out n entries. InvalidInputError checks alpha, alpha_dt, t, x, work, out in order; ErrNoValue marks nonfinite results.
func NrtlLnGammaDt[T Float](p *Interaction[T], alpha, alphaDt []T, t T, x []T, work []float64, out []T) error {
	if out == nil {
		out = []T{}
	}
	_, err := nrtlTemperature(p, alpha, alphaDt, t, x, work, out)
	return err
}

// NrtlExcessEnthalpy returns molar excess enthalpy in J/mol. Inputs and errors follow NrtlLnGammaDt without out; work needs 4*n entries.
func NrtlExcessEnthalpy[T Float](p *Interaction[T], alpha, alphaDt []T, t T, x []T, work []float64) (T, error) {
	return nrtlTemperature(p, alpha, alphaDt, t, x, work, nil)
}

func uniquacTemperature[T Float](r, q []T, p *Interaction[T], t T, x []T, work []float64, out []T) (T, error) {
	n := p.n
	for _, field := range []struct {
		name   string
		values []T
	}{{"r", r}, {"q", q}} {
		if err := modelLength(field.name, len(field.values), n, true); err != nil {
			return 0, err
		}
		if err := positiveSlice(field.name, field.values); err != nil {
			return 0, err
		}
	}
	outLen := -1
	if out != nil {
		outLen = len(out)
	}
	s, err := derivativeInputs(p, t, x, work, 2*n, outLen, n)
	if err != nil {
		return 0, err
	}
	qb := 0.0
	for i, xi := range x {
		qb += float64((float64(xi) / s) * float64(q[i]))
	}
	theta := func(j int) float64 { return (float64(x[j]) / s) * float64(q[j]) / qb }
	tf, lt := float64(t), math.Log(float64(t))
	for i := range x {
		den, dd := 0.0, 0.0
		for j := range x {
			w := theta(j) * math.Exp(p.eval(j, i, tf, lt))
			den += w
			dd += float64(w * p.evalDt(j, i, tf))
		}
		work[2*i], work[2*i+1] = den, dd
	}
	return derivativeOutput(t, x, s, out, func(i int) float64 {
		acc := work[2*i+1] / work[2*i]
		for j := range x {
			w := theta(j) * math.Exp(p.eval(i, j, tf, lt)) / work[2*j]
			acc += float64(w * (p.evalDt(i, j, tf) - work[2*j+1]/work[2*j]))
		}
		return -float64(q[i]) * acc
	})
}

// UniquacLnGammaDt writes d ln gamma/dT in 1/K, holding positive dimensionless r and q fixed. Inputs follow UniquacLnGamma; work needs 2*n and out n entries. InvalidInputError checks r, q, t, x, work, out; ErrNoValue marks nonfinite results.
func UniquacLnGammaDt[T Float](r, q []T, p *Interaction[T], t T, x []T, work []float64, out []T) error {
	if out == nil {
		out = []T{}
	}
	_, err := uniquacTemperature(r, q, p, t, x, work, out)
	return err
}

// UniquacExcessEnthalpy returns molar excess enthalpy in J/mol. Inputs and errors follow UniquacLnGammaDt without out; work needs 2*n entries.
func UniquacExcessEnthalpy[T Float](r, q []T, p *Interaction[T], t T, x []T, work []float64) (T, error) {
	return uniquacTemperature(r, q, p, t, x, work, nil)
}
