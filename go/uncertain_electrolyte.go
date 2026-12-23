package activity

import "math"

type debyeKind int

const (
	kindDhll debyeKind = iota
	kindEdh
	kindDavies
)

var (
	debyeReasons2 = []string{
		"no finite slope with respect to a",
		"no finite slope with respect to ionic_strength",
	}
	debyeReasons3 = []string{
		"no finite slope with respect to a",
		"no finite slope with respect to ba",
		"no finite slope with respect to ionic_strength",
	}
	debyeNames2   = []string{"a", "ionic_strength"}
	debyeNames3   = []string{"a", "ba", "ionic_strength"}
	pitzerReasons = []string{
		"no finite slope with respect to a_phi",
		"no finite slope with respect to beta0",
		"no finite slope with respect to beta1",
		"no finite slope with respect to c_phi",
		"no finite slope with respect to alpha",
		"no finite slope with respect to molality",
	}
	pitzerNames = []string{"a_phi", "beta0", "beta1", "c_phi", "alpha", "molality"}
)

func debyeDual(k debyeKind, zz float64, a, ba, i dual) dual {
	one, z := dconst(1), dconst(zz)
	root := i.sqrt()
	switch k {
	case kindDhll:
		return a.neg().mul(z).mul(root)
	case kindEdh:
		return a.neg().mul(z).mul(root.div(one.add(ba.mul(root))))
	case kindDavies:
	}
	return a.neg().mul(z).mul(root.div(one.add(root)).sub(dconst(0.3).mul(i)))
}

// debyeEval gives the plain value, the gradient and the warning; v is (a, I) or (a, ba, I).
func debyeEval[T Float](k debyeKind, v []T, zPlus, zMinus uint32, s []float64) (plain T, g []float64, w *Warning, err error) {
	n := len(v)
	last := n - 1
	switch k {
	case kindDhll:
		plain, err = DhllLnGamma(v[0], zPlus, zMinus, v[last])
	case kindDavies:
		plain, err = DaviesLnGamma(v[0], zPlus, zMinus, v[last])
	case kindEdh:
		plain, err = EdhLnGamma(v[0], v[1], zPlus, zMinus, v[last])
	}
	if err != nil {
		return 0, nil, nil, err
	}
	x := toF64s(v)
	zz := float64(zPlus) * float64(zMinus)
	g = make([]float64, n)
	if x[last] == 0 {
		// The slope in the ionic strength is infinite; the other slopes are 0.
		g[last] = math.NaN()
	} else {
		ba := dconst(0)
		if n == 3 {
			ba = dvar(x[1], 1)
		}
		d := debyeDual(k, zz, dvar(x[0], 0), ba, dvar(x[last], last))
		g = d.d[:n]
	}
	w = near("a", x[0], s[0], math.Inf(1), true)
	if n == 3 {
		w = firstWarning(w, near("ba", x[1], s[1], math.Inf(1), false))
	}
	w = firstWarning(w, near("ionic_strength", x[last], s[last], math.Inf(1), false))
	return plain, g, w, nil
}

func debyeU[T Float](k debyeKind, zPlus, zMinus uint32, m ...Measured[T]) (Uncertain[T], error) {
	names, reasons := debyeNames2, debyeReasons2
	if len(m) == 3 {
		names, reasons = debyeNames3, debyeReasons3
	}
	v, sd := splitMeasured(m...)
	s, err := checkStdDevs(names, sd)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, g, w, err := debyeEval(k, v, zPlus, zMinus, s)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return single(finishU(p, g, s, nil, w, reasons))
}

