package activity

import "math"

// pitzerB is the Pitzer constant b, in (kg/mol)^(1/2).
const pitzerB = 1.2

// PitzerSalt holds the Pitzer parameters of one salt M_(NuM) X_(NuX). APhi and
// Alpha are in (kg/mol)^(1/2), Beta0 and Beta1 in kg/mol and CPhi in
// (kg/mol)^2. APhi and Alpha are positive, the other parameters are finite,
// charges ZM, ZX and ion counts NuM, NuX are at least 1, and NuM*ZM = NuX*ZX.
// There is no beta2 term.
type PitzerSalt[T Float] struct {
	APhi, Beta0, Beta1, CPhi, Alpha T
	ZM, ZX, NuM, NuX                uint32
}

type check struct {
	name  string
	value float64
}

func positiveAll(checks ...check) error {
	for _, c := range checks {
		if !isFinite(c.value) || c.value <= 0 {
			return invalid(c.name, "must be finite and greater than 0")
		}
	}
	return nil
}

func nonNegative(name string, v float64) error {
	if !isFinite(v) || v < 0 {
		return invalid(name, "must be finite and at least 0")
	}
	return nil
}

// debye checks the inputs of a Debye-Hueckel form and returns a, z+ z- and I.
func debye[T Float](a T, zPlus, zMinus uint32, i T) (a64, zz, i64 float64, err error) {
	a64, i64 = toF64(a), toF64(i)
	err = positiveAll(check{"a", a64}, check{"z_plus", float64(zPlus)}, check{"z_minus", float64(zMinus)})
	if err != nil {
		return 0, 0, 0, err
	}
	err = nonNegative("ionic_strength", i64)
	if err != nil {
		return 0, 0, 0, err
	}
	return a64, float64(zPlus) * float64(zMinus), i64, nil
}

// DhllLnGamma returns ln gamma by the Debye-Hueckel limiting law,
// -a z+ z- sqrt(I), for very dilute solutions. a > 0 is in (kg/mol)^(1/2), the
// charge magnitudes are at least 1 and I >= 0 is in mol/kg. InvalidInputError
// marks an input outside the range; NoValueError marks a nonfinite result.
func DhllLnGamma[T Float](a T, zPlus, zMinus uint32, i T) (T, error) {
	a64, zz, i64, err := debye(a, zPlus, zMinus, i)
	if err != nil {
		return 0, err
	}
	return binaryValue[T](float64(-a64*zz) * math.Sqrt(i64))
}

// EdhLnGamma returns ln gamma by extended Debye-Hueckel,
// -a z+ z- sqrt(I) / (1 + ba sqrt(I)), for dilute solutions. ba >= 0 is in
// (kg/mol)^(1/2). The other inputs and the errors are as in DhllLnGamma.
func EdhLnGamma[T Float](a, ba T, zPlus, zMinus uint32, i T) (T, error) {
	a64, zz, i64, err := debye(a, zPlus, zMinus, i)
	if err != nil {
		return 0, err
	}
	ba64 := toF64(ba)
	err = nonNegative("ba", ba64)
	if err != nil {
		return 0, err
	}
	root := math.Sqrt(i64)
	return binaryValue[T](float64(-a64*zz) * (root / (1 + float64(ba64*root))))
}

// DaviesLnGamma returns ln gamma by the Davies equation,
// -a z+ z- (sqrt(I) / (1 + sqrt(I)) - 0.3 I), up to about I = 0.5 mol/kg. The
// inputs and the errors are as in DhllLnGamma.
func DaviesLnGamma[T Float](a T, zPlus, zMinus uint32, i T) (T, error) {
	a64, zz, i64, err := debye(a, zPlus, zMinus, i)
	if err != nil {
		return 0, err
	}
	root := math.Sqrt(i64)
	return binaryValue[T](float64(-a64*zz) * (root/(1+root) - float64(0.3*i64)))
}

