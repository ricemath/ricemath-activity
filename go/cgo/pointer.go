//go:build cgo

package activitycgo

import "unsafe"

// pointer supplies a nonnull, aligned numeric address even for an empty slice.
// C borrows it only for the duration of the call and always receives the actual length.
func pointer[T any](v []T) unsafe.Pointer {
	if len(v) == 0 {
		return unsafe.Pointer(new(T)) //nolint:gosec // C borrows an aligned numeric sentinel only during the call; its slice length is zero.
	}
	return unsafe.Pointer(&v[0]) //nolint:gosec // C borrows numeric slice storage only during the call and receives its checked length.
}

func sizeOf[T any]() uintptr {
	var value T
	return unsafe.Sizeof(value)
}