func debyePropagate[T Float](k debyeKind, n int, value, stdDev []T, zPlus, zMinus uint32, corr [][]T) (Propagated[T], error) {
	names, reasons := debyeNames2, debyeReasons2
	if n == 3 {
		names, reasons = debyeNames3, debyeReasons3
	}
	if err := checkShapes(n, value, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	s, err := checkStdDevs(names, stdDev)
	if err != nil {
		return Propagated[T]{}, err
	}
	r, err := toCorrelation(n, corr)
	if err != nil {
		return Propagated[T]{}, err
	}
	p, g, w, err := debyeEval(k, value, zPlus, zMinus, s)
	if err != nil {
		return Propagated[T]{}, err
	}
	return singleP(finishPropagate(p, g, s, r, w, reasons))
}

// DhllLnGammaU is the uncertain form of DhllLnGamma. The charges are exact integers. At I = 0
// with a std_dev above 0 the slope is infinite and the output is unavailable.
func DhllLnGammaU[T Float](a Measured[T], zPlus, zMinus uint32, i Measured[T]) (Uncertain[T], error) {
	return debyeU(kindDhll, zPlus, zMinus, a, i)
}

// DhllLnGammaPropagate takes (a, ionic_strength) as slices and an optional correlation matrix.
func DhllLnGammaPropagate[T Float](value, stdDev []T, zPlus, zMinus uint32, corr [][]T) (Propagated[T], error) {
	return debyePropagate(kindDhll, 2, value, stdDev, zPlus, zMinus, corr)
}

// DaviesLnGammaU is the uncertain form of DaviesLnGamma.
func DaviesLnGammaU[T Float](a Measured[T], zPlus, zMinus uint32, i Measured[T]) (Uncertain[T], error) {
	return debyeU(kindDavies, zPlus, zMinus, a, i)
}

// DaviesLnGammaPropagate takes (a, ionic_strength) as slices and an optional correlation matrix.
func DaviesLnGammaPropagate[T Float](value, stdDev []T, zPlus, zMinus uint32, corr [][]T) (Propagated[T], error) {
	return debyePropagate(kindDavies, 2, value, stdDev, zPlus, zMinus, corr)
}

// EdhLnGammaU is the uncertain form of EdhLnGamma; the real inputs are a, ba and I.
func EdhLnGammaU[T Float](a, ba Measured[T], zPlus, zMinus uint32, i Measured[T]) (Uncertain[T], error) {
	return debyeU(kindEdh, zPlus, zMinus, a, ba, i)
}

// EdhLnGammaPropagate takes (a, ba, ionic_strength) as slices and an optional correlation matrix.
func EdhLnGammaPropagate[T Float](value, stdDev []T, zPlus, zMinus uint32, corr [][]T) (Propagated[T], error) {
	return debyePropagate(kindEdh, 3, value, stdDev, zPlus, zMinus, corr)
}

// PitzerSaltU is a PitzerSalt where each real parameter is a Measured number.
type PitzerSaltU[T Float] struct {
	APhi, Beta0, Beta1, CPhi, Alpha Measured[T]
	ZM, ZX, NuM, NuX                uint32
}

// NewPitzerSaltU returns the parameters of a plain salt, each with std_dev 0. Replace a field by
// a Measured number to add an uncertainty.
func NewPitzerSaltU[T Float](s PitzerSalt[T]) PitzerSaltU[T] {
	return PitzerSaltU[T]{
		APhi: Exact(s.APhi), Beta0: Exact(s.Beta0), Beta1: Exact(s.Beta1), CPhi: Exact(s.CPhi),
		Alpha: Exact(s.Alpha), ZM: s.ZM, ZX: s.ZX, NuM: s.NuM, NuX: s.NuX,
	}
}

func pitzerDual(x []float64, zm, zx, num, nux float64) [2]dual {
	v := func(i int) dual { return dvar(x[i], i) }
	c := dconst
	aPhi, beta0, beta1, cPhi, alpha, m := v(0), v(1), v(2), v(3), v(4), v(5)
	root := c(0.5).mul(m).mul(c(num*zm*zm + nux*zx*zx)).sqrt()
	zz, pairs, nu := zm*zx, num*nux, num+nux
	second := m.mul(c(2 * pairs / nu))
	third := m.mul(m).mul(c(2 * pairs * math.Sqrt(pairs) / nu))
	xx := alpha.mul(root)
	dh := root.div(c(1).add(c(pitzerB).mul(root)))
	f := aPhi.neg().mul(dh.add(c(2 / pitzerB).mul(c(pitzerB).mul(root).log1p())))
	h := xx.neg().expm1().neg().sub(xx.sub(c(0.5).mul(xx).mul(xx)).mul(xx.neg().exp())).div(xx.mul(xx))
	lnGamma := c(zz).mul(f).add(second.mul(c(2).mul(beta0).add(c(2).mul(beta1).mul(h)))).add(third.mul(c(1.5).mul(cPhi)))
	phi := c(1).add(c(zz).mul(aPhi.neg().mul(dh))).add(second.mul(beta0.add(beta1.mul(xx.neg().exp())))).add(third.mul(cPhi))
	return [2]dual{lnGamma, phi}
}

func pitzerEval[T Float](salt PitzerSalt[T], molality T, which int, s []float64) (plain T, g []float64, w *Warning, err error) {
	if which == 0 {
		plain, err = PitzerLnGamma(salt, molality)
	} else {
		plain, err = PitzerOsmoticCoefficient(salt, molality)
	}
	if err != nil {
		return 0, nil, nil, err
	}
	x := []float64{toF64(salt.APhi), toF64(salt.Beta0), toF64(salt.Beta1), toF64(salt.CPhi), toF64(salt.Alpha), toF64(molality)}
	if x[5] == 0 {
		// Both outputs are constant in the parameters at molality 0; the slope in molality is infinite.
		g = []float64{0, 0, 0, 0, 0, math.NaN()}
	} else {
		d := pitzerDual(x, float64(salt.ZM), float64(salt.ZX), float64(salt.NuM), float64(salt.NuX))[which]
		g = d.d[:6]
	}
	inf := math.Inf(1)
	w = firstWarning(w, near("a_phi", x[0], s[0], inf, true))
	w = firstWarning(w, near("alpha", x[4], s[4], inf, true))
	w = firstWarning(w, near("molality", x[5], s[5], inf, false))
	return plain, g, w, nil
}

func pitzerU[T Float](salt PitzerSaltU[T], molality Measured[T], which int) (Uncertain[T], error) {
	v, sd := splitMeasured(salt.APhi, salt.Beta0, salt.Beta1, salt.CPhi, salt.Alpha, molality)
	s, err := checkStdDevs(pitzerNames, sd)
	if err != nil {
		return Uncertain[T]{}, err
	}
	plain := PitzerSalt[T]{
		APhi: v[0], Beta0: v[1], Beta1: v[2], CPhi: v[3], Alpha: v[4],
		ZM: salt.ZM, ZX: salt.ZX, NuM: salt.NuM, NuX: salt.NuX,
	}
	p, g, w, err := pitzerEval(plain, v[5], which, s)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return single(finishU(p, g, s, nil, w, pitzerReasons))
}

func pitzerPropagate[T Float](value, stdDev []T, zM, zX, nuM, nuX uint32, corr [][]T, which int) (Propagated[T], error) {
	if err := checkShapes(6, value, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	s, err := checkStdDevs(pitzerNames, stdDev)
	if err != nil {
		return Propagated[T]{}, err
	}
	r, err := toCorrelation(6, corr)
	if err != nil {
		return Propagated[T]{}, err
	}
	salt := PitzerSalt[T]{
		APhi: value[0], Beta0: value[1], Beta1: value[2], CPhi: value[3], Alpha: value[4],
		ZM: zM, ZX: zX, NuM: nuM, NuX: nuX,
	}
	p, g, w, err := pitzerEval(salt, value[5], which, s)
	if err != nil {
		return Propagated[T]{}, err
	}
	return singleP(finishPropagate(p, g, s, r, w, pitzerReasons))
}

// PitzerLnGammaU is the uncertain form of PitzerLnGamma. Charges and counts are exact integers.
func PitzerLnGammaU[T Float](salt PitzerSaltU[T], molality Measured[T]) (Uncertain[T], error) {
	return pitzerU(salt, molality, 0)
}

// PitzerLnGammaPropagate takes (a_phi, beta0, beta1, c_phi, alpha, molality) as slices.
func PitzerLnGammaPropagate[T Float](value, stdDev []T, zM, zX, nuM, nuX uint32, corr [][]T) (Propagated[T], error) {
	return pitzerPropagate(value, stdDev, zM, zX, nuM, nuX, corr, 0)
}

// PitzerOsmoticCoefficientU is the uncertain form of PitzerOsmoticCoefficient.
func PitzerOsmoticCoefficientU[T Float](salt PitzerSaltU[T], molality Measured[T]) (Uncertain[T], error) {
	return pitzerU(salt, molality, 1)
}

// PitzerOsmoticCoefficientPropagate is the slice form of PitzerOsmoticCoefficientU.
func PitzerOsmoticCoefficientPropagate[T Float](value, stdDev []T, zM, zX, nuM, nuX uint32, corr [][]T) (Propagated[T], error) {
	return pitzerPropagate(value, stdDev, zM, zX, nuM, nuX, corr, 1)
}
