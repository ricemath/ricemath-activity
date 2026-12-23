package activity

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a number with its standard deviation. StdDev has the unit of Value; for a
// temperature it is a difference. StdDev 0 is an exact input.
type Measured[T Float] struct{ Value, StdDev T }

// Exact returns a Measured number with StdDev 0.
func Exact[T Float](v T) Measured[T] { return Measured[T]{Value: v} }

// Warning names the input that causes a near_limit warning: the nominal value plus or minus
// 2 standard deviations leaves the range of the input.
type Warning struct{ Input string }

// String returns "near_limit: <input>".
func (w Warning) String() string { return "near_limit: " + w.Input }

// Uncertain is a result with its standard deviation. A near_limit result has a Warning and a
// nil error. An output that is unavailable has NaN in Value and StdDev and the reason in Err.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           *UnavailableError
}

// String shows the value, the standard deviation, the warning or the reason.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate function: the output and the partial derivative
// with respect to each input, in the order of the inputs. Gradient is nil when the output is
// unavailable.
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// Sentinel errors of the uncertain forms, for errors.Is.
var (
	ErrBadStdDev      = errors.New("bad std_dev")
	ErrBadCorrelation = errors.New("bad correlation matrix")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError reports a std_dev that is negative, infinite or NaN. Input is the input name.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Input)
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError reports a correlation matrix that is not symmetric, has a diagonal other
// than 1, has the wrong size or is not positive semidefinite.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError is the reason that an output has no correct std_dev.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

const stdDevRange = "std_dev is not a finite value of the type"

// dual is a value with the partial derivatives with respect to up to six inputs.
type dual struct {
	v float64
	d [6]float64
}

func dvar(v float64, i int) dual {
	x := dual{v: v}
	x.d[i] = 1
	return x
}

func dconst(v float64) dual { return dual{v: v} }

func (a dual) mapped(v, slope float64) dual {
	for i := range a.d {
		a.d[i] *= slope
	}
	a.v = v
	return a
}

func (a dual) sqrt() dual  { r := math.Sqrt(a.v); return a.mapped(r, 0.5/r) }
func (a dual) exp() dual   { r := math.Exp(a.v); return a.mapped(r, r) }
func (a dual) expm1() dual { return a.mapped(math.Expm1(a.v), math.Exp(a.v)) }
func (a dual) log1p() dual { return a.mapped(math.Log1p(a.v), 1/(1+a.v)) }
func (a dual) neg() dual   { return dconst(0).sub(a) }
func (a dual) add(b dual) dual {
	for i := range a.d {
		a.d[i] += b.d[i]
	}
	a.v += b.v
	return a
}

func (a dual) sub(b dual) dual {
	for i := range a.d {
		a.d[i] -= b.d[i]
	}
	a.v -= b.v
	return a
}

func (a dual) mul(b dual) dual {
	var o dual
	for i := range o.d {
		o.d[i] = a.d[i]*b.v + a.v*b.d[i]
	}
	o.v = a.v * b.v
	return o
}

func (a dual) div(b dual) dual {
	q := a.v / b.v
	o := dual{v: q}
	for i := range o.d {
		o.d[i] = (a.d[i] - q*b.d[i]) / b.v
	}
	return o
}

// checkStdDev returns the std_dev as float64 or a BadStdDevError that names the input.
func checkStdDev[T Float](name string, s T) (float64, error) {
	f := toF64(s)
	if math.IsNaN(f) || math.IsInf(f, 0) || f < 0 {
		return 0, &BadStdDevError{Input: name}
	}
	return f, nil
}

func checkStdDevs[T Float](names []string, s []T) ([]float64, error) {
	o := make([]float64, len(s))
	for i := range s {
		v, e := checkStdDev(names[i], s[i])
		if e != nil {
			return nil, e
		}
		o[i] = v
	}
	return o, nil
}

// checkShapes checks that the slices of a Propagate function have one entry per input.
func checkShapes[T Float](n int, value, stdDev []T) error {
	if len(value) != n {
		return invalid("value", fmt.Sprintf("must have %d entries", n))
	}
	if len(stdDev) != n {
		return invalid("std_dev", fmt.Sprintf("must have %d entries", n))
	}
	return nil
}

