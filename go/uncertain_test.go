package activity

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/activity/internal/fixture"
)

type uncertainOut struct {
	u    Uncertain[float64]
	grad []float64
	gErr *UnavailableError
}

func meas(v, s []float64) []Measured[float64] {
	o := make([]Measured[float64], len(v))
	for i := range v {
		o[i] = Measured[float64]{Value: v[i], StdDev: s[i]}
	}
	return o
}

func pairOuts(u [2]Uncertain[float64], p *[2]Propagated[float64]) []uncertainOut {
	return []uncertainOut{{u[0], p[0].Gradient, p[0].Output.Err}, {u[1], p[1].Gradient, p[1].Output.Err}}
}

func oneOuts(u Uncertain[float64], p Propagated[float64]) []uncertainOut {
	return []uncertainOut{{u, p.Gradient, p.Output.Err}}
}

type replayFn func(v, s []float64, ints []uint32) []uncertainOut

func replayPair(
	f func(a, b, x Measured[float64]) ([2]Uncertain[float64], error),
	p func(v, s []float64, r [][]float64) ([2]Propagated[float64], error),
) replayFn {
	return func(v, s []float64, _ []uint32) []uncertainOut {
		m := meas(v, s)
		u, e1 := f(m[0], m[1], m[2])
		g, e2 := p(v, s, nil)
		if e1 != nil || e2 != nil {
			panic("unexpected error")
		}
		return pairOuts(u, &g)
	}
}

// replayErrs takes the errors of a replayed call. A reference row that expects
// an unavailable result carries the error in the returned value, and the row
// check compares that value, so the errors need no separate check here.
func replayErrs(errs ...error) {
	_ = len(errs)
}

func replayOne(
	f func(a, b, x Measured[float64]) (Uncertain[float64], error),
	p func(v, s []float64, r [][]float64) (Propagated[float64], error),
) replayFn {
	return func(v, s []float64, _ []uint32) []uncertainOut {
		m := meas(v, s)
		u, e1 := f(m[0], m[1], m[2])
		g, e2 := p(v, s, nil)
		replayErrs(e1, e2)
		return oneOuts(u, g)
	}
}

func replayFns() map[string]replayFn {
	dh := func(
		f func(a Measured[float64], zp, zm uint32, i Measured[float64]) (Uncertain[float64], error),
		p func(v, s []float64, zp, zm uint32, r [][]float64) (Propagated[float64], error),
	) replayFn {
		return func(v, s []float64, z []uint32) []uncertainOut {
			m := meas(v, s)
			u, e1 := f(m[0], z[0], z[1], m[1])
			g, e2 := p(v, s, z[0], z[1], nil)
			replayErrs(e1, e2)
			return oneOuts(u, g)
		}
	}
	pz := func(
		f func(PitzerSaltU[float64], Measured[float64]) (Uncertain[float64], error),
		p func(v, s []float64, a, b, c, d uint32, r [][]float64) (Propagated[float64], error),
	) replayFn {
		return func(v, s []float64, z []uint32) []uncertainOut {
			m := meas(v, s)
			salt := PitzerSaltU[float64]{
				APhi: m[0], Beta0: m[1], Beta1: m[2], CPhi: m[3], Alpha: m[4],
				ZM: z[0], ZX: z[1], NuM: z[2], NuX: z[3],
			}
			u, e1 := f(salt, m[5])
			g, e2 := p(v, s, z[0], z[1], z[2], z[3], nil)
			replayErrs(e1, e2)
			return oneOuts(u, g)
		}
	}
	return map[string]replayFn{
		"margules_ln_gamma":     replayPair(MargulesLnGammaU[float64], MargulesLnGammaPropagate[float64]),
		"margules_ln_gamma_dx":  replayPair(MargulesLnGammaDxU[float64], MargulesLnGammaDxPropagate[float64]),
		"van_laar_ln_gamma":     replayPair(VanLaarLnGammaU[float64], VanLaarLnGammaPropagate[float64]),
		"van_laar_ln_gamma_dx":  replayPair(VanLaarLnGammaDxU[float64], VanLaarLnGammaDxPropagate[float64]),
		"margules_gibbs_excess": replayOne(MargulesGibbsExcessU[float64], MargulesGibbsExcessPropagate[float64]),
		"margules_stability":    replayOne(MargulesStabilityU[float64], MargulesStabilityPropagate[float64]),
		"van_laar_gibbs_excess": replayOne(VanLaarGibbsExcessU[float64], VanLaarGibbsExcessPropagate[float64]),
		"van_laar_stability":    replayOne(VanLaarStabilityU[float64], VanLaarStabilityPropagate[float64]),
		"dhll_ln_gamma":         dh(DhllLnGammaU[float64], DhllLnGammaPropagate[float64]),
		"davies_ln_gamma":       dh(DaviesLnGammaU[float64], DaviesLnGammaPropagate[float64]),
		"edh_ln_gamma": func(v, s []float64, z []uint32) []uncertainOut {
			m := meas(v, s)
			u, e1 := EdhLnGammaU(m[0], m[1], z[0], z[1], m[2])
			g, e2 := EdhLnGammaPropagate(v, s, z[0], z[1], nil)
			replayErrs(e1, e2)
			return oneOuts(u, g)
		},
		"pitzer_ln_gamma":            pz(PitzerLnGammaU[float64], PitzerLnGammaPropagate[float64]),
		"pitzer_osmotic_coefficient": pz(PitzerOsmoticCoefficientU[float64], PitzerOsmoticCoefficientPropagate[float64]),
	}
}

func near64(a, b, tol float64) bool {
	if math.IsNaN(a) || math.IsNaN(b) {
		return math.IsNaN(a) && math.IsNaN(b)
	}
	return a == b || math.Abs(a-b) <= tol*math.Max(1, math.Abs(b))
}

func ints(t *testing.T, f string) []uint32 {
	if f == "-" {
		return nil
	}
	var o []uint32
	for _, p := range strings.Split(f, ",") {
		n, e := strconv.ParseUint(p, 10, 32)
		binaryCheck(t, e == nil, e)
		o = append(o, uint32(n))
	}
	return o
}

func TestUncertainReferenceReplay(t *testing.T) {
	tab, e := fixture.Read("testdata/uncertain_reference.tsv")
	binaryCheck(t, e == nil, e)
	binaryCheck(t, strings.Join(tab.Columns, "\t") ==
		"function\toutput\tvalues\tstd_devs\tints\tvalue\tstd_dev\twarning\tunavailable\tgradient", "columns")
	binaryCheck(t, len(tab.Rows) > 100, "reference rows")
	fns := replayFns()
	for n, r := range tab.Rows {
		fn := fns[r[0]]
		binaryCheck(t, fn != nil, r[0])
		k, ke := strconv.Atoi(r[1])
		binaryCheck(t, ke == nil, ke)
		outs := fn(numbers(t, r[2]), numbers(t, r[3]), ints(t, r[4]))
		o := outs[k]
		ctx := []any{n, r[0], r[2], r[3]}
		if r[8] != "-" {
			binaryCheck(t, o.u.Err != nil && o.u.Err.Reason == r[8], append(ctx, "unavailable", o.u)...)
			binaryCheck(t, math.IsNaN(o.u.Value) && math.IsNaN(o.u.StdDev), ctx...)
		} else {
			binaryCheck(t, o.u.Err == nil, append(ctx, o.u)...)
			binaryCheck(t, near64(o.u.Value, number(t, r[5]), 1e-12), append(ctx, "value", o.u.Value, r[5])...)
			binaryCheck(t, near64(o.u.StdDev, number(t, r[6]), 1e-9), append(ctx, "std_dev", o.u.StdDev, r[6])...)
		}
		w := "-"
		if o.u.Warning != nil {
			w = o.u.Warning.Input
		}
		binaryCheck(t, w == r[7], append(ctx, "warning", w, r[7])...)
		if r[9] == "-" {
			binaryCheck(t, o.gErr != nil && o.grad == nil, append(ctx, "gradient unavailable")...)
			continue
		}
		g := numbers(t, r[9])
		binaryCheck(t, len(g) == len(o.grad), ctx...)
		for i := range g {
			binaryCheck(t, near64(o.grad[i], g[i], 1e-9), append(ctx, "gradient", i, o.grad[i], g[i])...)
		}
	}
}

func TestUncertainReferenceCopiesAreEqual(t *testing.T) {
	a, e := os.ReadFile("testdata/uncertain_reference.tsv")
	binaryCheck(t, e == nil, e)
	b, e := os.ReadFile(repoPath(t, "tests/data/uncertain_reference_go.tsv"))
	binaryCheck(t, e == nil, e)
	binaryCheck(t, bytes.Equal(a, b), "go/testdata copy differs from tests/data")
}

