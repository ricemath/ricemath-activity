//go:build cgo

package activitycgo

import "unsafe"

// pointer supplies a nonnull, aligned numeric address even for an empty slice.
// C borrows it only for the duration of the call and always receives the actual length.
func pointer[T any](v []T) unsafe.Pointer {
	if len(v) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&v[0])
}

func sizeOf[T any]() uintptr {
	var value T
	return unsafe.Sizeof(value)
}
