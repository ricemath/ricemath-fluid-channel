package fluidchannel

import "errors"

// Error categories match the Rust Error variants.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrOutOfRange    = errors.New("out of range")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError describes an input outside its physical domain.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is matches the invalid-input category.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// OutOfRangeError describes an input outside the method's range.
type OutOfRangeError struct{ Name, Reason string }

func (e *OutOfRangeError) Error() string { return "out of range " + e.Name + ": " + e.Reason }

// Is matches the out-of-range category.
func (*OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }

// NoValueError describes a quantity with no finite value at the inputs.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is matches the no-value category.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes an inverse solver that reached its step limit.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is matches the no-convergence category.
func (*NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
