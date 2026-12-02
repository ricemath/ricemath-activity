package activity

import (
	"errors"
	"fmt"
)

// Sentinel errors identify the three error kinds through errors.Is.
var (
	ErrInvalidInput = errors.New("invalid input")
	ErrNoValue      = errors.New("no value")
	ErrNotConverged = errors.New("not converged")
)

// InvalidInputError identifies an invalid argument and its failed rule.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes a non-finite result or intermediate value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NotConvergedError reports the number of completed iteration steps.
type NotConvergedError struct{ Steps uint32 }

func (e *NotConvergedError) Error() string {
	return fmt.Sprintf("not converged after %d steps", e.Steps)
}

// Is reports whether target is ErrNotConverged.
func (e *NotConvergedError) Is(target error) bool { return target == ErrNotConverged }