func pitzerInputs[T Float](salt PitzerSalt[T], molality float64) error {
	if err := positiveAll(check{"a_phi", toF64(salt.APhi)}); err != nil {
		return err
	}
	for _, c := range []check{{"beta0", toF64(salt.Beta0)}, {"beta1", toF64(salt.Beta1)}, {"c_phi", toF64(salt.CPhi)}} {
		if !isFinite(c.value) {
			return invalid(c.name, "must be finite")
		}
	}
	if err := positiveAll(check{"alpha", toF64(salt.Alpha)}, check{"z_m", float64(salt.ZM)},
		check{"z_x", float64(salt.ZX)}, check{"nu_m", float64(salt.NuM)}, check{"nu_x", float64(salt.NuX)}); err != nil {
		return err
	}
	if uint64(salt.NuM)*uint64(salt.ZM) != uint64(salt.NuX)*uint64(salt.ZX) {
		return invalid("nu_x", "the salt must be neutral: nu_m z_m = nu_x z_x")
	}
	return nonNegative("molality", molality)
}

// pitzer checks the inputs and returns ln gamma and the osmotic coefficient.
func pitzer[T Float](salt PitzerSalt[T], molality T) (lnGamma, phi float64, err error) {
	m := toF64(molality)
	err = pitzerInputs(salt, m)
	if err != nil {
		return 0, 0, err
	}
	if m == 0 {
		return 0, 1, nil
	}
	aPhi, beta0, beta1 := toF64(salt.APhi), toF64(salt.Beta0), toF64(salt.Beta1)
	cPhi, alpha := toF64(salt.CPhi), toF64(salt.Alpha)
	zm, zx := float64(salt.ZM), float64(salt.ZX)
	num, nux := float64(salt.NuM), float64(salt.NuX)
	charges := float64(float64(num*zm)*zm) + float64(float64(nux*zx)*zx)
	root := math.Sqrt(float64(float64(0.5*m) * charges))
	zz, pairs, nu := zm*zx, num*nux, num+nux
	second := m * (2 * pairs / nu)
	third := float64(m*m) * (float64(float64(2*pairs)*math.Sqrt(pairs)) / nu)
	x := alpha * root
	dh := root / (1 + float64(pitzerB*root))
	f := -aPhi * (dh + float64((2/pitzerB)*math.Log1p(float64(pitzerB*root))))
	// h = (1 - (1 + x - x^2 / 2) exp(-x)) / x^2, written to limit cancellation at small x
	h := (-math.Expm1(-x) - float64((x-float64(float64(0.5*x)*x))*math.Exp(-x))) / float64(x*x)
	virial := float64(2*beta0) + float64(float64(2*beta1)*h)
	lnGamma = float64(zz*f) + float64(second*virial) + float64(third*float64(1.5*cPhi))
	phi = 1 + float64(zz*float64(-aPhi*dh)) + float64(second*(beta0+float64(beta1*math.Exp(-x)))) +
		float64(third*cPhi)
	return lnGamma, phi, nil
}

// PitzerLnGamma returns ln of the mean molal activity coefficient of one salt
// by the Pitzer equation (b = 1.2), for molality >= 0 in mol/kg. See PitzerSalt
// for the parameter range. InvalidInputError marks an input outside the range;
// NoValueError marks a nonfinite result.
func PitzerLnGamma[T Float](salt PitzerSalt[T], molality T) (T, error) {
	lnGamma, _, err := pitzer(salt, molality)
	if err != nil {
		return 0, err
	}
	return binaryValue[T](lnGamma)
}

// PitzerOsmoticCoefficient returns the osmotic coefficient of the solution of
// one salt by the Pitzer equation; it is 1 at zero molality. The inputs and the
// errors are as in PitzerLnGamma.
func PitzerOsmoticCoefficient[T Float](salt PitzerSalt[T], molality T) (T, error) {
	_, phi, err := pitzer(salt, molality)
	if err != nil {
		return 0, err
	}
	return binaryValue[T](phi)
}
