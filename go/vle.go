package activity

import (
	"errors"
	"math"
)

// DewSteps is the maximum number of successive-substitution steps.
const DewSteps uint32 = 200

func vleInputs[T Float](name string, psat, x []T) (float64, error) {
	if err := modelLength("psat", len(psat), 1, false); err != nil {
		return 0, err
	}
	if err := positiveSlice("psat", psat); err != nil {
		return 0, err
	}
	sum, err := modelInputs(len(psat), []string{"x"}, x)
	var input *InvalidInputError
	if errors.As(err, &input) {
		input.Name = name
	}
	return sum, err
}

// BubblePressure returns p=sum_i ((x_i/sum(x))*exp(ln_gamma_i))*psat_i in psat units; y receives vapor fractions, and lnGamma writes logarithms for x.
// InvalidInputError checks psat (nonempty, positive, finite), composition x, then y (length n).
// Closure errors propagate; NoValueError reports nonfinite pressure or fractions after rounding.
func BubblePressure[T Float](psat, x []T, lnGamma func([]T, []T) error, y []T) (T, error) {
	s, err := vleInputs("x", psat, x)
	if err != nil {
		return 0, err
	}
	if err := modelLength("y", len(y), len(psat), true); err != nil {
		return 0, err
	}
	if err := lnGamma(x, y); err != nil {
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

// DewPressure returns p=1/sum_i ((y_i/sum(y))/(exp(ln_gamma_i)*psat_i)) in psat units; x receives liquid fractions, and lnGamma writes logarithms into work.
// InvalidInputError checks psat (nonempty, positive, finite), composition y, work (at least n), then x (length n).
// Closure errors propagate; NoValueError reports nonfinite stored values; NotConvergedError reports DewSteps iterations without pressure and fraction convergence at 16 eps.
func DewPressure[T Float](psat, y []T, lnGamma func([]T, []T) error, work, x []T) (T, error) {
	n := len(psat)
	s, err := vleInputs("y", psat, y)
	if err != nil {
		return 0, err
	}
	if err := modelLength("work", len(work), n, false); err != nil {
		return 0, err
	}
	if err := modelLength("x", len(x), n, true); err != nil {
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
		if err := lnGamma(x, work); err != nil {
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