// toCorrelation converts and checks a correlation matrix; nil is the identity.
func toCorrelation[T Float](n int, r [][]T) ([][]float64, error) {
	if r == nil {
		return nil, nil
	}
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return nil, bad("has the wrong size")
	}
	o := make([][]float64, n)
	for i, row := range r {
		if len(row) != n {
			return nil, bad("has the wrong size")
		}
		o[i] = make([]float64, n)
		for j, x := range row {
			o[i][j] = toF64(x)
		}
	}
	const tol = 1e-12
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if math.IsNaN(o[i][j]) || math.IsInf(o[i][j], 0) {
				return nil, bad("has an entry that is not finite")
			}
			if math.Abs(o[i][j]-o[j][i]) > tol {
				return nil, bad("is not symmetric")
			}
		}
		if math.Abs(o[i][i]-1) > tol {
			return nil, bad("has a diagonal other than 1")
		}
	}
	if err := checkSemidefinite(o, tol); err != nil {
		return nil, err
	}
	return o, nil
}

// stdDevOf is sqrt(sum g_i g_j u_i u_j r_ij); an input with u = 0 adds nothing.
func stdDevOf(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			if u[i] == 0 || u[j] == 0 {
				continue
			}
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			v += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

func unavailable[T Float](reason string) Uncertain[T] {
	nan := T(math.NaN())
	return Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}
}

// finishU applies the U rule: the derivative of an exact input is not used.
func finishU[T Float](plain T, g, u []float64, r [][]float64, w *Warning, reasons []string) Uncertain[T] {
	exact := true
	for _, s := range u {
		exact = exact && s == 0
	}
	if exact {
		return Uncertain[T]{Value: plain}
	}
	for i := range g {
		if u[i] > 0 && (math.IsNaN(g[i]) || math.IsInf(g[i], 0)) {
			return unavailable[T](reasons[i])
		}
	}
	s := T(stdDevOf(g, u, r))
	if !isFinite(s) {
		return unavailable[T](stdDevRange)
	}
	return Uncertain[T]{Value: plain, StdDev: s, Warning: w}
}

// finishPropagate applies the Propagate rule: the full gradient must exist.
func finishPropagate[T Float](plain T, g, u []float64, r [][]float64, w *Warning, reasons []string) Propagated[T] {
	grad := make([]T, len(g))
	for i, x := range g {
		grad[i] = T(x)
		if math.IsNaN(x) || math.IsInf(x, 0) || !isFinite(grad[i]) {
			return Propagated[T]{Output: unavailable[T](reasons[i])}
		}
	}
	s := T(stdDevOf(g, u, r))
	if !isFinite(s) {
		return Propagated[T]{Output: unavailable[T](stdDevRange)}
	}
	return Propagated[T]{Output: Uncertain[T]{Value: plain, StdDev: s, Warning: w}, Gradient: grad}
}

// near returns a near_limit warning when v +/- 2 s leaves [0, hi] (use +Inf for no upper limit). With strictLo the lower limit itself is outside the range. An exact input never warns.
func near(input string, v, s, hi float64, strictLo bool) *Warning {
	below := v-2*s < 0
	if strictLo {
		below = v-2*s <= 0
	}
	above := v+2*s > hi
	if (below || above) && s > 0 {
		return &Warning{Input: input}
	}
	return nil
}

func firstWarning(a, b *Warning) *Warning {
	if a != nil {
		return a
	}
	return b
}

func splitMeasured[T Float](m ...Measured[T]) (v []T, s []T) {
	for _, x := range m {
		v = append(v, x.Value)
		s = append(s, x.StdDev)
	}
	return v, s
}

func toF64s[T Float](v []T) []float64 {
	o := make([]float64, len(v))
	for i, x := range v {
		o[i] = toF64(x)
	}
	return o
}

func single[T Float](u Uncertain[T]) (Uncertain[T], error) {
	if u.Err != nil {
		return u, u.Err
	}
	return u, nil
}

func singleP[T Float](p Propagated[T]) (Propagated[T], error) {
	if p.Output.Err != nil {
		return p, p.Output.Err
	}
	return p, nil
}

// checkSemidefinite runs a Cholesky factorisation with tolerance.
func checkSemidefinite(o [][]float64, tol float64) error {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	n := len(o)
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		dj := o[j][j]
		for k := 0; k < j; k++ {
			dj -= l[j][k] * l[j][k]
		}
		if dj < -tol {
			return bad("is not positive semidefinite")
		}
		piv := 0.0
		if dj > tol {
			piv = math.Sqrt(dj)
		}
		l[j][j] = piv
		for i := j + 1; i < n; i++ {
			s := o[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if piv > 0 {
				l[i][j] = s / piv
			} else if math.Abs(s) > 1e-9 {
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}
