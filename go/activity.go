// Package activity provides liquid-phase activity coefficient models for float32
// and float64, porting this repository's Rust crate ricemath-activity.
// Temperatures are in K, compositions are mole amounts, volumes are in m³/mol,
// solubility parameters are in Pa^(1/2), and pressures use the caller's psat unit.
// Logarithmic activity coefficients and excess Gibbs energy gE/(R t) are unitless.
package activity

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float is a supported floating-point type, including user-defined types.
type Float interface{ ~float32 | ~float64 }
