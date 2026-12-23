package activity

import (
	"math"
	"strings"
	"testing"

	"ricemath.com/activity/internal/fixture"
)

func derivativeCase[T Float](t *testing.T, c replayCase, name string, temp T, x []T) ([]T, error) {
	t.Helper()
	n := len(x)
	dimension := n
	group := strings.HasPrefix(name, "unifac")
	if group {
		dimension = int(c["m"][0])
	}
	p, err := NewInteraction(dimension, conv[T](c["a"]), conv[T](c["b"]), conv[T](c["e"]), conv[T](c["f"]))
	if err != nil {
		return nil, err
	}
	work := make([]float64, 4*n)
	out := make([]T, n)
	if strings.HasSuffix(name, "_dn") {
		out = make([]T, n*n)
	}
	alpha := conv[T](c["alpha"])
	da := make([]T, len(alpha))
	for i, a := range alpha {
		da[i] = T(float64(a) / 1024)
	}
	if group {
		return groupDerivativeCase(t, c, name, temp, x, &p, out)
	}

	switch name {
	case "wilson_ln_gamma_dt":
		err = WilsonLnGammaDt(&p, temp, x, work, out)
	case "wilson_ln_gamma_dn":
		err = WilsonLnGammaDn(&p, temp, x, work, out)
	case "nrtl_ln_gamma_dt":
		err = NrtlLnGammaDt(&p, alpha, da, temp, x, work, out)
	case "uniquac_ln_gamma_dt":
		err = UniquacLnGammaDt(conv[T](c["r"]), conv[T](c["q"]), &p, temp, x, work, out)
	case "wilson_excess_enthalpy":
		v, e := WilsonExcessEnthalpy(&p, temp, x, work)
		return []T{v}, e
	case "nrtl_excess_enthalpy":
		v, e := NrtlExcessEnthalpy(&p, alpha, da, temp, x, work)
		return []T{v}, e
	case "uniquac_excess_enthalpy":
		v, e := UniquacExcessEnthalpy(conv[T](c["r"]), conv[T](c["q"]), &p, temp, x, work)
		return []T{v}, e
	default:
		t.Fatal(name)
	}
	return out, err
}

func groupDerivativeCase[T Float](t *testing.T, c replayCase, name string, temp T, x []T, p *Interaction[T], out []T) ([]T, error) {
	t.Helper()
	n, dimension := len(x), p.n
	var err error
	main := make([]int, len(c["main"]))
	for i, v := range c["main"] {
		main[i] = int(v)
	}
	groups, e := NewGroups(n, dimension, conv[T](c["R"]), conv[T](c["Q"]), main, conv[T](c["nu"]))
	if e != nil {
		return nil, e
	}
	work := make([]float64, UnifacDtWorkLen(groups.Subgroups()))
	switch name {
	case "unifac_ln_gamma_dt":
		err = UnifacLnGammaDt(&groups, p, temp, x, work, out)
	case "unifac_dortmund_ln_gamma_dt":
		err = UnifacDortmundLnGammaDt(&groups, p, temp, x, work, out)
	case "unifac_ln_gamma_dn":
		err = UnifacLnGammaDn(&groups, p, temp, x, work, out)
	case "unifac_dortmund_ln_gamma_dn":
		err = UnifacDortmundLnGammaDn(&groups, p, temp, x, work, out)
	case "unifac_excess_enthalpy":
		v, e := UnifacExcessEnthalpy(&groups, p, temp, x, work)
		return []T{v}, e
	case "unifac_dortmund_excess_enthalpy":
		v, e := UnifacDortmundExcessEnthalpy(&groups, p, temp, x, work)
		return []T{v}, e
	default:
		t.Fatal(name)
	}
	return out, err
}

// Given generated references, when each native derivative is called, then both types meet Rust bounds and reject zero temperature.
func TestDerivativeReferences(t *testing.T) {
	derivativeReferences[float64](t)
	derivativeReferences[float32](t)
}

