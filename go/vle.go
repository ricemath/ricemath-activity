package activity

import "math"

// DewSteps is the maximum number of successive-substitution steps.
const DewSteps uint32 = 200

func vlePressures[T Float](psat []T) error {
	if err := modelLength("psat", len(psat), 1, false); err != nil {
		return err
	}
	return positiveSlice("psat", psat)
}

func vleComposition[T Float](name string, x []T, n int) (float64, error) {
	if err := modelLength(name, len(x), n, true); err != nil {
		return 0, err
	}
	sum := 0.0
	for _, v := range x {
		if !isFinite(v) || v < 0 {
			return 0, invalid(name, "must be finite and at least 0")
		}
		sum += float64(v)
	}
	if !isFinite(sum) || sum <= 0 {
		return 0, invalid(name, "the sum must be finite and greater than 0")
	}
	return sum, nil
}

// BubblePressure returns p=sum_i ((x_i/sum(x))*exp(ln_gamma_i))*psat_i,
// in the pressure unit of psat, and writes normalized vapor fractions into y.
// lnGamma writes dimensionless activity logarithms for the liquid amounts x.
// InvalidInputError checks nonempty positive finite psat, composition x, then y
// (exactly len(psat)). Closure errors propagate. NoValueError reports nonfinite
// pressure or fractions in the output type. Outputs are unspecified on error.
func BubblePressure[T Float](psat, x []T, lnGamma func([]T, []T) error, y []T) (T, error) {
	if err := vlePressures(psat); err != nil {
		return 0, err
	}
	s, err := vleComposition("x", x, len(psat))
	if err != nil {
		return 0, err
	}
	if err = modelLength("y", len(y), len(psat), true); err != nil {
		return 0, err
	}
	if err = lnGamma(x, y); err != nil {
		return 0, err
	}
	p := 0.0
	for i, xi := range x {
		p += float64(((float64(xi) / s) * math.Exp(float64(y[i]))) * float64(psat[i]))
	}
	result, err := binaryValue[T](p)
	if err != nil {
		return 0, err
	}
	for i, xi := range x {
		if y[i], err = binaryValue[T]((((float64(xi) / s) * math.Exp(float64(y[i]))) * float64(psat[i])) / p); err != nil {
			return 0, err
		}
	}
	return result, nil
}

func dewFractions[T Float](psat, y, lg, x []T, s, p float64) (float64, error) {
	dx := 0.0
	for i, yi := range y {
		next := ((float64(yi) / s) * p) / (math.Exp(float64(lg[i])) * float64(psat[i]))
		stored, err := binaryValue[T](next)
		if err != nil {
			return 0, err
		}
		dx = math.Max(dx, math.Abs(next-float64(x[i])))
		x[i] = stored
	}
	return dx, nil
}

// DewPressure returns p=1/sum_i ((y_i/sum(y))/(exp(ln_gamma_i)*psat_i)),
// in the pressure unit of psat, and writes liquid fractions into x.
// lnGamma writes liquid activity logarithms; work stores len(psat) logarithms.
// InvalidInputError checks nonempty positive finite psat, composition y, work
// (at least len(psat)), then x (exactly len(psat)). Closure errors propagate.
// NoValueError reports nonfinite stored values. NotConvergedError reports
// DewSteps iterations without both pressure and composition convergence at 16 eps.
// Outputs are unspecified on error; scratch entries beyond len(psat) are untouched.
func DewPressure[T Float](psat, y []T, lnGamma func([]T, []T) error, work, x []T) (T, error) {
	if err := vlePressures(psat); err != nil {
		return 0, err
	}
	n := len(psat)
	s, err := vleComposition("y", y, n)
	if err != nil {
		return 0, err
	}
	if err = modelLength("work", len(work), n, false); err != nil {
		return 0, err
	}
	if err = modelLength("x", len(x), n, true); err != nil {
		return 0, err
	}
	work = work[:n]
	acc := 0.0
	for i, yi := range y {
		acc += (float64(yi) / s) / float64(psat[i])
	}
	p, err := binaryValue[float64](1 / acc)
	if err != nil {
		return 0, err
	}
	for i, yi := range y {
		if x[i], err = binaryValue[T](((float64(yi) / s) * p) / float64(psat[i])); err != nil {
			return 0, err
		}
	}
	tol := 16 * float64(epsilon[T]())
	for step := uint32(0); step < DewSteps; step++ {
		if err = lnGamma(x, work); err != nil {
			return 0, err
		}
		acc = 0
		for i, yi := range y {
			acc += (float64(yi) / s) / (math.Exp(float64(work[i])) * float64(psat[i]))
		}
		next, err := binaryValue[float64](1 / acc)
		if err != nil {
			return 0, err
		}
		dx, err := dewFractions(psat, y, work, x, s, next)
		if err != nil {
			return 0, err
		}
		if math.Abs(next-p) <= tol*next && dx <= tol {
			return binaryValue[T](next)
		}
		p = next
	}
	return 0, &NotConvergedError{Steps: DewSteps}
}
