// Package activity calculates liquid-phase activity coefficients and excess
// Gibbs energies for float32 and float64. It ports the Rust crate
// ricemath-activity of the same repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Models
//
// The package holds the Margules, van Laar, NRTL, regular solution and
// Flory-Huggins, UNIQUAC, original UNIFAC, Dortmund UNIFAC and Wilson models.
// It also holds bubble pressure and dew pressure functions, and the electrolyte
// models Debye-Hueckel, Davies and one-salt Pitzer. The caller gives all model
// and group parameters.
//
// # Units
//
// Temperatures are in K. Compositions are mole amounts. Volumes are in m³/mol.
// Solubility parameters are in Pa^(1/2). Pressures use the unit of the
// caller's saturation pressure. Logarithmic activity coefficients and
// gE/(R t) have no unit.
//
// # Types
//
// The type set [Float] accepts float32, float64 and their underlying types.
// Generic calls infer the type. [Interaction] and [Groups] hold the parameter
// tables. Make them with [NewInteraction] and [NewGroups].
//
// # Errors
//
// Fallible functions return an error. The value is nil on success. Use
// errors.Is with [ErrInvalidInput], [ErrNoValue] or [ErrNotConverged]. Use
// errors.As with [InvalidInputError], [NoValueError] or [NotConvergedError]
// for details.
//
// # Examples
//
// The examples in example_test.go show a model call and the error handling.
// The guide docs/go.md of the repository lists every function.
package activity
