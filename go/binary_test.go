package activity

import (
	"math"
	"testing"
)

func binaryCalls[T Float]() map[string]func(T, T, T) ([]T, error) {
	return map[string]func(T, T, T) ([]T, error){
		"margules_ln_gamma": pairCall(MargulesLnGamma[T]), "margules_gibbs_excess": scalarCall(MargulesGibbsExcess[T]),
		"van_laar_ln_gamma": pairCall(VanLaarLnGamma[T]), "van_laar_gibbs_excess": scalarCall(VanLaarGibbsExcess[T]),
		"margules_ln_gamma_dx": pairCall(MargulesLnGammaDx[T]), "margules_stability": scalarCall(MargulesStability[T]),
		"van_laar_ln_gamma_dx": pairCall(VanLaarLnGammaDx[T]), "van_laar_stability": scalarCall(VanLaarStability[T]),
	}
}

// Given generated O/S rows, when both types replay, then every bound and error holds.
func TestReplayBinary(t *testing.T) { replayBinary[float64](t); replayBinary[float32](t) }
func replayBinary[T Float](t *testing.T) {
	for key, call := range binaryCalls[T]() {
		file, count, errors := fileOf[T](), 0, 0
		switch key {
		case "margules_ln_gamma":
			count, errors = 93, 5
		case "margules_gibbs_excess":
			count, errors = 49, 5
		case "van_laar_ln_gamma":
			count, errors = 88, 8
		case "van_laar_gibbs_excess":
			count, errors = 48, 8
		case "margules_ln_gamma_dx", "margules_stability":
			file, count, errors = "../data/binary_dx"+file[len("values"):], 45, 7
		default:
			file, count, errors = "../data/binary_dx"+file[len("values"):], 45, 10
		}
		r := replay[T](t, file, key, func(c replayCase, _ T, x []T) ([]T, error) { return call(T(c["a12"][0]), T(c["a21"][0]), x[0]) })
		t.Logf("%s %s: %+v", file, key, r)
		if r.Rows != count || r.ErrorRows != errors {
			t.Errorf("%s: counts %+v want %d/%d", key, r, count, errors)
		}
	}
}

// Given valid parameters, when models run, then dilution, Gibbs mean and symmetry hold.
func TestMargulesLnGammaProperties(t *testing.T) {
	for _, model := range [][2]string{{"margules_ln_gamma", "margules_gibbs_excess"}, {"van_laar_ln_gamma", "van_laar_gibbs_excess"}} {
		calls := binaryCalls[float64]()
		for _, ab := range [][2]float64{{0.8, 1.7}, {-0.4, -1.2}, {0, 0}} {
			a, b := ab[0], ab[1]
			l, e := calls[model[0]](a, b, 0)
			r, f := calls[model[0]](a, b, 1)
			if e != nil || f != nil || math.Abs(l[0]-a) > 1e-15 || math.Abs(r[1]-b) > 1e-15 {
				t.Fatal("dilution", l, r, e, f)
			}
			for _, x := range []float64{0, 1e-30, 0.1, 0.5, 0.9, 1} {
				g, e := calls[model[0]](a, b, x)
				h, f := calls[model[1]](a, b, x)
				if e != nil || f != nil || math.Abs(x*g[0]+float64((1-x)*g[1])-h[0]) > 1e-15 {
					t.Fatal("Gibbs mean", g, h, e, f)
				}
			}
		}
	}
	for _, a := range []float64{-1.2, 0, 0.8} {
		for _, x := range []float64{0, 0.1, 0.5, 0.9, 1} {
			l, e := MargulesLnGamma(a, a, x)
			r, f := MargulesLnGamma(a, a, 1-x)
			if e != nil || f != nil || math.Abs(l[0]-r[1]) > 1e-15 {
				t.Fatal("symmetry", l, r)
			}
		}
	}
}

// Given invalid inputs, when any function runs, then the first argument error wins.
func TestMargulesLnGammaInputOrder(t *testing.T) {
	for key, call := range binaryCalls[float64]() {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, e := call(bad, bad, bad)
			checkParameterError(t, e, "a12")
			_, e = call(1, bad, bad)
			checkParameterError(t, e, "a21")
			_, e = call(1, 2, bad)
			checkParameterError(t, e, "x1")
		}
		for _, bad := range []float64{-0.1, 1.1} {
			_, e := call(1, 2, bad)
			checkParameterError(t, e, "x1")
		}
		if key[:3] == "van" {
			for _, ab := range [][2]float64{{0, 1}, {1, 0}, {1, -1}, {-1, 1}} {
				_, e := call(ab[0], ab[1], math.NaN())
				checkParameterError(t, e, "a21")
			}
		}
	}
}

// Given f32 inputs, when all functions run, then outputs round f64 exactly once.
func TestVanLaarStabilityRounded(t *testing.T) {
	small, wide := binaryCalls[float32](), binaryCalls[float64]()
	for key, call := range small {
		for _, ab := range [][2]float32{{0.8, 1.7}, {-0.4, -1.2}, {0, 0}} {
			for _, x := range []float32{0, 1e-30, 0.1, 0.3, 0.5, 0.7, 0.9, 1} {
				s, e := call(ab[0], ab[1], x)
				w, f := wide[key](float64(ab[0]), float64(ab[1]), float64(x))
				if e != nil || f != nil {
					t.Fatal(key, e, f)
				}
				for i := range s {
					if math.Float32bits(s[i]) != math.Float32bits(float32(w[i])) {
						t.Fatal(key, s, w)
					}
				}
			}
		}
	}
}

// Given derivative cases, when differentiated, then Gibbs-Duhem and spinodal limits hold.
func TestMargulesStabilityOracleProperties(t *testing.T) {
	cs := cases(t)
	for id := 501; id <= 505; id++ {
		a, b := cs[id]["a12"][0], cs[id]["a21"][0]
		for _, x := range []float64{0, 0.1, 0.3, 0.5, 0.7, 0.9, 1} {
			for _, f := range []func(float64, float64, float64) ([2]float64, error){MargulesLnGammaDx[float64], VanLaarLnGammaDx[float64]} {
				d, e := f(a, b, x)
				bound := 64 * float64(epsilon[float64]()) * math.Max(math.Max(math.Abs(d[0]), math.Abs(d[1])), 1)
				if e != nil || !(math.Abs(x*d[0]+float64((1-x)*d[1])) <= bound) {
					t.Fatal("Gibbs-Duhem", d, e)
				}
			}
		}
		for _, f := range []func(float64, float64, float64) (float64, error){MargulesStability[float64], VanLaarStability[float64]} {
			d, e := f(a, b, 0)
			if e != nil || d != 1 {
				t.Fatal("endpoint", d, e)
			}
		}
	}
	a := cs[504]["a12"][0]
	d, e := MargulesStability(a, a, 0.5)
	if e != nil || !(d < 0) || math.Abs(d-(1-a/2)) > 8*float64(epsilon[float64]()) {
		t.Fatal("spinodal", d, e)
	}
}
