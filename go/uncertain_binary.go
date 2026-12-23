package activity

import "math"

var (
	binaryReasons = []string{
		"no single finite slope with respect to a12",
		"no single finite slope with respect to a21",
		"no single finite slope with respect to x1",
	}
	binaryNames = []string{"a12", "a21", "x1"}
)

type binaryKind int

const (
	kindLn binaryKind = iota
	kindGe
	kindDx
	kindStab
)

func binaryDuals(van bool, f binaryKind, a12, a21, x1 dual) [2]dual {
	one, two := dconst(1), dconst(2)
	x2 := one.sub(x1)
	if !van {
		p := two.mul(a21.sub(a12))
		q := two.mul(a12.sub(a21))
		d1 := two.neg().mul(x2).mul(a12.add(p.mul(x1))).add(x2.mul(x2).mul(p))
		d2 := two.mul(x1).mul(a21.add(q.mul(x2))).sub(x1.mul(x1).mul(q))
		switch f {
		case kindLn:
			return [2]dual{
				x2.mul(x2).mul(a12.add(two.mul(a21.sub(a12)).mul(x1))),
				x1.mul(x1).mul(a21.add(two.mul(a12.sub(a21)).mul(x2))),
			}
		case kindGe:
			return [2]dual{x1.mul(x2).mul(a21.mul(x1).add(a12.mul(x2))), dconst(0)}
		case kindDx:
			return [2]dual{d1, d2}
		case kindStab:
		}
		return [2]dual{one.add(x1.mul(d1)), dconst(0)}
	}
	d := a12.mul(x1).add(a21.mul(x2))
	u := a21.mul(x2).div(d)
	w := a12.mul(x1).div(d)
	dd := a12.sub(a21)
	du := a21.neg().sub(u.mul(dd)).div(d)
	dw := a12.sub(w.mul(dd)).div(d)
	d1 := two.mul(a12).mul(u.mul(du))
	d2 := two.mul(a21).mul(w.mul(dw))
	switch f {
	case kindLn:
		return [2]dual{a12.mul(u.mul(u)), a21.mul(w.mul(w))}
	case kindGe:
		return [2]dual{a12.mul(a21).mul(x1.mul(x2)).div(d), dconst(0)}
	case kindDx:
		return [2]dual{d1, d2}
	case kindStab:
	}
	return [2]dual{one.add(x1.mul(d1)), dconst(0)}
}

func binaryPlain[T Float](van bool, f binaryKind, v []T) (out [2]T, err error) {
	a, b, x := v[0], v[1], v[2]
	switch f {
	case kindLn, kindDx:
		out, err = binaryGamma(a, b, x, van, f == kindDx)
	case kindGe:
		out[0], err = binaryEnergy(a, b, x, van)
	case kindStab:
		out[0], err = binaryStability(a, b, x, van)
	}
	return out, err
}

type binaryEval[T Float] struct {
	plain   [2]T
	grads   [2][]float64
	warning *Warning
}

func evalBinary[T Float](van bool, f binaryKind, v []T, u []float64) (binaryEval[T], error) {
	plain, err := binaryPlain(van, f, v)
	if err != nil {
		return binaryEval[T]{}, err
	}
	x := toF64s(v)
	a12, a21, x1 := x[0], x[1], x[2]
	warning := near("x1", x1, u[2], 1, false)
	nan := math.NaN()
	zero := a12 == 0 && a21 == 0
	var grads [2][]float64
	if van && zero {
		// Value and slope in x1 are 0 (stability 1): the slope in a12, a21 depends on the direction.
		grads = [2][]float64{{nan, nan, 0}, {nan, nan, 0}}
	} else {
		d := binaryDuals(van, f, dvar(a12, 0), dvar(a21, 1), dvar(x1, 2))
		grads = [2][]float64{d[0].d[:3], d[1].d[:3]}
	}
	if van && !zero {
		nearA := math.Abs(a12) <= 2*u[0]
		nearB := math.Abs(a21) <= 2*u[1]
		if nearA && nearB && (u[0] > 0 || u[1] > 0) {
			for _, g := range grads {
				g[0], g[1] = nan, nan
			}
		} else {
			if warning == nil && u[0] > 0 && nearA {
				warning = &Warning{Input: "a12"}
			}
			if warning == nil && u[1] > 0 && nearB {
				warning = &Warning{Input: "a21"}
			}
		}
	}
	return binaryEval[T]{plain: plain, grads: grads, warning: warning}, nil
}

var noOutput = "no such output"

func runBinaryU[T Float](van bool, f binaryKind, m [3]Measured[T], outputs int) ([2]Uncertain[T], error) {
	v, s := splitMeasured(m[:]...)
	u, err := checkStdDevs(binaryNames, s)
	if err != nil {
		return [2]Uncertain[T]{}, err
	}
	e, err := evalBinary(van, f, v, u)
	if err != nil {
		return [2]Uncertain[T]{}, err
	}
	out := [2]Uncertain[T]{finishU(e.plain[0], e.grads[0], u, nil, e.warning, binaryReasons), unavailable[T](noOutput)}
	if outputs > 1 {
		out[1] = finishU(e.plain[1], e.grads[1], u, nil, e.warning, binaryReasons)
	}
	return out, nil
}

func runBinaryPropagate[T Float](van bool, f binaryKind, value, stdDev []T, corr [][]T, outputs int) ([2]Propagated[T], error) {
	if err := checkShapes(3, value, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	u, err := checkStdDevs(binaryNames, stdDev)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	r, err := toCorrelation(3, corr)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	e, err := evalBinary(van, f, value, u)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	out := [2]Propagated[T]{finishPropagate(e.plain[0], e.grads[0], u, r, e.warning, binaryReasons), {Output: unavailable[T](noOutput)}}
	if outputs > 1 {
		out[1] = finishPropagate(e.plain[1], e.grads[1], u, r, e.warning, binaryReasons)
	}
	return out, nil
}

func pairU[T Float](van bool, f binaryKind, a12, a21, x1 Measured[T]) ([2]Uncertain[T], error) {
	return runBinaryU(van, f, [3]Measured[T]{a12, a21, x1}, 2)
}

func oneU[T Float](van bool, f binaryKind, a12, a21, x1 Measured[T]) (Uncertain[T], error) {
	r, err := runBinaryU(van, f, [3]Measured[T]{a12, a21, x1}, 1)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return single(r[0])
}

func onePropagate[T Float](van bool, f binaryKind, value, stdDev []T, corr [][]T) (Propagated[T], error) {
	r, err := runBinaryPropagate(van, f, value, stdDev, corr, 1)
	if err != nil {
		return Propagated[T]{}, err
	}
	return singleP(r[0])
}

// MargulesLnGammaU is the uncertain form of MargulesLnGamma: one Measured for each input, in the
// order of the plain function. The values have the bits of the plain result.
func MargulesLnGammaU[T Float](a12, a21, x1 Measured[T]) ([2]Uncertain[T], error) {
	return pairU(false, kindLn, a12, a21, x1)
}

// MargulesLnGammaPropagate takes value and stdDev as slices of (a12, a21, x1) and an optional
// correlation matrix (nil is the identity). Each output has its full gradient.
func MargulesLnGammaPropagate[T Float](value, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	return runBinaryPropagate(false, kindLn, value, stdDev, corr, 2)
}

// MargulesGibbsExcessU is the uncertain form of MargulesGibbsExcess.
func MargulesGibbsExcessU[T Float](a12, a21, x1 Measured[T]) (Uncertain[T], error) {
	return oneU(false, kindGe, a12, a21, x1)
}

// MargulesGibbsExcessPropagate is the slice form of MargulesGibbsExcessU, with the gradient.
func MargulesGibbsExcessPropagate[T Float](value, stdDev []T, corr [][]T) (Propagated[T], error) {
	return onePropagate(false, kindGe, value, stdDev, corr)
}

// MargulesLnGammaDxU is the uncertain form of MargulesLnGammaDx.
func MargulesLnGammaDxU[T Float](a12, a21, x1 Measured[T]) ([2]Uncertain[T], error) {
	return pairU(false, kindDx, a12, a21, x1)
}

// MargulesLnGammaDxPropagate is the slice form of MargulesLnGammaDxU, with the gradients.
func MargulesLnGammaDxPropagate[T Float](value, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	return runBinaryPropagate(false, kindDx, value, stdDev, corr, 2)
}

// MargulesStabilityU is the uncertain form of MargulesStability.
func MargulesStabilityU[T Float](a12, a21, x1 Measured[T]) (Uncertain[T], error) {
	return oneU(false, kindStab, a12, a21, x1)
}

// MargulesStabilityPropagate is the slice form of MargulesStabilityU, with the gradient.
func MargulesStabilityPropagate[T Float](value, stdDev []T, corr [][]T) (Propagated[T], error) {
	return onePropagate(false, kindStab, value, stdDev, corr)
}

// VanLaarLnGammaU is the uncertain form of VanLaarLnGamma. At a12 = a21 = 0 the slope depends on
// the direction: with an uncertain a12 or a21 within 2 standard deviations of that point the
// outputs are unavailable.
func VanLaarLnGammaU[T Float](a12, a21, x1 Measured[T]) ([2]Uncertain[T], error) {
	return pairU(true, kindLn, a12, a21, x1)
}

// VanLaarLnGammaPropagate is the slice form of VanLaarLnGammaU, with the gradients.
func VanLaarLnGammaPropagate[T Float](value, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	return runBinaryPropagate(true, kindLn, value, stdDev, corr, 2)
}

// VanLaarGibbsExcessU is the uncertain form of VanLaarGibbsExcess.
func VanLaarGibbsExcessU[T Float](a12, a21, x1 Measured[T]) (Uncertain[T], error) {
	return oneU(true, kindGe, a12, a21, x1)
}

// VanLaarGibbsExcessPropagate is the slice form of VanLaarGibbsExcessU, with the gradient.
func VanLaarGibbsExcessPropagate[T Float](value, stdDev []T, corr [][]T) (Propagated[T], error) {
	return onePropagate(true, kindGe, value, stdDev, corr)
}

// VanLaarLnGammaDxU is the uncertain form of VanLaarLnGammaDx.
func VanLaarLnGammaDxU[T Float](a12, a21, x1 Measured[T]) ([2]Uncertain[T], error) {
	return pairU(true, kindDx, a12, a21, x1)
}

// VanLaarLnGammaDxPropagate is the slice form of VanLaarLnGammaDxU, with the gradients.
func VanLaarLnGammaDxPropagate[T Float](value, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	return runBinaryPropagate(true, kindDx, value, stdDev, corr, 2)
}

// VanLaarStabilityU is the uncertain form of VanLaarStability.
func VanLaarStabilityU[T Float](a12, a21, x1 Measured[T]) (Uncertain[T], error) {
	return oneU(true, kindStab, a12, a21, x1)
}

// VanLaarStabilityPropagate is the slice form of VanLaarStabilityU, with the gradient.
func VanLaarStabilityPropagate[T Float](value, stdDev []T, corr [][]T) (Propagated[T], error) {
	return onePropagate(true, kindStab, value, stdDev, corr)
}
