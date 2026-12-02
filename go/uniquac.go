package activity

import "math"

type uniquacTerms struct {
	t, lnT, s, rbar, qbar, sumL float64
}

func uniquacL(r, q float64) float64          { return float64(5*(r-q)) - (r - 1) }
func uniquacSize(phi, th, q float64) float64 { return math.Log(phi) + float64((5*q)*math.Log(th/phi)) }

func uniquacChecked[T Float](r, q []T, n int, t T, x []T) (uniquacTerms, error) {
	var terms uniquacTerms
	for _, field := range []struct {
		name   string
		values []T
	}{{"r", r}, {"q", q}} {
		if err := modelLength(field.name, len(field.values), n, true); err != nil {
			return terms, err
		}
		if err := positiveSlice(field.name, field.values); err != nil {
			return terms, err
		}
	}
	s, err := modelInputs(n, []string{"t", "x"}, []T{t}, x)
	if err != nil {
		return terms, err
	}
	terms.t, terms.lnT, terms.s = float64(t), math.Log(float64(t)), s
	for j, xj := range x {
		xn := float64(xj) / s
		terms.rbar += float64(xn * float64(r[j]))
		terms.qbar += float64(xn * float64(q[j]))
	}
	for j, xj := range x {
		terms.sumL += float64((float64(xj) / s) * uniquacL(float64(r[j]), float64(q[j])))
	}
	return terms, nil
}

func uniquacTheta[T Float](q, x []T, u uniquacTerms, j int) float64 {
	return ((float64(x[j]) / u.s) * float64(q[j])) / u.qbar
}

func uniquacTau[T Float](tau *Interaction[T], u uniquacTerms, i, j int) float64 {
	return math.Exp(tau.eval(i, j, u.t, u.lnT))
}

func uniquacSegment[T Float](tau *Interaction[T], q, x []T, u uniquacTerms, i int) float64 {
	acc := 0.0
	for j := range x {
		acc += float64(uniquacTheta(q, x, u, j) * uniquacTau(tau, u, j, i))
	}
	return acc
}

func uniquacAt[T Float](r, q []T, tau *Interaction[T], x []T, work []float64, u uniquacTerms, i int) float64 {
	phi, th, area := float64(r[i])/u.rbar, float64(q[i])/u.qbar, float64(q[i])
	comb := (uniquacSize(phi, th, area) + uniquacL(float64(r[i]), area)) - float64(phi*u.sumL)
	acc := 0.0
	for j := range x {
		acc += (uniquacTheta(q, x, u, j) * uniquacTau(tau, u, i, j)) / work[j]
	}
	res := area * ((1 - math.Log(work[i])) - acc)
	return comb + res
}

func uniquacDTheta[T Float](q, x []T, u uniquacTerms, j, k int) float64 {
	first := 0.0
	if j == k {
		first = float64(q[j])
	}
	return (first - float64(uniquacTheta(q, x, u, j)*float64(q[k]))) / u.qbar
}

func uniquacDSegment[T Float](tau *Interaction[T], q, x []T, u uniquacTerms, i, k int) float64 {
	acc := 0.0
	for j := range x {
		acc += float64(uniquacDTheta(q, x, u, j, k) * uniquacTau(tau, u, j, i))
	}
	return acc
}

func uniquacDAt[T Float](r, q []T, tau *Interaction[T], x []T, work []float64, u uniquacTerms, i, k int) float64 {
	phi, th, area := float64(r[i])/u.rbar, float64(q[i])/u.qbar, float64(q[i])
	dphi := -phi * ((float64(r[k]) - u.rbar) / u.rbar)
	dth := -th * ((float64(q[k]) - u.qbar) / u.qbar)
	dl := uniquacL(float64(r[k]), float64(q[k])) - u.sumL
	comb := ((dphi/phi + float64((5*area)*(dth/th-dphi/phi))) - float64(dphi*u.sumL)) - float64(phi*dl)
	acc := uniquacDSegment(tau, q, x, u, i, k) / work[i]
	for j := range x {
		bigT, tij := work[j], uniquacTau(tau, u, i, j)
		first := (uniquacDTheta(q, x, u, j, k) * tij) / bigT
		second := ((uniquacTheta(q, x, u, j) * tij) * uniquacDSegment(tau, q, x, u, j, k)) / (bigT * bigT)
		acc += first - second
	}
	return comb - float64(area*acc)
}

