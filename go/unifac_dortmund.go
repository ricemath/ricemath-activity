package activity

// UnifacDortmundLnGamma writes dimensionless Dortmund ln gamma_i = ln gamma_i^C +
// ln gamma_i^R into out; the combinatorial part uses W_i = r_i^(3/4) / sum_j xn_j r_j^(3/4).
// psi holds ln psi over the main groups; t is in K, t > 0; x holds n finite non-negative
// amounts with a positive sum, normalized internally; work needs UnifacWorkLen(n, g)
// entries; out has exactly n entries.
// It returns InvalidInputError for psi, t, x, work or out (checked in this order)
// and NoValueError for a non-finite result. out is unspecified on error.
func UnifacDortmundLnGamma[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64, out []T) error {
	if out == nil {
		out = []T{}
	}
	_, e := unifacRun(groups, psi, t, x, work, out, true)
	return e
}

// UnifacDortmundGibbsExcess returns dimensionless Dortmund gE/(R t) =
// sum_i (x_i/sum(x)) ln gamma_i. Units and inputs are those of UnifacDortmundLnGamma
// without out. It returns InvalidInputError for psi, t, x or work (in this order)
// and NoValueError for a non-finite result.
func UnifacDortmundGibbsExcess[T Float](groups *Groups[T], psi *Interaction[T], t T, x []T, work []float64) (T, error) {
	return unifacRun(groups, psi, t, x, work, nil, true)
}
