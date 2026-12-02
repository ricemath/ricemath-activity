package activity

import "math"

// Groups holds dimensionless UNIFAC R_k, Q_k, main_k and row-major nu_ik.
// NewGroups validates caller-owned slices; callers must not modify them afterward.
// The zero value is not a validated group set.
type Groups[T Float] struct {
	n, m int
	r, q []T
	main []int
	nu   []T
}

// NewGroups checks n, m, R_k, Q_k, main_k, then whole counts nu_ik, in that order.
// All quantities are dimensionless; each component must have a positive count sum.
// It returns InvalidInputError naming the first invalid argument.
func NewGroups[T Float](n, m int, r, q []T, main []int, nu []T) (Groups[T], error) {
	var zero Groups[T]
	if n <= 0 {
		return zero, invalid("n", "needs at least one component")
	}
	if m <= 0 {
		return zero, invalid("m", "needs at least one main group")
	}
	if len(r) == 0 {
		return zero, invalid("r", "needs at least one subgroup")
	}
	if err := positiveSlice("r", r); err != nil {
		return zero, err
	}
	g := len(r)
	if len(q) != g {
		return zero, invalid("q", "has the wrong length")
	}
	if err := positiveSlice("q", q); err != nil {
		return zero, err
	}
	if len(main) != g {
		return zero, invalid("main", "has the wrong length")
	}
	for _, k := range main {
		if k < 0 || k >= m {
			return zero, invalid("main", "each main group index must be below m")
		}
	}
	if n > int(^uint(0)>>1)/g || len(nu) != n*g {
		return zero, invalid("nu", "has the wrong length")
	}
	if err := checkCounts(nu, g); err != nil {
		return zero, err
	}
	return Groups[T]{n: n, m: m, r: r, q: q, main: main, nu: nu}, nil
}

func positiveSlice[T Float](name string, values []T) error {
	for _, v := range values {
		if !isFinite(v) || v <= 0 {
			return invalid(name, "must be finite and greater than 0")
		}
	}
	return nil
}

func checkCounts[T Float](nu []T, g int) error {
	for i := 0; i < len(nu); i += g {
		sum := 0.0
		for _, v := range nu[i : i+g] {
			value := toF64(v)
			if !isFinite(value) || value < 0 {
				return invalid("nu", "must be finite and at least 0")
			}
			if value-math.Trunc(value) > 0 {
				return invalid("nu", "each count must be a whole number")
			}
			sum += value
		}
		if sum <= 0 {
			return invalid("nu", "each component needs at least one group")
		}
	}
	return nil
}

// Components returns dimensionless n; it cannot fail.
func (g Groups[T]) Components() int { return g.n }

// Subgroups returns dimensionless g = len(R); it cannot fail.
func (g Groups[T]) Subgroups() int { return len(g.r) }

// MainGroups returns dimensionless m, the interaction dimension; it cannot fail.
func (g Groups[T]) MainGroups() int { return g.m }

// R returns dimensionless subgroup volumes R_k; it cannot fail. Do not modify the slice.
func (g Groups[T]) R() []T { return g.r }

// Q returns dimensionless subgroup areas Q_k; it cannot fail. Do not modify the slice.
func (g Groups[T]) Q() []T { return g.q }

// Main returns dimensionless indices main_k < m; it cannot fail. Do not modify the slice.
func (g Groups[T]) Main() []int { return g.main }

// Nu returns dimensionless counts at i*g+k; it cannot fail. Do not modify the slice.
func (g Groups[T]) Nu() []T { return g.nu }