func uniquacGamma[T Float](r, q []T, tau *Interaction[T], t T, x []T, work []float64, out []T, dn bool) error {
	n := tau.Count()
	u, err := uniquacChecked(r, q, n, t, x)
	if err != nil {
		return err
	}
	if err = modelLength("work", len(work), n, false); err != nil {
		return err
	}
	size := n
	if dn {
		size *= n
	}
	if err = modelLength("out", len(out), size, true); err != nil {
		return err
	}
	for i := range x {
		work[i] = uniquacSegment(tau, q, x, u, i)
	}
	for i := range out {
		var v float64
		if dn {
			v = uniquacDAt(r, q, tau, x, work, u, i/n, i%n)
		} else {
			v = uniquacAt(r, q, tau, x, work, u, i)
		}
		if out[i], err = binaryValue[T](v); err != nil {
			return err
		}
	}
	return nil
}

// UniquacLnGamma returns dimensionless ln gamma_i = comb_i + res_i with z=10.
// With normalized xn, rbar=sum xn*r, qbar=sum xn*q, phi=r/rbar,
// th=q/qbar, theta=xn*q/qbar, l=5*(r-q)-(r-1), L=sum xn*l,
// and S_i=sum_j theta_j*tau_ji, comb=ln(phi)+5*q*ln(th/phi)+l-phi*L
// and res=q*(1-ln(S_i)-sum_j theta_j*tau_ij/S_j).
// tau holds ln(tau_ij); t is in K. All sums follow index order in float64.
// InvalidInputError checks r, q (n finite positive entries), t (finite positive),
// x (n finite nonnegative amounts, finite positive sum), work (at least n),
// then out (exactly n), in that order. NoValueError marks nonfinite results
// or output range overflow. Zero amounts are allowed; out is unspecified on error.
func UniquacLnGamma[T Float](r, q []T, tau *Interaction[T], t T, x []T, work []float64, out []T) error {
	return uniquacGamma(r, q, tau, t, x, work, out, false)
}

// UniquacLnGammaDn returns dimensionless sum(x)*d(ln gamma_i)/dN_k,
// row-major at out[i*n+k], by differentiating UniquacLnGamma at fixed t in K.
// The chain rule uses dtheta_j=(delta_jk*q_j-theta_j*q_k)/qbar,
// dS_i=sum_j dtheta_j*tau_ji and dphi=-phi*(r_k-rbar)/rbar,
// dth=-th*(q_k-qbar)/qbar, dL=l_k-L. These derivatives are scaled by sum(x).
// InvalidInputError follows UniquacLnGamma argument order, with exactly n*n
// output entries and at least n work entries. NoValueError marks nonfinite
// results or output range overflow. Outputs are unspecified on error.
func UniquacLnGammaDn[T Float](r, q []T, tau *Interaction[T], t T, x []T, work []float64, out []T) error {
	return uniquacGamma(r, q, tau, t, x, work, out, true)
}

// UniquacGibbsExcess returns dimensionless gE/(R*t) =
// sum_i xn_i*(ln(phi_i)+5*q_i*ln(th_i/phi_i))-sum_i(q_i*xn_i)*ln(S_i),
// with the ratios and segments of UniquacLnGamma and t in K.
// InvalidInputError checks r, q, t, x in that order, under UniquacLnGamma rules.
// NoValueError marks nonfinite results or output range overflow.
func UniquacGibbsExcess[T Float](r, q []T, tau *Interaction[T], t T, x []T) (T, error) {
	u, err := uniquacChecked(r, q, tau.Count(), t, x)
	if err != nil {
		return 0, err
	}
	size, res := 0.0, 0.0
	for i, xi := range x {
		xn, area := float64(xi)/u.s, float64(q[i])
		phi, th := float64(r[i])/u.rbar, area/u.qbar
		bigT := uniquacSegment(tau, q, x, u, i)
		size += float64(xn * uniquacSize(phi, th, area))
		res += float64((area * xn) * math.Log(bigT))
	}
	return binaryValue[T](size - res)
}
