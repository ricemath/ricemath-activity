package activity

import (
	"math"
	"reflect"
	"testing"
)

func TestGroupsChecksInOrder(t *testing.T) {
	r, q := []float64{0.9, 0.67, 1}, []float64{0.85, 0.54, 1.2}
	main, nu := []int{0, 0, 1}, []float64{2, 4, 0, 1, 1, 1}
	for _, tc := range []struct {
		n, m int
		r, q []float64
		main []int
		nu   []float64
		name string
	}{
		{2, 2, r, q, main, nu, ""},
		{0, 2, r, q, main, nil, "n"},
		{2, 0, r, q, main, nu, "m"},
		{2, 2, nil, q, main, nu, "r"},
		{2, 2, []float64{0.9, 0, 1}, q, main, nu, "r"},
		{2, 2, r, q[:2], main, nu, "q"},
		{2, 2, r, []float64{0.85, math.NaN(), 1.2}, main, nu, "q"},
		{2, 2, r, q, []int{0, 0}, nu, "main"},
		{2, 2, r, q, []int{0, 0, 2}, nu, "main"},
		{2, 2, r, q, main, nu[:5], "nu"},
		{2, 2, r, q, main, []float64{2, 4, 0, 1, 1.5, 1}, "nu"},
		{2, 2, r, q, main, []float64{2, 4, 0, 0, 0, 0}, "nu"},
		{2, 2, r, q, main, []float64{2, 4, 0, -1, 1, 1}, "nu"},
		{2, 2, r, q, []int{0, 0, -1}, nu, "main"},
		{2, 2, r, q, main, []float64{2, 4, 0, math.Inf(1), 1, 1}, "nu"},
	} {
		_, err := NewGroups(tc.n, tc.m, tc.r, tc.q, tc.main, tc.nu)
		checkParameterError(t, err, tc.name)
	}
}

func TestGroupsAccessors(t *testing.T) {
	r, q, main, nu := []float64{0.9, 0.67, 1}, []float64{0.85, 0.54, 1.2}, []int{0, 0, 1}, []float64{2, 4, 0, 1, 1, 1}
	g, err := NewGroups(2, 2, r, q, main, nu)
	if err != nil {
		t.Fatal(err)
	}
	if g.Components() != 2 || g.Subgroups() != 3 || g.MainGroups() != 2 || !reflect.DeepEqual(g.R(), r) || !reflect.DeepEqual(g.Q(), q) || !reflect.DeepEqual(g.Main(), main) || !reflect.DeepEqual(g.Nu(), nu) {
		t.Fatal("accessors differ")
	}
}

func TestGroupsReplay(t *testing.T) {
	replayParameters[float64](t, true)
	replayParameters[float32](t, true)
}