func derivativeReferences[T Float](t *testing.T) {
	t.Helper()
	cs := cases(t)
	seen := map[string]bool{}
	for _, file := range []string{"derivatives_t.tsv", "derivatives_n.tsv", "unifac_derivatives.tsv"} {
		data, err := fixture.Read(repoPath(t, "tests/data/"+file))
		if err != nil {
			t.Fatal(err)
		}
		for _, row := range data.Rows {
			name := row[0]
			c := cs[int(number(t, row[1]))]
			temp, x := T(number(t, row[2])), conv[T](numbers(t, row[3]))
			got, e := derivativeCase(t, c, name, temp, x)
			if e != nil {
				t.Fatalf("%s: %v", row, e)
			}
			want := numbers(t, row[4])
			if len(got) != len(want) {
				t.Fatal(name, "output length")
			}
			bound := number(t, row[5]) * number(t, row[6]) * float64(epsilon[T]())
			exact, e := derivativeCase(t, c, name, float64(temp), xToNumbers(x))
			if e != nil {
				t.Fatal(e)
			}
			for i, v := range got {
				if math.Abs(float64(v)-want[i]) > bound || !isFinite(v) {
					t.Fatalf("%s[%d]: %g want %g bound %g", row, i, v, want[i], bound)
				}
				if math.Float64bits(float64(v)) != math.Float64bits(float64(T(exact[i]))) {
					t.Fatal(name, "rounding", v, exact[i])
				}
			}
			if !seen[name] {
				_, e = derivativeCase(t, c, name, T(0), x)
				if !errorMatches("InvalidInput:t", e) {
					t.Fatal(name, "zero temperature", e)
				}
				seen[name] = true
			}
		}
	}
	if len(seen) != 13 {
		t.Fatal("functions", len(seen))
	}
}

func xToNumbers[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

// Given one ideal component, when the documented calls run, then every result is zero and scratch lengths are 7 and 6.
func TestDerivativeDocumentationExamples(t *testing.T) {
	c := replayCase{"n": {1}, "m": {1}, "r": {1}, "q": {1}, "R": {1}, "Q": {1}, "main": {0}, "nu": {1}, "alpha": {0}}
	guide := string(repoFile(t, "docs/go.md"))
	readme := string(repoFile(t, "go/README.md"))
	for _, name := range []string{"wilson_ln_gamma_dt", "wilson_excess_enthalpy", "wilson_ln_gamma_dn", "nrtl_ln_gamma_dt", "nrtl_excess_enthalpy", "uniquac_ln_gamma_dt", "uniquac_excess_enthalpy", "unifac_ln_gamma_dt", "unifac_excess_enthalpy", "unifac_ln_gamma_dn", "unifac_dortmund_ln_gamma_dt", "unifac_dortmund_excess_enthalpy", "unifac_dortmund_ln_gamma_dn"} {
		got, err := derivativeCase(t, c, name, 300.0, []float64{1})
		if err != nil || len(got) != 1 || got[0] != 0 {
			t.Fatal(name, got, err)
		}
		words := strings.Split(name, "_")
		for i, w := range words {
			words[i] = strings.ToUpper(w[:1]) + w[1:]
		}
		call := "activity." + strings.Join(words, "") + "("
		if !strings.Contains(guide, "`"+strings.Join(words, "")+"`") || !strings.Contains(readme, call) {
			t.Fatal("missing documented call", call)
		}
	}
	if UnifacDtWorkLen(1) != 7 || UnifacDnWorkLen(1) != 6 {
		t.Fatal("scratch lengths")
	}
}

// Given invalid derivative inputs, when called, then the first named error or nonfinite result is returned.
func TestDerivativeEdgeErrors(t *testing.T) {
	p, err := NewInteraction[float64](1, nil, nil, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	w, o := make([]float64, 7), []float64{0}
	for _, tc := range []struct {
		err  error
		name string
	}{
		{WilsonLnGammaDt(&p, 300, []float64{1}, w, nil), "out"},
		{WilsonLnGammaDt(&p, 300, []float64{1}, nil, o), "work"},
		{WilsonLnGammaDn(&p, 300, []float64{0}, nil, nil), "x"},
		{NrtlLnGammaDt(&p, []float64{0}, []float64{math.NaN()}, 0, nil, nil, nil), "alpha_dt"},
		{UniquacLnGammaDt([]float64{0}, nil, &p, 0, nil, nil, nil), "r"},
	} {
		if !errorMatches("InvalidInput:"+tc.name, tc.err) {
			t.Fatal(tc)
		}
	}
	p, err = NewInteraction(2, []float64{0, 1000, 1000, 0}, nil, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	_, err = WilsonExcessEnthalpy(&p, 300, []float64{0, 1}, w)
	if !errorMatches("NoValue", err) {
		t.Fatal(err)
	}
}
