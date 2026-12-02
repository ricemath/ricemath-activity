package activity

import "math"

// Conversions and math.Trunc are exact or correctly rounded like Rust's libm
// operations, including float32 conversions. math.Log uses Go's algorithm rather
// than libm; evaluation stays in float64 for float32 inputs, with final rounding.
// These algorithms are compared within the shared fixture tolerances, not bitwise.
func is32[T Float]() bool {
	v := 1.0 + 0x1p-30
	return T(v) == 1
}

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

func mantissaDigits[T Float]() int {
	if is32[T]() {
		return 24
	}
	return 53
}

func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func isFinite[T Float](v T) bool   { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }
