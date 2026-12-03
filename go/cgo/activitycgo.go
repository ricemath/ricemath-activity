//go:build cgo

package activitycgo

import (
	/*
	   #cgo CFLAGS: -I${SRCDIR}/../../capi/include
	   #cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_activity_capi.a -ldl -lpthread -lm
	   #include "ricemath_activity.h"
	   // Model structs cross the Go boundary by value; their pointers refer only to numeric arrays.
	   static int32_t invoke(int op, double t, double a, double b,

	   	 rm_activity_unifac u, const double *p, size_t np, const double *q, size_t nq,
	   	 const double *x, size_t nx, double *w, size_t nw, double *out, size_t no,
	   	 rm_activity_error_detail *d) {
	   	 rm_activity_nrtl nr = {u.psi, p, np};
	   	 rm_activity_uniquac uq = {u.psi, p, np, q, nq};
	   	 rm_activity_regular rg = {p, np, q, nq};
	   	 switch (op) {
	   	 case 0: return rm_activity_margules_ln_gamma(a, b, t, out, d);
	   	 case 1: return rm_activity_margules_gibbs_excess(a, b, t, out, d);
	   	 case 2: return rm_activity_van_laar_ln_gamma(a, b, t, out, d);
	   	 case 3: return rm_activity_van_laar_gibbs_excess(a, b, t, out, d);
	   	 case 4: return rm_activity_wilson_ln_gamma(&u.psi, t, x, nx, w, nw, out, no, d);
	   	 case 5: return rm_activity_wilson_gibbs_excess(&u.psi, t, x, nx, out, d);
	   	 case 6: return rm_activity_nrtl_ln_gamma(&nr, t, x, nx, w, nw, out, no, d);
	   	 case 7: return rm_activity_nrtl_gibbs_excess(&nr, t, x, nx, out, d);
	   	 case 8: return rm_activity_uniquac_ln_gamma(&uq, t, x, nx, w, nw, out, no, d);
	   	 case 9: return rm_activity_uniquac_gibbs_excess(&uq, t, x, nx, out, d);
	   	 case 10: return rm_activity_regular_ln_gamma(&rg, t, x, nx, out, no, d);
	   	 case 11: return rm_activity_regular_gibbs_excess(&rg, t, x, nx, out, d);
	   	 case 12: return rm_activity_regular_flory_huggins_ln_gamma(&rg, t, x, nx, out, no, d);
	   	 case 13: return rm_activity_regular_flory_huggins_gibbs_excess(&rg, t, x, nx, out, d);
	   	 case 14: return rm_activity_unifac_ln_gamma(&u, t, x, nx, w, nw, out, no, d);
	   	 case 15: return rm_activity_unifac_gibbs_excess(&u, t, x, nx, w, nw, out, d);
	   	 case 16: return rm_activity_unifac_dortmund_ln_gamma(&u, t, x, nx, w, nw, out, no, d);
	   	 case 17: return rm_activity_unifac_dortmund_gibbs_excess(&u, t, x, nx, w, nw, out, d);
	   	 default: return RM_ACTIVITY_UNKNOWN_ERROR;
	   	 }
	   	}

	   static int32_t invoke_f32(int op, float t, float a, float b,

	   	 rm_activity_unifac_f32 u, const float *p, size_t np, const float *q, size_t nq,
	   	 const float *x, size_t nx, double *w, size_t nw, float *out, size_t no,
	   	 rm_activity_error_detail *d) {
	   	 rm_activity_nrtl_f32 nr = {u.psi, p, np};
	   	 rm_activity_uniquac_f32 uq = {u.psi, p, np, q, nq};
	   	 rm_activity_regular_f32 rg = {p, np, q, nq};
	   	 switch (op) {
	   	 case 0: return rm_activity_margules_ln_gamma_f32(a, b, t, out, d);
	   	 case 1: return rm_activity_margules_gibbs_excess_f32(a, b, t, out, d);
	   	 case 2: return rm_activity_van_laar_ln_gamma_f32(a, b, t, out, d);
	   	 case 3: return rm_activity_van_laar_gibbs_excess_f32(a, b, t, out, d);
	   	 case 4: return rm_activity_wilson_ln_gamma_f32(&u.psi, t, x, nx, w, nw, out, no, d);
	   	 case 5: return rm_activity_wilson_gibbs_excess_f32(&u.psi, t, x, nx, out, d);
	   	 case 6: return rm_activity_nrtl_ln_gamma_f32(&nr, t, x, nx, w, nw, out, no, d);
	   	 case 7: return rm_activity_nrtl_gibbs_excess_f32(&nr, t, x, nx, out, d);
	   	 case 8: return rm_activity_uniquac_ln_gamma_f32(&uq, t, x, nx, w, nw, out, no, d);
	   	 case 9: return rm_activity_uniquac_gibbs_excess_f32(&uq, t, x, nx, out, d);
	   	 case 10: return rm_activity_regular_ln_gamma_f32(&rg, t, x, nx, out, no, d);
	   	 case 11: return rm_activity_regular_gibbs_excess_f32(&rg, t, x, nx, out, d);
	   	 case 12: return rm_activity_regular_flory_huggins_ln_gamma_f32(&rg, t, x, nx, out, no, d);
	   	 case 13: return rm_activity_regular_flory_huggins_gibbs_excess_f32(&rg, t, x, nx, out, d);
	   	 case 14: return rm_activity_unifac_ln_gamma_f32(&u, t, x, nx, w, nw, out, no, d);
	   	 case 15: return rm_activity_unifac_gibbs_excess_f32(&u, t, x, nx, w, nw, out, d);
	   	 case 16: return rm_activity_unifac_dortmund_ln_gamma_f32(&u, t, x, nx, w, nw, out, no, d);
	   	 case 17: return rm_activity_unifac_dortmund_gibbs_excess_f32(&u, t, x, nx, w, nw, out, d);
	   	 default: return RM_ACTIVITY_UNKNOWN_ERROR;
	   	 }
	   	}
	*/
	"C"
	"fmt"
	"strings"
	"unsafe"

	activity "github.com/ricemath/ricemath-activity-rust/go"
)

