package activity

import "math"

func regularInputs[T Float](v, d []T, t T, x []T) (float64, error) {
	if e := modelLength("v", len(v), 1, false); e != nil {
		return 0, e
	}
	if e := modelSlice("v", v, len(v), true); e != nil {
		return 0, e
	}
	if e := modelSlice("delta", d, len(v), false); e != nil {
		return 0, e
	}
	if e := modelScalar("t", t, true); e != nil {
		return 0, e
	}
	return modelComposition(x, len(v))
}

func regularMeans[T Float](v, d []T, t T, x []T, s float64) (float64, float64, float64) {
	vb, vd := 0.0, 0.0
	for j, a := range x {
		xn, vol := float64(a)/s, float64(v[j])
		vb += float64(xn * vol)
		vd += float64((xn * vol) * float64(d[j]))
	}
	return vb, vd / vb, 8.31446261815324 * float64(t)
}

func regularGamma[T Float](v, d []T, t T, x, out []T, flory, dn bool) error {
	s, e := regularInputs(v, d, t, x)
	if e != nil {
		return e
	}
	n, size := len(v), len(v)
	if dn {
		size *= n
	}
	if e = modelLength("out", len(out), size, true); e != nil {
		return e
	}
	vb, db, rt := regularMeans(v, d, t, x, s)
	den := rt * vb
	if dn {
		if _, e = binaryValue[float64](den); e != nil {
			return e
		}
	}
	for k := range out {
		i := k
		if dn {
			i = k / n
		}
		vi := float64(v[i])
		ddi := float64(d[i]) - db
		y := (vi * (ddi * ddi)) / rt
		if dn {
			j := k % n
			vj := float64(v[j])
			ddj := float64(d[j]) - db
			y = (((-2 * vi) * vj) * (ddi * ddj)) / den
			if flory {
				y += ((vi - vb) * (vj - vb)) / (vb * vb)
			}
		} else if flory {
			ratio := vi / vb
			y += (math.Log(ratio) + 1) - ratio
		}
		out[k], e = binaryValue[T](y)
		if e != nil {
			return e
		}
	}
	return nil
}

func regularEnergy[T Float](v, d []T, t T, x []T, flory bool) (T, error) {
	s, e := regularInputs(v, d, t, x)
	if e != nil {
		return 0, e
	}
	vb, db, rt := regularMeans(v, d, t, x, s)
	acc := 0.0
	for i, a := range x {
		dd := float64(d[i]) - db
		acc += float64(((float64(a) / s) * float64(v[i])) * (dd * dd))
	}
	g := acc / rt
	if flory {
		extra := 0.0
		for i, a := range x {
			extra += float64((float64(a) / s) * math.Log(float64(v[i])/vb))
		}
		g += extra
	}
	return binaryValue[T](g)
}

// RegularLnGamma returns dimensionless ln gamma_i=v_i*(delta_i-dbar)^2/(R*t), dbar=sum xn*v*delta / sum xn*v, xn=x/sum(x).
// InvalidInputError checks nonempty positive v (m^3/mol), nonnegative delta (Pa^0.5), positive t (K), valid amounts x, then out (n); all inputs must be finite. NoValueError marks nonfinite results or rounding overflow.
func RegularLnGamma[T Float](v, delta []T, t T, x, out []T) error {
	return regularGamma(v, delta, t, x, out, false, false)
}

// RegularGibbsExcess returns dimensionless gE/(R*t)=sum xn_i*v_i*(delta_i-dbar)^2/(R*t), with dbar as in RegularLnGamma.
// InvalidInputError checks v, delta, t, x as in RegularLnGamma (same units); NoValueError marks nonfinite results or rounding overflow.
func RegularGibbsExcess[T Float](v, delta []T, t T, x []T) (T, error) {
	return regularEnergy(v, delta, t, x, false)
}

// RegularFloryHugginsLnGamma adds ln(v_i/vbar)+1-v_i/vbar to RegularLnGamma, vbar=sum xn*v; outputs are dimensionless.
// InvalidInputError checks v, delta, t, x, out as in RegularLnGamma (same units); NoValueError marks nonfinite results or rounding overflow.
func RegularFloryHugginsLnGamma[T Float](v, delta []T, t T, x, out []T) error {
	return regularGamma(v, delta, t, x, out, true, false)
}

// RegularFloryHugginsGibbsExcess adds sum xn_i*ln(v_i/vbar) to RegularGibbsExcess; the result is dimensionless gE/(R*t).
// InvalidInputError checks v, delta, t, x as in RegularLnGamma (same units); NoValueError marks nonfinite results or rounding overflow.
func RegularFloryHugginsGibbsExcess[T Float](v, delta []T, t T, x []T) (T, error) {
	return regularEnergy(v, delta, t, x, true)
}

// RegularLnGammaDn returns dimensionless row-major sum(x)*d(ln gamma_i)/dN_j = (-2*v_i)*v_j*(delta_i-dbar)*(delta_j-dbar)/(R*t*vbar).
// InvalidInputError checks v, delta, t, x as in RegularLnGamma (same units), then out (n*n); NoValueError marks nonfinite denominator, result or rounding overflow.
func RegularLnGammaDn[T Float](v, delta []T, t T, x, out []T) error {
	return regularGamma(v, delta, t, x, out, false, true)
}

// RegularFloryHugginsLnGammaDn adds (v_i-vbar)*(v_j-vbar)/(vbar*vbar) to RegularLnGammaDn; output is dimensionless.
// InvalidInputError checks v, delta, t, x, out as in RegularLnGammaDn (same units); NoValueError marks nonfinite denominator, result or rounding overflow.
func RegularFloryHugginsLnGammaDn[T Float](v, delta []T, t T, x, out []T) error {
	return regularGamma(v, delta, t, x, out, true, true)
}
