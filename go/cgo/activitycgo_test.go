//go:build cgo

package activitycgo

import (
	"errors"
	"testing"

	activity "github.com/ricemath/ricemath-activity-rust/go"
)

// Given an invalid binary composition, when called through C, then its Go error type and name agree.
func TestInvalidInput(t *testing.T) {
	_, err := MargulesLnGamma(1, 2, -1)
	var invalid *activity.InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "x1" {
		t.Fatalf("got %v", err)
	}
}