// pointer supplies a nonnull, aligned numeric address even for an empty slice.
// C borrows it only for the duration of the call and always receives the actual length.
func pointer[T any](v []T) unsafe.Pointer {
	if len(v) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&v[0])
}

type request[T activity.Float] struct {
	interaction  *activity.Interaction[T]
	groups       *activity.Groups[T]
	p, q, x, out []T
	work         []float64
	t, a, b      T
}

func result(code C.int32_t, d *C.rm_activity_error_detail, op int) error {
	reason := C.GoString(&d.reason[0])
	switch int(code) & 255 {
	case C.RM_ACTIVITY_OK:
		return nil
	case C.RM_ACTIVITY_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if name == "" {
			position := int(code)/256 - 1
			names := "model t x x_len work work_len out out_len"
			if op < 4 {
				names = "a12 a21 x1 out"
			} else if op%2 == 1 && op < 14 || op >= 10 && op < 14 {
				names = "model t x x_len out out_len"
			}
			fields := strings.Fields(names)
			if position >= 0 && position < len(fields) {
				name = fields[position]
			}
		}
		return &activity.InvalidInputError{Name: name, Reason: reason}
	case C.RM_ACTIVITY_NO_VALUE:
		return &activity.NoValueError{Reason: reason}
	case C.RM_ACTIVITY_NOT_CONVERGED:
		return &activity.NotConvergedError{Steps: uint32(d.found)}
	default:
		return fmt.Errorf("activitycgo: status %s (%d): %s", C.GoString(C.rm_activity_error_kind_name(C.rm_activity_error_kind(code))), int(code), reason)
	}
}

func execute[T activity.Float](op int, r request[T]) error {
	var z T
	if unsafe.Sizeof(z) == 4 {
		return execute32(op, r)
	}
	return execute64(op, r)
}

func execute64[T activity.Float](op int, r request[T]) error {
	var u C.rm_activity_unifac
	if m := r.interaction; m != nil {
		u.psi = C.rm_activity_interaction{
			n: C.size_t(m.Count()),
			a: (*C.double)(pointer(m.A())), a_len: C.size_t(len(m.A())),
			b: (*C.double)(pointer(m.B())), b_len: C.size_t(len(m.B())),
			e: (*C.double)(pointer(m.E())), e_len: C.size_t(len(m.E())),
			f: (*C.double)(pointer(m.F())), f_len: C.size_t(len(m.F())),
		}
	}
	if g := r.groups; g != nil {
		main := make([]C.size_t, len(g.Main()))
		for i, v := range g.Main() {
			main[i] = C.size_t(v)
		}
		u.groups = C.rm_activity_groups{
			n: C.size_t(g.Components()), m: C.size_t(g.MainGroups()),
			r: (*C.double)(pointer(g.R())), r_len: C.size_t(len(g.R())),
			q: (*C.double)(pointer(g.Q())), q_len: C.size_t(len(g.Q())),
			main: (*C.size_t)(pointer(main)), main_len: C.size_t(len(main)),
			nu: (*C.double)(pointer(g.Nu())), nu_len: C.size_t(len(g.Nu())),
		}
	}
	var d C.rm_activity_error_detail
	code := C.invoke(C.int(op), C.double(r.t), C.double(r.a), C.double(r.b), u,
		(*C.double)(pointer(r.p)), C.size_t(len(r.p)), (*C.double)(pointer(r.q)), C.size_t(len(r.q)),
		(*C.double)(pointer(r.x)), C.size_t(len(r.x)), (*C.double)(pointer(r.work)), C.size_t(len(r.work)),
		(*C.double)(pointer(r.out)), C.size_t(len(r.out)), &d)
	return result(code, &d, op)
}

