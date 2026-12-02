package activity

func binaryInputs[T Float](a, b, x T, van bool) (float64, float64, float64, error) {
	for _, v := range []struct {
		name string
		v    T
	}{{"a12", a}, {"a21", b}} {
		if !isFinite(v.v) {
			return 0, 0, 0, invalid(v.name, "must be finite")
		}
	}
	if van && !((a == 0 && b == 0) || (a > 0 && b > 0) || (a < 0 && b < 0)) {
		return 0, 0, 0, invalid("a21", "parameters must both be zero or nonzero with the same sign")
	}
	if !isFinite(x) {
		return 0, 0, 0, invalid("x1", "must be finite")
	}
	if x < 0 || x > 1 {
		return 0, 0, 0, invalid("x1", "must be between 0 and 1 inclusive")
	}
	return float64(a), float64(b), float64(x), nil
}
func binaryValue[T Float](v float64) (T, error) {
	out := T(v)
	if !isFinite(out) {
		return 0, &NoValueError{Reason: "result is not finite"}
	}
	return out, nil
}
func binaryPair[T Float](a, b float64) ([2]T, error) {
	var out [2]T
	var e error
	out[0], e = binaryValue[T](a)
	if e != nil {
		return out, e
	}
	out[1], e = binaryValue[T](b)
	return out, e
}

// MargulesLnGamma returns dimensionless [(1-x)^2*(a+2*(b-a)*x), x^2*(b+2*(a-b)*(1-x))].
// InvalidInputError names the first nonfinite a12/a21 or x1 outside [0,1]; NoValueError marks overflow.
func MargulesLnGamma[T Float](a12, a21, x1 T) ([2]T, error) {
	a, b, x, e := binaryInputs(a12, a21, x1, false)
	if e != nil {
		return [2]T{}, e
	}
	y := 1 - x
	return binaryPair[T]((y*y)*(a+float64((2*(b-a))*x)), (x*x)*(b+float64((2*(a-b))*y)))
}

// MargulesGibbsExcess returns dimensionless gE/(R*t) = (x*(1-x))*(b*x+a*(1-x)).
// InvalidInputError names the first nonfinite a12/a21 or x1 outside [0,1]; NoValueError marks overflow.
func MargulesGibbsExcess[T Float](a12, a21, x1 T) (T, error) {
	a, b, x, e := binaryInputs(a12, a21, x1, false)
	if e != nil {
		return 0, e
	}
	y := 1 - x
	return binaryValue[T]((x * y) * (float64(b*x) + float64(a*y)))
}

// VanLaarLnGamma returns dimensionless [a*u^2,b*w^2], u=b*(1-x)/d, w=a*x/d, d=a*x+b*(1-x).
// InvalidInputError follows a12,a21,x1 order; parameters must both be zero or share a nonzero sign.
// Both zero gives zero; x1 must be in [0,1]. NoValueError marks nonfinite results or rounding overflow.
func VanLaarLnGamma[T Float](a12, a21, x1 T) ([2]T, error) {
	a, b, x, e := binaryInputs(a12, a21, x1, true)
	if e != nil {
		return [2]T{}, e
	}
	if a == 0 && b == 0 {
		return [2]T{}, nil
	}
	y := 1 - x
	d := float64(a*x) + float64(b*y)
	u, w := (b*y)/d, (a*x)/d
	return binaryPair[T](a*(u*u), b*(w*w))
}

// VanLaarGibbsExcess returns dimensionless gE/(R*t) = ((a*b)*(x*(1-x)))/(a*x+b*(1-x)).
// InvalidInputError follows a12,a21,x1 order; parameters must both be zero or share a nonzero sign.
// Both zero gives zero; x1 must be in [0,1]. NoValueError marks nonfinite results or rounding overflow.
func VanLaarGibbsExcess[T Float](a12, a21, x1 T) (T, error) {
	a, b, x, e := binaryInputs(a12, a21, x1, true)
	if e != nil {
		return 0, e
	}
	if a == 0 && b == 0 {
		return 0, nil
	}
	y := 1 - x
	d := float64(a*x) + float64(b*y)
	return binaryValue[T](((a * b) * (x * y)) / d)
}

// MargulesLnGammaDx returns dimensionless composition derivatives along y=1-x.
// With p=2*(b-a), q=2*(a-b), outputs are (-2*y)*(a+p*x)+y*y*p and (2*x)*(b+q*y)-x*x*q.
// InvalidInputError names the first nonfinite a12/a21 or x1 outside [0,1]; NoValueError marks overflow.
func MargulesLnGammaDx[T Float](a12, a21, x1 T) ([2]T, error) {
	a, b, x, e := binaryInputs(a12, a21, x1, false)
	if e != nil {
		return [2]T{}, e
	}
	y := 1 - x
	p, q := 2*(b-a), 2*(a-b)
	return binaryPair[T](float64((-2*y)*(a+float64(p*x)))+float64((y*y)*p), float64((2*x)*(b+float64(q*y)))-float64((x*x)*q))
}

// MargulesStability returns dimensionless D=1+x1*d(ln gamma_1)/dx1; D<0 indicates the spinodal.
// InvalidInputError follows MargulesLnGammaDx; NoValueError marks nonfinite derivatives or results.
func MargulesStability[T Float](a12, a21, x1 T) (T, error) {
	d, e := MargulesLnGammaDx(float64(a12), float64(a21), float64(x1))
	if e != nil {
		return 0, e
	}
	return binaryValue[T](1 + float64(float64(x1)*d[0]))
}

// VanLaarLnGammaDx returns dimensionless derivatives [2*a*u*du,2*b*w*dw] along y=1-x.
// With d=a*x+b*y, u=b*y/d, w=a*x/d: du=(-b-u*(a-b))/d, dw=(a-w*(a-b))/d.
// InvalidInputError follows VanLaarLnGamma; NoValueError marks nonfinite results or rounding overflow.
func VanLaarLnGammaDx[T Float](a12, a21, x1 T) ([2]T, error) {
	a, b, x, e := binaryInputs(a12, a21, x1, true)
	if e != nil {
		return [2]T{}, e
	}
	if a == 0 && b == 0 {
		return [2]T{}, nil
	}
	y := 1 - x
	d := float64(a*x) + float64(b*y)
	dd := a - b
	u, w := (b*y)/d, (a*x)/d
	du, dw := (-b-float64(u*dd))/d, (a-float64(w*dd))/d
	return binaryPair[T]((2*a)*(u*du), (2*b)*(w*dw))
}

// VanLaarStability returns dimensionless D=1+x1*d(ln gamma_1)/dx1; D<0 indicates the spinodal.
// InvalidInputError follows VanLaarLnGammaDx; NoValueError marks nonfinite derivatives or results.
func VanLaarStability[T Float](a12, a21, x1 T) (T, error) {
	d, e := VanLaarLnGammaDx(float64(a12), float64(a21), float64(x1))
	if e != nil {
		return 0, e
	}
	return binaryValue[T](1 + float64(float64(x1)*d[0]))
}
