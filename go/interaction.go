package activity

// Interaction holds E_ij(t) = ((a_ij + b_ij/t) + e_ij ln(t)) + f_ij t.
// For t in K, a and e are dimensionless, b is in K, and f is in 1/K.
// NewInteraction validates caller-owned slices; callers must not modify them afterward.
// The zero value is not a validated interaction table.
type Interaction[T Float] struct {
	n          int
	a, b, e, f []T
}

// NewInteraction checks n > 0 then tables a, b, e, f in order for E_ij(t).
// Each table is empty (zero) or n*n finite entries with zero diagonal.
// Units are dimensionless for a and e, K for b, and 1/K for f.
// It returns InvalidInputError naming the first invalid argument.
func NewInteraction[T Float](n int, a, b, e, f []T) (Interaction[T], error) {
	var zero Interaction[T]
	if n <= 0 {
		return zero, invalid("n", "needs at least one row")
	}
	for _, table := range []struct {
		name   string
		values []T
	}{{"a", a}, {"b", b}, {"e", e}, {"f", f}} {
		if err := checkTable(table.name, table.values, n); err != nil {
			return zero, err
		}
	}
	return Interaction[T]{n: n, a: a, b: b, e: e, f: f}, nil
}

func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func checkTable[T Float](name string, values []T, n int) error {
	if len(values) == 0 {
		return nil
	}
	if n > int(^uint(0)>>1)/n || len(values) != n*n {
		return invalid(name, "has the wrong length")
	}
	for idx, v := range values {
		if !isFinite(v) {
			return invalid(name, "must be finite")
		}
		if idx/n == idx%n && v != 0 {
			return invalid(name, "the diagonal must be 0")
		}
	}
	return nil
}

// Count returns the dimensionless number n of rows and columns; it cannot fail.
func (m Interaction[T]) Count() int { return m.n }

func entry[T Float](values []T, idx int) float64 {
	if idx < 0 || idx >= len(values) {
		return 0
	}
	return toF64(values[idx])
}

func (m Interaction[T]) eval(i, j int, t, lnT float64) float64 {
	idx := i*m.n + j
	return ((entry(m.a, idx) + entry(m.b, idx)/t) + float64(entry(m.e, idx)*lnT)) + float64(entry(m.f, idx)*t)
}
