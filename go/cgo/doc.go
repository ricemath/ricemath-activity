// Package activitycgo calls the Rust activity models through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_activity_capi.a.
// The default package is the pure Go package activity, which also supports cross builds.
// Both float64 and float32 (F32 suffix) models use activity.Interaction and activity.Groups.
// BubblePressure, DewPressure, MargulesLnGammaDx, MargulesStability,
// VanLaarLnGammaDx, VanLaarStability, NrtlLnGammaDn, RegularLnGammaDn,
// RegularFloryHugginsLnGammaDn and UniquacLnGammaDn have no C entry point;
// use the pure Go package for these functions, optionally with a cgo model callback.
package activitycgo
