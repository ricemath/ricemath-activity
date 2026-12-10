// Package activitycgo calls the Rust activity models through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_activity_capi.a.
// The default package is the pure Go package activity, which also supports cross builds.
// Both float64 and float32 (F32 suffix) models use activity.Interaction and activity.Groups.
// BubblePressure, DewPressure, MargulesLnGammaDx, MargulesStability,
// VanLaarLnGammaDx, VanLaarStability, NrtlLnGammaDn, RegularLnGammaDn,
// RegularFloryHugginsLnGammaDn and UniquacLnGammaDn have no C entry point;
// use the pure Go package for these functions, optionally with a cgo model callback.
//
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does).
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
package activitycgo
