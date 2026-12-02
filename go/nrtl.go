package activity

import "math"

func modelLength(name string, got, need int, exact bool) error {
	if (exact && got != need) || got < need {
		reason := "is too short"
		if exact {
			reason = "has the wrong length"
		}
		return invalid(name, reason)
	}
	return nil
}

func modelScalar[T Float](name string, v T, positive bool) error {
	if !isFinite(v) || v < 0 || (positive && v == 0) {
		reason := "must be finite and at least 0"
		if positive {
			reason = "must be finite and greater than 0"
		}
		return invalid(name, reason)
	}
	return nil
}

func modelSlice[T Float](name string, v []T, n int, positive bool) error {
	if e := modelLength(name, len(v), n, true); e != nil {
		return e
	}
	for _, a := range v {
		if e := modelScalar(name, a, positive); e != nil {
			return e
		}
	}
	return nil
}

func modelComposition[T Float](x []T, n int) (float64, error) {
	if e := modelLength("x", len(x), n, true); e != nil {
		return 0, e
	}
	s := 0.0
	for _, a := range x {
		if e := modelScalar("x", a, false); e != nil {
			return 0, e
		}
		s += float64(a)
	}
	if !isFinite(s) || s <= 0 {
		return 0, invalid("x", "the sum must be finite and greater than 0")
	}
	return s, nil
}

func nrtlInputs[T Float](tau *Interaction[T], alpha []T, t T, x []T) (float64, error) {
	if e := modelSlice("alpha", alpha, tau.n*tau.n, false); e != nil {
		return 0, e
	}
	if e := modelScalar("t", t, true); e != nil {
		return 0, e
	}
	return modelComposition(x, tau.n)
}

func nrtlTG[T Float](tau *Interaction[T], alpha []T, i, j int, t, lt float64) (float64, float64) {
	e := tau.eval(i, j, t, lt)
	return e, math.Exp(-(float64(alpha[i*tau.n+j]) * e))
}

func nrtlColumn[T Float](tau *Interaction[T], alpha []T, t, lt float64, x []T, s float64, j int) (float64, float64) {
	den, num := 0.0, 0.0
	for k, a := range x {
		xn := float64(a) / s
		e, g := nrtlTG(tau, alpha, k, j, t, lt)
		den += float64(xn * g)
		num += float64((xn * e) * g)
	}
	return den, num
}

func nrtlDerivative[T Float](tau *Interaction[T], alpha []T, k, j int, t, lt float64, w []float64) (float64, float64) {
	e, g := nrtlTG(tau, alpha, k, j, t, lt)
	den, num := w[j], w[tau.n+j]
	ds := g - den
	return ds, ((float64(e*g) - num) - float64((num/den)*ds)) / den
}

func nrtlGamma[T Float](tau *Interaction[T], alpha []T, t T, x []T, work []float64, out []T, dn bool) error {
	s, e := nrtlInputs(tau, alpha, t, x)
	if e != nil {
		return e
	}
	n := tau.n
	size := n
	if dn {
		size *= n
	}
	if e = modelLength("work", len(work), 2*n, false); e != nil {
		return e
	}
	if e = modelLength("out", len(out), size, true); e != nil {
		return e
	}
	temp, lt := float64(t), math.Log(float64(t))
	for j := range x {
		work[j], work[n+j] = nrtlColumn(tau, alpha, temp, lt, x, s, j)
	}
	for index := range out {
		i, k := index, 0
		if dn {
			i, k = index/n, index%n
		}
		acc := work[n+i] / work[i]
		if dn {
			_, acc = nrtlDerivative(tau, alpha, k, i, temp, lt, work)
		}
		for j, xj := range x {
			xn := float64(xj) / s
			e, g := nrtlTG(tau, alpha, i, j, temp, lt)
			den := work[j]
			w := (xn * g) / den
			if dn {
				ds, dr := nrtlDerivative(tau, alpha, k, j, temp, lt, work)
				delta := 0.0
				if j == k {
					delta = 1
				}
				dw := (float64((delta-xn)*g) - float64(w*ds)) / den
				acc += float64(dw*(e-work[n+j]/den)) - float64(w*dr)
			} else {
				acc += float64(w * (e - work[n+j]/den))
			}
		}
		out[index], e = binaryValue[T](acc)
		if e != nil {
			return e
		}
	}
	return nil
}

// NrtlLnGamma returns dimensionless ln gamma_i = C_i/S_i + sum_j x_j G_ij/S_j*(tau_ij-C_j/S_j), G=exp(-alpha*tau), S_j=sum x_k G_kj, C_j=sum x_k tau_kj G_kj, with normalized amounts.
// InvalidInputError checks alpha (n*n, finite nonnegative), t (positive K), x, work (at least 2*n), out (n), in order; NoValueError marks nonfinite results or rounding overflow.
func NrtlLnGamma[T Float](tau *Interaction[T], alpha []T, t T, x []T, work []float64, out []T) error {
	return nrtlGamma(tau, alpha, t, x, work, out, false)
}

// NrtlLnGammaDn returns dimensionless row-major sum(x)*d(ln gamma_i)/dN_k using ds_j=G_kj-S_j, dc_j=tau_kj*G_kj-C_j, dr_j=(dc_j-(C_j/S_j)*ds_j)/S_j and d(w_j*(tau_ij-C_j/S_j)).
// InvalidInputError follows NrtlLnGamma checks, with n*n output entries; NoValueError marks nonfinite results or rounding overflow. Temperature is in K.
func NrtlLnGammaDn[T Float](tau *Interaction[T], alpha []T, t T, x []T, work []float64, out []T) error {
	return nrtlGamma(tau, alpha, t, x, work, out, true)
}

// NrtlGibbsExcess returns dimensionless gE/(R*t)=sum_i (xn_i*C_i)/S_i with the sums defined by NrtlLnGamma and t in K.
// InvalidInputError checks alpha, t, x in that order; NoValueError marks nonfinite results or rounding overflow.
func NrtlGibbsExcess[T Float](tau *Interaction[T], alpha []T, t T, x []T) (T, error) {
	s, e := nrtlInputs(tau, alpha, t, x)
	if e != nil {
		return 0, e
	}
	acc := 0.0
	for i, xi := range x {
		den, num := nrtlColumn(tau, alpha, float64(t), math.Log(float64(t)), x, s, i)
		acc += (float64(xi) / s * num) / den
	}
	return binaryValue[T](acc)
}
