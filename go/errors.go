package fluidnetwork

import (
	"errors"
	"fmt"
)

// Error categories support errors.Is, including through wrapped errors.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrSingular      = errors.New("singular")
	ErrNoConvergence = errors.New("no convergence")
	ErrNoValue       = errors.New("no value")
	ErrParse         = errors.New("parse error")
)

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// SingularError identifies the junction at which factorisation failed.
type SingularError struct{ Junction int }

func (e *SingularError) Error() string {
	return fmt.Sprintf("singular: junction %d has no path to a fixed-head node", e.Junction)
}

// Is reports whether target is ErrSingular.
func (e *SingularError) Is(target error) bool { return target == ErrSingular }

// NoConvergenceError records the number of iterations performed.
type NoConvergenceError struct{ Iterations int }

func (e *NoConvergenceError) Error() string {
	return fmt.Sprintf("no convergence after %d iterations", e.Iterations)
}

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }

// NoValueError describes a result that is not finite in the selected type.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// ParseError identifies a malformed input line, numbered from one.
type ParseError struct {
	Line   int
	Reason string
}

func (e *ParseError) Error() string {
	return fmt.Sprintf("parse error at line %d: %s", e.Line, e.Reason)
}

// Is reports whether target is ErrParse.
func (e *ParseError) Is(target error) bool { return target == ErrParse }