func execute32[T activity.Float](op int, r request[T]) error {
	var u C.rm_activity_unifac_f32
	if m := r.interaction; m != nil {
		u.psi = C.rm_activity_interaction_f32{
			n: C.size_t(m.Count()),
			a: (*C.float)(pointer(m.A())), a_len: C.size_t(len(m.A())),
			b: (*C.float)(pointer(m.B())), b_len: C.size_t(len(m.B())),
			e: (*C.float)(pointer(m.E())), e_len: C.size_t(len(m.E())),
			f: (*C.float)(pointer(m.F())), f_len: C.size_t(len(m.F())),
		}
	}
	if g := r.groups; g != nil {
		main := make([]C.size_t, len(g.Main()))
		for i, v := range g.Main() {
			main[i] = C.size_t(v)
		}
		u.groups = C.rm_activity_groups_f32{
			n: C.size_t(g.Components()), m: C.size_t(g.MainGroups()),
			r: (*C.float)(pointer(g.R())), r_len: C.size_t(len(g.R())),
			q: (*C.float)(pointer(g.Q())), q_len: C.size_t(len(g.Q())),
			main: (*C.size_t)(pointer(main)), main_len: C.size_t(len(main)),
			nu: (*C.float)(pointer(g.Nu())), nu_len: C.size_t(len(g.Nu())),
		}
	}
	var d C.rm_activity_error_detail
	code := C.invoke_f32(C.int(op), C.float(r.t), C.float(r.a), C.float(r.b), u,
		(*C.float)(pointer(r.p)), C.size_t(len(r.p)), (*C.float)(pointer(r.q)), C.size_t(len(r.q)),
		(*C.float)(pointer(r.x)), C.size_t(len(r.x)), (*C.double)(pointer(r.work)), C.size_t(len(r.work)),
		(*C.float)(pointer(r.out)), C.size_t(len(r.out)), &d)
	return result(code, &d, op)
}

// UnifacWorkLen returns the scratch count 3*g+n through the C ABI.
// Like activity.UnifacWorkLen, callers must supply positive dimensions that fit int.
func UnifacWorkLen(n, g int) int {
	var out C.size_t
	var d C.rm_activity_error_detail
	if C.rm_activity_unifac_work_len(C.size_t(n), C.size_t(g), &out, &d) != 0 {
		return 0
	}
	return int(out)
}

// MargulesLnGamma calls the corresponding Rust model; units and errors match activity.
func MargulesLnGamma(a, b, x float64) ([2]float64, error) {
	var out [2]float64
	err := execute(0, request[float64]{a: a, b: b, t: x, out: out[:]})
	return out, err
}

// MargulesGibbsExcess calls the corresponding Rust model; units and errors match activity.
func MargulesGibbsExcess(a, b, x float64) (float64, error) {
	var out [1]float64
	err := execute(1, request[float64]{a: a, b: b, t: x, out: out[:]})
	return out[0], err
}

// VanLaarLnGamma calls the corresponding Rust model; units and errors match activity.
func VanLaarLnGamma(a, b, x float64) ([2]float64, error) {
	var out [2]float64
	err := execute(2, request[float64]{a: a, b: b, t: x, out: out[:]})
	return out, err
}

// VanLaarGibbsExcess calls the corresponding Rust model; units and errors match activity.
func VanLaarGibbsExcess(a, b, x float64) (float64, error) {
	var out [1]float64
	err := execute(3, request[float64]{a: a, b: b, t: x, out: out[:]})
	return out[0], err
}

// WilsonLnGamma calls the corresponding Rust model; units and errors match activity.
func WilsonLnGamma(lambda *activity.Interaction[float64], t float64, x, work, out []float64) error {
	err := execute(4, request[float64]{interaction: lambda, t: t, x: x, work: work, out: out})
	return err
}

