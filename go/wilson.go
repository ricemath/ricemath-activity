package activity

import "math"

// WilsonWork is the number of float64 scratch entries per component.
const WilsonWork = 1

func wilsonSum[T Float](lambda *Interaction[T], temp, lnT float64, x []T, sum float64, i int) float64 {
	acc := 0.0
	for j, xj := range x {
		acc += float64((float64(xj) / sum) * math.Exp(lambda.eval(i, j, temp, lnT)))
	}
	return acc
}

// WilsonLnGamma writes dimensionless ln gamma_i = (1-ln S_i)-sum_k (xn_k*Lambda_ki)/S_k,
// with S_i=sum_j xn_j*Lambda_ij, xn=x/sum(x), Lambda=exp(E(t)), and t in K.
// InvalidInputError checks t, x, work (at least WilsonWork*n), then out (exactly n).
// Zero amounts receive infinite-dilution values. NoValueError reports nonfinite
// results, exponential overflow or output rounding overflow. Outputs are unspecified on error.
func WilsonLnGamma[T Float](lambda *Interaction[T], t T, x []T, work []float64, out []T) error {
	s, err := modelInputs(lambda.n, []string{"t", "x"}, []T{t}, x)
	if err != nil {
		return err
	}
	if err = modelLength("work", len(work), WilsonWork*lambda.n, false); err != nil {
		return err
	}
	if err = modelLength("out", len(out), lambda.n, true); err != nil {
		return err
	}
	temp, lnT := float64(t), math.Log(float64(t))
	for i := range x {
		work[i] = wilsonSum(lambda, temp, lnT, x, s, i)
	}
	for i := range out {
		acc := 0.0
		for k, xk := range x {
			acc += ((float64(xk) / s) * math.Exp(lambda.eval(k, i, temp, lnT))) / work[k]
		}
		if out[i], err = binaryValue[T]((1 - math.Log(work[i])) - acc); err != nil {
			return err
		}
	}
	return nil
}

// WilsonGibbsExcess returns dimensionless gE/(R*t) = -sum_i xn_i*ln S_i,
// where xn=x/sum(x), S_i=sum_j xn_j*exp(E_ij(t)), and t is in K.
// InvalidInputError checks positive finite t, then finite nonnegative amounts x
// of length n with positive finite sum. NoValueError reports nonfinite results,
// exponential overflow or output rounding overflow. No scratch slice is needed.
func WilsonGibbsExcess[T Float](lambda *Interaction[T], t T, x []T) (T, error) {
	s, err := modelInputs(lambda.n, []string{"t", "x"}, []T{t}, x)
	if err != nil {
		return 0, err
	}
	temp, lnT, acc := float64(t), math.Log(float64(t)), 0.0
	for i, xi := range x {
		si := wilsonSum(lambda, temp, lnT, x, s, i)
		acc += float64((float64(xi) / s) * math.Log(si))
	}
	return binaryValue[T](-acc)
}