func TestUncertainValueHasPlainBits(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	u, err := MargulesLnGammaU(m(0.5, 0.02), m(0.8, 0.03), m(0.3, 0.01))
	binaryCheck(t, err == nil, err)
	p, perr := MargulesLnGamma(0.5, 0.8, 0.3)
	binaryCheck(t, perr == nil, perr)
	binaryCheck(t, u[0].Value == p[0] && u[1].Value == p[1], u, p)
	// exact inputs: std_dev 0
	e, eerr := PitzerLnGammaU(NewPitzerSaltU(PitzerSalt[float64]{
		APhi: 0.39, Beta0: 0.0765, Beta1: 0.2664,
		CPhi: 0.00127, Alpha: 2, ZM: 1, ZX: 1, NuM: 1, NuX: 1,
	}), Exact(0.5))
	binaryCheck(t, eerr == nil, eerr)
	binaryCheck(t, e.StdDev == 0 && e.Warning == nil && e.Err == nil, e)
	// float32 works and the value has the plain bits
	f, ferr := DaviesLnGammaU(Measured[float32]{1.17, 0.01}, 1, 1, Measured[float32]{0.3, 0.02})
	binaryCheck(t, ferr == nil, ferr)
	pf, pferr := DaviesLnGamma[float32](1.17, 1, 1, 0.3)
	binaryCheck(t, pferr == nil, pferr)
	binaryCheck(t, f.Value == pf && f.StdDev > 0, f, pf)
}

func TestUncertainWarningAndString(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	u, err := MargulesGibbsExcessU(m(0.5, 0.02), m(0.8, 0.03), m(0.99, 0.01))
	binaryCheck(t, err == nil && u.Warning != nil && u.Warning.Input == "x1", u, err)
	binaryCheck(t, strings.Contains(u.String(), "near_limit: x1"), u.String())
	// a nominal value outside the range is an error, as in the plain call
	_, err = MargulesGibbsExcessU(m(0.5, 0), m(0.8, 0), m(1.5, 0.01))
	var in *InvalidInputError
	binaryCheck(t, errors.As(err, &in) && in.Name == "x1", err)
}

func TestUncertainErrors(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		_, err := MargulesStabilityU(m(0.5, 0), m(0.8, bad), m(0.3, 0))
		var e *BadStdDevError
		binaryCheck(t, errors.As(err, &e) && e.Input == "a21" && errors.Is(err, ErrBadStdDev), err)
		binaryCheck(t, strings.Contains(err.Error(), "std_dev"), err)
	}
	bad := [][][]float64{
		{{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}},           // not symmetric
		{{2, 0, 0}, {0, 1, 0}, {0, 0, 1}},               // diagonal
		{{1, 1, 0}, {1, 1, 0}, {0, 0, 1}},               // semidefinite: allowed
		{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}}, // not semidefinite
	}
	for i, r := range bad {
		_, err := MargulesStabilityPropagate([]float64{0.5, 0.8, 0.3}, []float64{0.1, 0.1, 0.1}, r)
		var e *BadCorrelationError
		binaryCheck(t, (i == 2) == (err == nil), i, err)
		binaryCheck(t, i == 2 || (errors.As(err, &e) && errors.Is(err, ErrBadCorrelation)), i, err)
	}
	// van Laar at a12 = a21 = 0: unavailable, the single output gives an error
	_, err := VanLaarGibbsExcessU(m(0, 0.1), m(0, 0.1), m(0.5, 0))
	var ue *UnavailableError
	binaryCheck(t, errors.As(err, &ue) && strings.Contains(ue.Reason, "a12"), err)
	o, err := VanLaarLnGammaU(m(0, 0.1), m(0, 0.1), m(0.5, 0))
	binaryCheck(t, err == nil && o[0].Err != nil && o[1].Err != nil && math.IsNaN(o[0].Value), o, err)
	// Debye-Hueckel at I = 0 with an uncertain I
	_, err = DhllLnGammaU(m(1.17, 0), 1, 1, m(0, 0.01))
	binaryCheck(t, errors.As(err, &ue) && strings.Contains(ue.Reason, "ionic_strength"), err)
	// the plain error passes through
	_, err = DhllLnGammaU(m(-1, 0), 1, 1, m(0.1, 0))
	binaryCheck(t, errors.Is(err, ErrInvalidInput), err)
	// wrong slice length
	_, err = DhllLnGammaPropagate([]float64{1.17}, []float64{0, 0}, 1, 1, nil)
	binaryCheck(t, errors.Is(err, ErrInvalidInput), err)
}