// WilsonGibbsExcess calls the corresponding Rust model; units and errors match activity.
func WilsonGibbsExcess(lambda *activity.Interaction[float64], t float64, x []float64) (float64, error) {
	var out [1]float64
	err := execute(5, request[float64]{interaction: lambda, t: t, x: x, out: out[:]})
	return out[0], err
}

// NrtlLnGamma calls the corresponding Rust model; units and errors match activity.
func NrtlLnGamma(tau *activity.Interaction[float64], alpha []float64, t float64, x, work, out []float64) error {
	err := execute(6, request[float64]{interaction: tau, p: alpha, t: t, x: x, work: work, out: out})
	return err
}

// NrtlGibbsExcess calls the corresponding Rust model; units and errors match activity.
func NrtlGibbsExcess(tau *activity.Interaction[float64], alpha []float64, t float64, x []float64) (float64, error) {
	var out [1]float64
	err := execute(7, request[float64]{interaction: tau, p: alpha, t: t, x: x, out: out[:]})
	return out[0], err
}

// UniquacLnGamma calls the corresponding Rust model; units and errors match activity.
func UniquacLnGamma(r, q []float64, tau *activity.Interaction[float64], t float64, x, work, out []float64) error {
	err := execute(8, request[float64]{interaction: tau, p: r, q: q, t: t, x: x, work: work, out: out})
	return err
}

// UniquacGibbsExcess calls the corresponding Rust model; units and errors match activity.
func UniquacGibbsExcess(r, q []float64, tau *activity.Interaction[float64], t float64, x []float64) (float64, error) {
	var out [1]float64
	err := execute(9, request[float64]{interaction: tau, p: r, q: q, t: t, x: x, out: out[:]})
	return out[0], err
}

// RegularLnGamma calls the corresponding Rust model; units and errors match activity.
func RegularLnGamma(v, delta []float64, t float64, x, out []float64) error {
	err := execute(10, request[float64]{p: v, q: delta, t: t, x: x, out: out})
	return err
}

// RegularGibbsExcess calls the corresponding Rust model; units and errors match activity.
func RegularGibbsExcess(v, delta []float64, t float64, x []float64) (float64, error) {
	var out [1]float64
	err := execute(11, request[float64]{p: v, q: delta, t: t, x: x, out: out[:]})
	return out[0], err
}

// RegularFloryHugginsLnGamma calls the corresponding Rust model; units and errors match activity.
func RegularFloryHugginsLnGamma(v, delta []float64, t float64, x, out []float64) error {
	err := execute(12, request[float64]{p: v, q: delta, t: t, x: x, out: out})
	return err
}

// RegularFloryHugginsGibbsExcess calls the corresponding Rust model; units and errors match activity.
func RegularFloryHugginsGibbsExcess(v, delta []float64, t float64, x []float64) (float64, error) {
	var out [1]float64
	err := execute(13, request[float64]{p: v, q: delta, t: t, x: x, out: out[:]})
	return out[0], err
}

// UnifacLnGamma calls the corresponding Rust model; units and errors match activity.
func UnifacLnGamma(groups *activity.Groups[float64], psi *activity.Interaction[float64], t float64, x, work, out []float64) error {
	err := execute(14, request[float64]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out})
	return err
}

// UnifacGibbsExcess calls the corresponding Rust model; units and errors match activity.
func UnifacGibbsExcess(groups *activity.Groups[float64], psi *activity.Interaction[float64], t float64, x, work []float64) (float64, error) {
	var out [1]float64
	err := execute(15, request[float64]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out[:]})
	return out[0], err
}

// UnifacDortmundLnGamma calls the corresponding Rust model; units and errors match activity.
func UnifacDortmundLnGamma(groups *activity.Groups[float64], psi *activity.Interaction[float64], t float64, x, work, out []float64) error {
	err := execute(16, request[float64]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out})
	return err
}

// UnifacDortmundGibbsExcess calls the corresponding Rust model; units and errors match activity.
func UnifacDortmundGibbsExcess(groups *activity.Groups[float64], psi *activity.Interaction[float64], t float64, x, work []float64) (float64, error) {
	var out [1]float64
	err := execute(17, request[float64]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out[:]})
	return out[0], err
}

// MargulesLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func MargulesLnGammaF32(a, b, x float32) ([2]float32, error) {
	var out [2]float32
	err := execute(0, request[float32]{a: a, b: b, t: x, out: out[:]})
	return out, err
}

// MargulesGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func MargulesGibbsExcessF32(a, b, x float32) (float32, error) {
	var out [1]float32
	err := execute(1, request[float32]{a: a, b: b, t: x, out: out[:]})
	return out[0], err
}

// VanLaarLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func VanLaarLnGammaF32(a, b, x float32) ([2]float32, error) {
	var out [2]float32
	err := execute(2, request[float32]{a: a, b: b, t: x, out: out[:]})
	return out, err
}

// VanLaarGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func VanLaarGibbsExcessF32(a, b, x float32) (float32, error) {
	var out [1]float32
	err := execute(3, request[float32]{a: a, b: b, t: x, out: out[:]})
	return out[0], err
}

// WilsonLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func WilsonLnGammaF32(lambda *activity.Interaction[float32], t float32, x []float32, work []float64, out []float32) error {
	err := execute(4, request[float32]{interaction: lambda, t: t, x: x, work: work, out: out})
	return err
}

// WilsonGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func WilsonGibbsExcessF32(lambda *activity.Interaction[float32], t float32, x []float32) (float32, error) {
	var out [1]float32
	err := execute(5, request[float32]{interaction: lambda, t: t, x: x, out: out[:]})
	return out[0], err
}

// NrtlLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func NrtlLnGammaF32(tau *activity.Interaction[float32], alpha []float32, t float32, x []float32, work []float64, out []float32) error {
	err := execute(6, request[float32]{interaction: tau, p: alpha, t: t, x: x, work: work, out: out})
	return err
}

// NrtlGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func NrtlGibbsExcessF32(tau *activity.Interaction[float32], alpha []float32, t float32, x []float32) (float32, error) {
	var out [1]float32
	err := execute(7, request[float32]{interaction: tau, p: alpha, t: t, x: x, out: out[:]})
	return out[0], err
}

// UniquacLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func UniquacLnGammaF32(r, q []float32, tau *activity.Interaction[float32], t float32, x []float32, work []float64, out []float32) error {
	err := execute(8, request[float32]{interaction: tau, p: r, q: q, t: t, x: x, work: work, out: out})
	return err
}

// UniquacGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func UniquacGibbsExcessF32(r, q []float32, tau *activity.Interaction[float32], t float32, x []float32) (float32, error) {
	var out [1]float32
	err := execute(9, request[float32]{interaction: tau, p: r, q: q, t: t, x: x, out: out[:]})
	return out[0], err
}

// RegularLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func RegularLnGammaF32(v, delta []float32, t float32, x, out []float32) error {
	err := execute(10, request[float32]{p: v, q: delta, t: t, x: x, out: out})
	return err
}

// RegularGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func RegularGibbsExcessF32(v, delta []float32, t float32, x []float32) (float32, error) {
	var out [1]float32
	err := execute(11, request[float32]{p: v, q: delta, t: t, x: x, out: out[:]})
	return out[0], err
}

// RegularFloryHugginsLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func RegularFloryHugginsLnGammaF32(v, delta []float32, t float32, x, out []float32) error {
	err := execute(12, request[float32]{p: v, q: delta, t: t, x: x, out: out})
	return err
}

// RegularFloryHugginsGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func RegularFloryHugginsGibbsExcessF32(v, delta []float32, t float32, x []float32) (float32, error) {
	var out [1]float32
	err := execute(13, request[float32]{p: v, q: delta, t: t, x: x, out: out[:]})
	return out[0], err
}

// UnifacLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func UnifacLnGammaF32(groups *activity.Groups[float32], psi *activity.Interaction[float32], t float32, x []float32, work []float64, out []float32) error {
	err := execute(14, request[float32]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out})
	return err
}

// UnifacGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func UnifacGibbsExcessF32(groups *activity.Groups[float32], psi *activity.Interaction[float32], t float32, x []float32, work []float64) (float32, error) {
	var out [1]float32
	err := execute(15, request[float32]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out[:]})
	return out[0], err
}

// UnifacDortmundLnGammaF32 calls the corresponding Rust model; units and errors match activity.
func UnifacDortmundLnGammaF32(groups *activity.Groups[float32], psi *activity.Interaction[float32], t float32, x []float32, work []float64, out []float32) error {
	err := execute(16, request[float32]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out})
	return err
}

// UnifacDortmundGibbsExcessF32 calls the corresponding Rust model; units and errors match activity.
func UnifacDortmundGibbsExcessF32(groups *activity.Groups[float32], psi *activity.Interaction[float32], t float32, x []float32, work []float64) (float32, error) {
	var out [1]float32
	err := execute(17, request[float32]{groups: groups, interaction: psi, t: t, x: x, work: work, out: out[:]})
	return out[0], err
}
