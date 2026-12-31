!> Fortran binding of ricemath-activity: the C library through iso_c_binding.
module ricemath_activity
    use, intrinsic :: iso_c_binding
    implicit none
    public

    private :: point, point_f32, c_library_version, c_kind_name, c_strlen

    integer(c_int), parameter :: RM_ACTIVITY_OK = 0
    integer(c_int), parameter :: RM_ACTIVITY_INVALID_INPUT = 1
    integer(c_int), parameter :: RM_ACTIVITY_NO_VALUE = 2
    integer(c_int), parameter :: RM_ACTIVITY_NOT_CONVERGED = 3
    integer(c_int), parameter :: RM_ACTIVITY_NULL_POINTER = 4
    integer(c_int), parameter :: RM_ACTIVITY_PANIC = 5
    integer(c_int), parameter :: RM_ACTIVITY_UNKNOWN_ERROR = 6
    integer(c_int), parameter :: RM_ACTIVITY_WILSON_WORK = 1
    integer(c_int), parameter :: RM_ACTIVITY_NRTL_WORK = 2
    integer(c_int), parameter :: RM_ACTIVITY_UNIQUAC_WORK = 1
    integer(c_int), parameter :: RM_ACTIVITY_DETAIL_EXPECTED = 1
    integer(c_int), parameter :: RM_ACTIVITY_DETAIL_FOUND = 2
    integer(c_int), parameter :: RM_ACTIVITY_DETAIL_INDEX = 4
    integer(c_int), parameter :: RM_ACTIVITY_DETAIL_EXPECTED_VALUE = 8
    integer(c_int), parameter :: RM_ACTIVITY_DETAIL_FOUND_VALUE = 16
    real(c_double), parameter :: RM_ACTIVITY_GAS_CONSTANT = 8.31446261815324_c_double

    type, bind(c) :: rm_activity_error_detail
        integer(c_int32_t) :: code = 0
        integer(c_int32_t) :: set = 0
        integer(c_int64_t) :: expected = 0
        integer(c_int64_t) :: found = 0
        integer(c_int64_t) :: index = 0
        real(c_double) :: expected_value = 0
        real(c_double) :: found_value = 0
        character(kind=c_char) :: field(32)
        character(kind=c_char) :: reason(128)
    end type rm_activity_error_detail
    type, bind(c) :: rm_activity_interaction
        integer(c_size_t) :: n = 0
        type(c_ptr) :: a = c_null_ptr
        integer(c_size_t) :: a_len = 0
        type(c_ptr) :: b = c_null_ptr
        integer(c_size_t) :: b_len = 0
        type(c_ptr) :: e = c_null_ptr
        integer(c_size_t) :: e_len = 0
        type(c_ptr) :: f = c_null_ptr
        integer(c_size_t) :: f_len = 0
    end type rm_activity_interaction
    type, bind(c) :: rm_activity_interaction_f32
        integer(c_size_t) :: n = 0
        type(c_ptr) :: a = c_null_ptr
        integer(c_size_t) :: a_len = 0
        type(c_ptr) :: b = c_null_ptr
        integer(c_size_t) :: b_len = 0
        type(c_ptr) :: e = c_null_ptr
        integer(c_size_t) :: e_len = 0
        type(c_ptr) :: f = c_null_ptr
        integer(c_size_t) :: f_len = 0
    end type rm_activity_interaction_f32
    type, bind(c) :: rm_activity_nrtl
        type(rm_activity_interaction) :: tau
        type(c_ptr) :: alpha = c_null_ptr
        integer(c_size_t) :: alpha_len = 0
    end type rm_activity_nrtl
    type, bind(c) :: rm_activity_nrtl_f32
        type(rm_activity_interaction_f32) :: tau
        type(c_ptr) :: alpha = c_null_ptr
        integer(c_size_t) :: alpha_len = 0
    end type rm_activity_nrtl_f32
    type, bind(c) :: rm_activity_uniquac
        type(rm_activity_interaction) :: tau
        type(c_ptr) :: r = c_null_ptr
        integer(c_size_t) :: r_len = 0
        type(c_ptr) :: q = c_null_ptr
        integer(c_size_t) :: q_len = 0
    end type rm_activity_uniquac
    type, bind(c) :: rm_activity_uniquac_f32
        type(rm_activity_interaction_f32) :: tau
        type(c_ptr) :: r = c_null_ptr
        integer(c_size_t) :: r_len = 0
        type(c_ptr) :: q = c_null_ptr
        integer(c_size_t) :: q_len = 0
    end type rm_activity_uniquac_f32
    type, bind(c) :: rm_activity_regular
        type(c_ptr) :: v = c_null_ptr
        integer(c_size_t) :: v_len = 0
        type(c_ptr) :: delta = c_null_ptr
        integer(c_size_t) :: delta_len = 0
    end type rm_activity_regular
    type, bind(c) :: rm_activity_regular_f32
        type(c_ptr) :: v = c_null_ptr
        integer(c_size_t) :: v_len = 0
        type(c_ptr) :: delta = c_null_ptr
        integer(c_size_t) :: delta_len = 0
    end type rm_activity_regular_f32
    type, bind(c) :: rm_activity_groups
        integer(c_size_t) :: n = 0
        integer(c_size_t) :: m = 0
        type(c_ptr) :: r = c_null_ptr
        integer(c_size_t) :: r_len = 0
        type(c_ptr) :: q = c_null_ptr
        integer(c_size_t) :: q_len = 0
        type(c_ptr) :: main = c_null_ptr
        integer(c_size_t) :: main_len = 0
        type(c_ptr) :: nu = c_null_ptr
        integer(c_size_t) :: nu_len = 0
    end type rm_activity_groups
    type, bind(c) :: rm_activity_groups_f32
        integer(c_size_t) :: n = 0
        integer(c_size_t) :: m = 0
        type(c_ptr) :: r = c_null_ptr
        integer(c_size_t) :: r_len = 0
        type(c_ptr) :: q = c_null_ptr
        integer(c_size_t) :: q_len = 0
        type(c_ptr) :: main = c_null_ptr
        integer(c_size_t) :: main_len = 0
        type(c_ptr) :: nu = c_null_ptr
        integer(c_size_t) :: nu_len = 0
    end type rm_activity_groups_f32
    type, bind(c) :: rm_activity_unifac
        type(rm_activity_groups) :: groups
        type(rm_activity_interaction) :: psi
    end type rm_activity_unifac
    type, bind(c) :: rm_activity_unifac_f32
        type(rm_activity_groups_f32) :: groups
        type(rm_activity_interaction_f32) :: psi
    end type rm_activity_unifac_f32

    !> BEGIN GENERATED types (tools/uncertain/gen_fortran_uncertain.py)
    !> A measured number: a value and its standard deviation (same unit as the value).
    type :: measured
        real(c_double) :: value = 0.0_c_double
        real(c_double) :: std_dev = 0.0_c_double
    end type measured

    !> The result of an uncertain call: values, standard deviations, notes, gradient.
    !> note(k) is 0, or kind + 256 * (input position + 1); kind 1 is near_limit,
    !> kind 2 is unavailable (value and std_dev are NaN).
    type :: uncertain_result
        integer :: n_out = 0
        integer :: n_in = 0
        real(c_double) :: value(2) = 0.0_c_double
        real(c_double) :: std_dev(2) = 0.0_c_double
        integer(c_int32_t) :: note(2) = 0_c_int32_t
        real(c_double) :: grad(2, 10) = 0.0_c_double
    end type uncertain_result

    integer(c_int), parameter :: RM_ACTIVITY_BAD_STD_DEV = 7
    integer(c_int), parameter :: RM_ACTIVITY_BAD_CORRELATION = 8
    integer(c_int), parameter :: RM_ACTIVITY_UNAVAILABLE = 9
    integer(c_int32_t), parameter :: RM_ACTIVITY_NOTE_NEAR_LIMIT = 1
    integer(c_int32_t), parameter :: RM_ACTIVITY_NOTE_UNAVAILABLE = 2

    !> END GENERATED types
    abstract interface
        !> Writes n logarithms and returns 0, or returns NaN on failure.
        function rm_activity_callback(x, n, ln_gamma) result(status) bind(c)
            import
            integer(c_size_t), value :: n
            real(c_double), intent(in) :: x(n)
            real(c_double), intent(out) :: ln_gamma(n)
            real(c_double) :: status
        end function rm_activity_callback

        function rm_activity_callback_f32(x, n, ln_gamma) result(status) bind(c)
            import
            integer(c_size_t), value :: n
            real(c_float), intent(in) :: x(n)
            real(c_float), intent(out) :: ln_gamma(n)
            real(c_float) :: status
        end function rm_activity_callback_f32
    end interface

    interface
        !> The kind of an error code.
        function error_kind(code) result(kind) bind(c, name="rm_activity_error_kind")
            import
            integer(c_int32_t), value :: code
            integer(c_int32_t) :: kind
        end function error_kind

        function c_kind_name(kind) result(text) bind(c, name="rm_activity_error_kind_name")
            import
            integer(c_int32_t), value :: kind
            type(c_ptr) :: text
        end function c_kind_name

        function c_library_version() result(text) bind(c, name="rm_activity_version")
            import
            type(c_ptr) :: text
        end function c_library_version

        pure function c_strlen(text) result(length) bind(c, name="strlen")
            import
            type(c_ptr), value :: text
            integer(c_size_t) :: length
        end function c_strlen

        function margules_ln_gamma(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_ln_gamma")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_ln_gamma

        function margules_ln_gamma_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_ln_gamma_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_ln_gamma_f32

        function margules_gibbs_excess(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_gibbs_excess")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_gibbs_excess

        function margules_gibbs_excess_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_gibbs_excess_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_gibbs_excess_f32

        function van_laar_ln_gamma(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_ln_gamma")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_ln_gamma

        function van_laar_ln_gamma_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_ln_gamma_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_ln_gamma_f32

        function van_laar_gibbs_excess(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_gibbs_excess")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_gibbs_excess

        function van_laar_gibbs_excess_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_gibbs_excess_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_gibbs_excess_f32

        function wilson_ln_gamma(lambda, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_wilson_ln_gamma")
            import
            type(rm_activity_interaction), intent(in) :: lambda
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_ln_gamma

        function wilson_ln_gamma_f32(lambda, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_wilson_ln_gamma_f32")
            import
            type(rm_activity_interaction_f32), intent(in) :: lambda
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_ln_gamma_f32

        function wilson_gibbs_excess(lambda, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_wilson_gibbs_excess")
            import
            type(rm_activity_interaction), intent(in) :: lambda
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_gibbs_excess

        function wilson_gibbs_excess_f32(lambda, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_wilson_gibbs_excess_f32")
            import
            type(rm_activity_interaction_f32), intent(in) :: lambda
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_gibbs_excess_f32

        function nrtl_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail) result(code) &
            bind(c, name="rm_activity_nrtl_ln_gamma")
            import
            type(rm_activity_nrtl), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_ln_gamma

        function nrtl_ln_gamma_f32(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_nrtl_ln_gamma_f32")
            import
            type(rm_activity_nrtl_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_ln_gamma_f32

        function nrtl_gibbs_excess(model, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_nrtl_gibbs_excess")
            import
            type(rm_activity_nrtl), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_gibbs_excess

        function nrtl_gibbs_excess_f32(model, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_nrtl_gibbs_excess_f32")
            import
            type(rm_activity_nrtl_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_gibbs_excess_f32

        function uniquac_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_uniquac_ln_gamma")
            import
            type(rm_activity_uniquac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_ln_gamma

        function uniquac_ln_gamma_f32(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_uniquac_ln_gamma_f32")
            import
            type(rm_activity_uniquac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_ln_gamma_f32

        function uniquac_gibbs_excess(model, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_uniquac_gibbs_excess")
            import
            type(rm_activity_uniquac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_gibbs_excess

        function uniquac_gibbs_excess_f32(model, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_uniquac_gibbs_excess_f32")
            import
            type(rm_activity_uniquac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_gibbs_excess_f32

        function regular_ln_gamma(model, t, x, x_len, out, out_len, detail) result(code) bind(c, &
            name="rm_activity_regular_ln_gamma")
            import
            type(rm_activity_regular), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_ln_gamma

        function regular_ln_gamma_f32(model, t, x, x_len, out, out_len, detail) result(code) bind(c, &
            name="rm_activity_regular_ln_gamma_f32")
            import
            type(rm_activity_regular_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_ln_gamma_f32

        function regular_gibbs_excess(model, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_regular_gibbs_excess")
            import
            type(rm_activity_regular), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_gibbs_excess

        function regular_gibbs_excess_f32(model, t, x, x_len, out, detail) result(code) bind(c, &
            name="rm_activity_regular_gibbs_excess_f32")
            import
            type(rm_activity_regular_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_gibbs_excess_f32

        function regular_flory_huggins_ln_gamma(model, t, x, x_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_regular_flory_huggins_ln_gamma")
            import
            type(rm_activity_regular), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_flory_huggins_ln_gamma

        function regular_flory_huggins_ln_gamma_f32(model, t, x, x_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_regular_flory_huggins_ln_gamma_f32")
            import
            type(rm_activity_regular_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_flory_huggins_ln_gamma_f32

        function regular_flory_huggins_gibbs_excess(model, t, x, x_len, out, detail) result(code) &
            bind(c, name="rm_activity_regular_flory_huggins_gibbs_excess")
            import
            type(rm_activity_regular), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_flory_huggins_gibbs_excess

        function regular_flory_huggins_gibbs_excess_f32(model, t, x, x_len, out, detail) result(code) &
            bind(c, name="rm_activity_regular_flory_huggins_gibbs_excess_f32")
            import
            type(rm_activity_regular_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_flory_huggins_gibbs_excess_f32

        function unifac_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_ln_gamma")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_ln_gamma

        function unifac_ln_gamma_f32(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_ln_gamma_f32")
            import
            type(rm_activity_unifac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_ln_gamma_f32

        function unifac_gibbs_excess(model, t, x, x_len, work, work_len, out, detail) result(code) &
            bind(c, name="rm_activity_unifac_gibbs_excess")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_gibbs_excess

        function unifac_gibbs_excess_f32(model, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_unifac_gibbs_excess_f32")
            import
            type(rm_activity_unifac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_gibbs_excess_f32

        function unifac_dortmund_ln_gamma(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_dortmund_ln_gamma")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_ln_gamma

        function unifac_dortmund_ln_gamma_f32(model, t, x, x_len, work, work_len, out, out_len, &
            detail) result(code) bind(c, name="rm_activity_unifac_dortmund_ln_gamma_f32")
            import
            type(rm_activity_unifac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_ln_gamma_f32

        function unifac_dortmund_gibbs_excess(model, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_unifac_dortmund_gibbs_excess")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_gibbs_excess

        function unifac_dortmund_gibbs_excess_f32(model, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_unifac_dortmund_gibbs_excess_f32")
            import
            type(rm_activity_unifac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_gibbs_excess_f32

        function unifac_ln_gamma_dt(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_ln_gamma_dt")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_ln_gamma_dt

        function unifac_excess_enthalpy(model, t, x, x_len, work, work_len, out, detail) result(code) &
            bind(c, name="rm_activity_unifac_excess_enthalpy")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_excess_enthalpy

        function unifac_ln_gamma_dn(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_ln_gamma_dn")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_ln_gamma_dn

        function unifac_dortmund_ln_gamma_dt(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_dortmund_ln_gamma_dt")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_ln_gamma_dt

        function unifac_dortmund_excess_enthalpy(model, t, x, x_len, work, work_len, out, detail) result(code) &
            bind(c, name="rm_activity_unifac_dortmund_excess_enthalpy")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_excess_enthalpy

        function unifac_dortmund_ln_gamma_dn(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_unifac_dortmund_ln_gamma_dn")
            import
            type(rm_activity_unifac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dortmund_ln_gamma_dn

        function unifac_dt_work_len(g, out, detail) result(code) bind(c, &
            name="rm_activity_unifac_dt_work_len")
            import
            integer(c_size_t), value :: g
            integer(c_size_t), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dt_work_len

        function unifac_dn_work_len(g, out, detail) result(code) bind(c, &
            name="rm_activity_unifac_dn_work_len")
            import
            integer(c_size_t), value :: g
            integer(c_size_t), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_dn_work_len

        function unifac_work_len(n, g, out, detail) result(code) bind(c, &
            name="rm_activity_unifac_work_len")
            import
            integer(c_size_t), value :: n
            integer(c_size_t), value :: g
            integer(c_size_t), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function unifac_work_len

        function margules_ln_gamma_dx(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_ln_gamma_dx")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_ln_gamma_dx

        function margules_ln_gamma_dx_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_ln_gamma_dx_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_ln_gamma_dx_f32

        function margules_stability(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_stability")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_stability

        function margules_stability_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_margules_stability_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function margules_stability_f32

        function van_laar_ln_gamma_dx(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_ln_gamma_dx")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_ln_gamma_dx

        function van_laar_ln_gamma_dx_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_ln_gamma_dx_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_ln_gamma_dx_f32

        function van_laar_stability(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_stability")
            import
            real(c_double), value :: a12
            real(c_double), value :: a21
            real(c_double), value :: x1
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_stability

        function van_laar_stability_f32(a12, a21, x1, out, detail) result(code) bind(c, &
            name="rm_activity_van_laar_stability_f32")
            import
            real(c_float), value :: a12
            real(c_float), value :: a21
            real(c_float), value :: x1
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function van_laar_stability_f32

        function nrtl_ln_gamma_dn(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_nrtl_ln_gamma_dn")
            import
            type(rm_activity_nrtl), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_ln_gamma_dn

        function nrtl_ln_gamma_dn_f32(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_nrtl_ln_gamma_dn_f32")
            import
            type(rm_activity_nrtl_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_ln_gamma_dn_f32

        function regular_ln_gamma_dn(model, t, x, x_len, out, out_len, detail) result(code) bind(c, &
            name="rm_activity_regular_ln_gamma_dn")
            import
            type(rm_activity_regular), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_ln_gamma_dn

        function regular_ln_gamma_dn_f32(model, t, x, x_len, out, out_len, detail) result(code) &
            bind(c, name="rm_activity_regular_ln_gamma_dn_f32")
            import
            type(rm_activity_regular_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_ln_gamma_dn_f32

        function regular_flory_huggins_ln_gamma_dn(model, t, x, x_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_regular_flory_huggins_ln_gamma_dn")
            import
            type(rm_activity_regular), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_flory_huggins_ln_gamma_dn

        function regular_flory_huggins_ln_gamma_dn_f32(model, t, x, x_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_regular_flory_huggins_ln_gamma_dn_f32")
            import
            type(rm_activity_regular_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function regular_flory_huggins_ln_gamma_dn_f32

        function uniquac_ln_gamma_dn(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_uniquac_ln_gamma_dn")
            import
            type(rm_activity_uniquac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_ln_gamma_dn

        function uniquac_ln_gamma_dn_f32(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_uniquac_ln_gamma_dn_f32")
            import
            type(rm_activity_uniquac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_ln_gamma_dn_f32

        function bubble_pressure(psat, psat_len, x, x_len, ln_gamma, y, y_len, out, detail) &
            result(code) bind(c, name="rm_activity_bubble_pressure")
            import
            real(c_double), intent(in) :: psat(*)
            integer(c_size_t), value :: psat_len
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            type(c_funptr), value :: ln_gamma
            real(c_double), intent(inout) :: y(*)
            integer(c_size_t), value :: y_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function bubble_pressure

        function bubble_pressure_f32(psat, psat_len, x, x_len, ln_gamma, y, y_len, out, detail) &
            result(code) bind(c, name="rm_activity_bubble_pressure_f32")
            import
            real(c_float), intent(in) :: psat(*)
            integer(c_size_t), value :: psat_len
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            type(c_funptr), value :: ln_gamma
            real(c_float), intent(inout) :: y(*)
            integer(c_size_t), value :: y_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function bubble_pressure_f32

        function dew_pressure(psat, psat_len, y, y_len, ln_gamma, work, work_len, x, x_len, out, &
            detail) result(code) bind(c, name="rm_activity_dew_pressure")
            import
            real(c_double), intent(in) :: psat(*)
            integer(c_size_t), value :: psat_len
            real(c_double), intent(in) :: y(*)
            integer(c_size_t), value :: y_len
            type(c_funptr), value :: ln_gamma
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function dew_pressure

        function dew_pressure_f32(psat, psat_len, y, y_len, ln_gamma, work, work_len, x, x_len, out, &
            detail) result(code) bind(c, name="rm_activity_dew_pressure_f32")
            import
            real(c_float), intent(in) :: psat(*)
            integer(c_size_t), value :: psat_len
            real(c_float), intent(in) :: y(*)
            integer(c_size_t), value :: y_len
            type(c_funptr), value :: ln_gamma
            real(c_float), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function dew_pressure_f32

        function dhll_ln_gamma(a, z_plus, z_minus, ionic_strength, out, detail) result(code) bind(c, &
            name="rm_activity_dhll_ln_gamma")
            import
            real(c_double), value :: a
            real(c_double), value :: z_plus
            real(c_double), value :: z_minus
            real(c_double), value :: ionic_strength
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function dhll_ln_gamma

        function dhll_ln_gamma_f32(a, z_plus, z_minus, ionic_strength, out, detail) result(code) &
            bind(c, name="rm_activity_dhll_ln_gamma_f32")
            import
            real(c_float), value :: a
            real(c_float), value :: z_plus
            real(c_float), value :: z_minus
            real(c_float), value :: ionic_strength
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function dhll_ln_gamma_f32

        function edh_ln_gamma(a, ba, z_plus, z_minus, ionic_strength, out, detail) result(code) &
            bind(c, name="rm_activity_edh_ln_gamma")
            import
            real(c_double), value :: a
            real(c_double), value :: ba
            real(c_double), value :: z_plus
            real(c_double), value :: z_minus
            real(c_double), value :: ionic_strength
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function edh_ln_gamma

        function edh_ln_gamma_f32(a, ba, z_plus, z_minus, ionic_strength, out, detail) result(code) &
            bind(c, name="rm_activity_edh_ln_gamma_f32")
            import
            real(c_float), value :: a
            real(c_float), value :: ba
            real(c_float), value :: z_plus
            real(c_float), value :: z_minus
            real(c_float), value :: ionic_strength
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function edh_ln_gamma_f32

        function davies_ln_gamma(a, z_plus, z_minus, ionic_strength, out, detail) result(code) &
            bind(c, name="rm_activity_davies_ln_gamma")
            import
            real(c_double), value :: a
            real(c_double), value :: z_plus
            real(c_double), value :: z_minus
            real(c_double), value :: ionic_strength
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function davies_ln_gamma

        function davies_ln_gamma_f32(a, z_plus, z_minus, ionic_strength, out, detail) result(code) &
            bind(c, name="rm_activity_davies_ln_gamma_f32")
            import
            real(c_float), value :: a
            real(c_float), value :: z_plus
            real(c_float), value :: z_minus
            real(c_float), value :: ionic_strength
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function davies_ln_gamma_f32

        function pitzer_ln_gamma(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, &
            out, detail) result(code) bind(c, name="rm_activity_pitzer_ln_gamma")
            import
            real(c_double), value :: a_phi
            real(c_double), value :: beta0
            real(c_double), value :: beta1
            real(c_double), value :: c_phi
            real(c_double), value :: alpha
            real(c_double), value :: z_m
            real(c_double), value :: z_x
            real(c_double), value :: nu_m
            real(c_double), value :: nu_x
            real(c_double), value :: molality
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function pitzer_ln_gamma

        function pitzer_ln_gamma_f32(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, &
            molality, out, detail) result(code) bind(c, name="rm_activity_pitzer_ln_gamma_f32")
            import
            real(c_float), value :: a_phi
            real(c_float), value :: beta0
            real(c_float), value :: beta1
            real(c_float), value :: c_phi
            real(c_float), value :: alpha
            real(c_float), value :: z_m
            real(c_float), value :: z_x
            real(c_float), value :: nu_m
            real(c_float), value :: nu_x
            real(c_float), value :: molality
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function pitzer_ln_gamma_f32

        function pitzer_osmotic_coefficient(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, &
            molality, out, detail) result(code) bind(c, &
            name="rm_activity_pitzer_osmotic_coefficient")
            import
            real(c_double), value :: a_phi
            real(c_double), value :: beta0
            real(c_double), value :: beta1
            real(c_double), value :: c_phi
            real(c_double), value :: alpha
            real(c_double), value :: z_m
            real(c_double), value :: z_x
            real(c_double), value :: nu_m
            real(c_double), value :: nu_x
            real(c_double), value :: molality
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function pitzer_osmotic_coefficient

        function pitzer_osmotic_coefficient_f32(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, &
            nu_x, molality, out, detail) result(code) bind(c, &
            name="rm_activity_pitzer_osmotic_coefficient_f32")
            import
            real(c_float), value :: a_phi
            real(c_float), value :: beta0
            real(c_float), value :: beta1
            real(c_float), value :: c_phi
            real(c_float), value :: alpha
            real(c_float), value :: z_m
            real(c_float), value :: z_x
            real(c_float), value :: nu_m
            real(c_float), value :: nu_x
            real(c_float), value :: molality
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function pitzer_osmotic_coefficient_f32

        function wilson_ln_gamma_dt(lambda, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_wilson_ln_gamma_dt")
            import
            type(rm_activity_interaction), intent(in) :: lambda
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_ln_gamma_dt

        function wilson_ln_gamma_dt_f32(lambda, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_wilson_ln_gamma_dt_f32")
            import
            type(rm_activity_interaction_f32), intent(in) :: lambda
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_ln_gamma_dt_f32

        function wilson_ln_gamma_dn(lambda, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_wilson_ln_gamma_dn")
            import
            type(rm_activity_interaction), intent(in) :: lambda
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_ln_gamma_dn

        function wilson_ln_gamma_dn_f32(lambda, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_wilson_ln_gamma_dn_f32")
            import
            type(rm_activity_interaction_f32), intent(in) :: lambda
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_ln_gamma_dn_f32

        function wilson_excess_enthalpy(lambda, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_wilson_excess_enthalpy")
            import
            type(rm_activity_interaction), intent(in) :: lambda
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_excess_enthalpy

        function wilson_excess_enthalpy_f32(lambda, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_wilson_excess_enthalpy_f32")
            import
            type(rm_activity_interaction_f32), intent(in) :: lambda
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function wilson_excess_enthalpy_f32

        function nrtl_ln_gamma_dt(model, t, x, x_len, alpha_dt, alpha_dt_len, work, work_len, out, &
            out_len, detail) result(code) bind(c, name="rm_activity_nrtl_ln_gamma_dt")
            import
            type(rm_activity_nrtl), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(in) :: alpha_dt(*)
            integer(c_size_t), value :: alpha_dt_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_ln_gamma_dt

        function nrtl_ln_gamma_dt_f32(model, t, x, x_len, alpha_dt, alpha_dt_len, work, work_len, out, &
            out_len, detail) result(code) bind(c, name="rm_activity_nrtl_ln_gamma_dt_f32")
            import
            type(rm_activity_nrtl_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(in) :: alpha_dt(*)
            integer(c_size_t), value :: alpha_dt_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_ln_gamma_dt_f32

        function nrtl_excess_enthalpy(model, t, x, x_len, alpha_dt, alpha_dt_len, work, work_len, out, &
            detail) result(code) bind(c, name="rm_activity_nrtl_excess_enthalpy")
            import
            type(rm_activity_nrtl), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(in) :: alpha_dt(*)
            integer(c_size_t), value :: alpha_dt_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_excess_enthalpy

        function nrtl_excess_enthalpy_f32(model, t, x, x_len, alpha_dt, alpha_dt_len, work, work_len, &
            out, detail) result(code) bind(c, name="rm_activity_nrtl_excess_enthalpy_f32")
            import
            type(rm_activity_nrtl_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_float), intent(in) :: alpha_dt(*)
            integer(c_size_t), value :: alpha_dt_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function nrtl_excess_enthalpy_f32

        function uniquac_ln_gamma_dt(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_uniquac_ln_gamma_dt")
            import
            type(rm_activity_uniquac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_ln_gamma_dt

        function uniquac_ln_gamma_dt_f32(model, t, x, x_len, work, work_len, out, out_len, detail) &
            result(code) bind(c, name="rm_activity_uniquac_ln_gamma_dt_f32")
            import
            type(rm_activity_uniquac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out(*)
            integer(c_size_t), value :: out_len
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_ln_gamma_dt_f32

        function uniquac_excess_enthalpy(model, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_uniquac_excess_enthalpy")
            import
            type(rm_activity_uniquac), intent(in) :: model
            real(c_double), value :: t
            real(c_double), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_double), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_excess_enthalpy

        function uniquac_excess_enthalpy_f32(model, t, x, x_len, work, work_len, out, detail) &
            result(code) bind(c, name="rm_activity_uniquac_excess_enthalpy_f32")
            import
            type(rm_activity_uniquac_f32), intent(in) :: model
            real(c_float), value :: t
            real(c_float), intent(in) :: x(*)
            integer(c_size_t), value :: x_len
            real(c_double), intent(inout) :: work(*)
            integer(c_size_t), value :: work_len
            real(c_float), intent(inout) :: out
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function uniquac_excess_enthalpy_f32
    end interface
    !> BEGIN GENERATED decls (tools/uncertain/gen_fortran_uncertain.py)
    interface
        function c_note_text(note) result(text) bind(c, name="rm_activity_note_text")
            import
            integer(c_int32_t), value :: note
            type(c_ptr) :: text
        end function c_note_text
    end interface

    interface
        function c_margules_ln_gamma_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_margules_ln_gamma_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_margules_ln_gamma_propagate
    end interface
    interface margules_ln_gamma
        procedure margules_ln_gamma
        module procedure margules_ln_gamma_u
    end interface margules_ln_gamma

    interface
        function c_margules_gibbs_excess_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_margules_gibbs_excess_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_margules_gibbs_excess_propagate
    end interface
    interface margules_gibbs_excess
        procedure margules_gibbs_excess
        module procedure margules_gibbs_excess_u
    end interface margules_gibbs_excess

    interface
        function c_margules_ln_gamma_dx_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_margules_ln_gamma_dx_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_margules_ln_gamma_dx_propagate
    end interface
    interface margules_ln_gamma_dx
        procedure margules_ln_gamma_dx
        module procedure margules_ln_gamma_dx_u
    end interface margules_ln_gamma_dx

    interface
        function c_margules_stability_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_margules_stability_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_margules_stability_propagate
    end interface
    interface margules_stability
        procedure margules_stability
        module procedure margules_stability_u
    end interface margules_stability

    interface
        function c_van_laar_ln_gamma_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_van_laar_ln_gamma_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_van_laar_ln_gamma_propagate
    end interface
    interface van_laar_ln_gamma
        procedure van_laar_ln_gamma
        module procedure van_laar_ln_gamma_u
    end interface van_laar_ln_gamma

    interface
        function c_van_laar_gibbs_excess_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_van_laar_gibbs_excess_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_van_laar_gibbs_excess_propagate
    end interface
    interface van_laar_gibbs_excess
        procedure van_laar_gibbs_excess
        module procedure van_laar_gibbs_excess_u
    end interface van_laar_gibbs_excess

    interface
        function c_van_laar_ln_gamma_dx_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_van_laar_ln_gamma_dx_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_van_laar_ln_gamma_dx_propagate
    end interface
    interface van_laar_ln_gamma_dx
        procedure van_laar_ln_gamma_dx
        module procedure van_laar_ln_gamma_dx_u
    end interface van_laar_ln_gamma_dx

    interface
        function c_van_laar_stability_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_van_laar_stability_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_van_laar_stability_propagate
    end interface
    interface van_laar_stability
        procedure van_laar_stability
        module procedure van_laar_stability_u
    end interface van_laar_stability

    interface
        function c_dhll_ln_gamma_propagate(value, std_dev, z_plus, z_minus, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_dhll_ln_gamma_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            real(c_double), value :: z_plus
            real(c_double), value :: z_minus
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_dhll_ln_gamma_propagate
    end interface
    interface dhll_ln_gamma
        procedure dhll_ln_gamma
        module procedure dhll_ln_gamma_u
    end interface dhll_ln_gamma

    interface
        function c_edh_ln_gamma_propagate(value, std_dev, z_plus, z_minus, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_edh_ln_gamma_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            real(c_double), value :: z_plus
            real(c_double), value :: z_minus
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_edh_ln_gamma_propagate
    end interface
    interface edh_ln_gamma
        procedure edh_ln_gamma
        module procedure edh_ln_gamma_u
    end interface edh_ln_gamma

    interface
        function c_davies_ln_gamma_propagate(value, std_dev, z_plus, z_minus, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_davies_ln_gamma_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            real(c_double), value :: z_plus
            real(c_double), value :: z_minus
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_davies_ln_gamma_propagate
    end interface
    interface davies_ln_gamma
        procedure davies_ln_gamma
        module procedure davies_ln_gamma_u
    end interface davies_ln_gamma

    interface
        function c_pitzer_ln_gamma_propagate(value, std_dev, z_m, z_x, nu_m, nu_x, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_pitzer_ln_gamma_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            real(c_double), value :: z_m
            real(c_double), value :: z_x
            real(c_double), value :: nu_m
            real(c_double), value :: nu_x
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_pitzer_ln_gamma_propagate
    end interface
    interface pitzer_ln_gamma
        procedure pitzer_ln_gamma
        module procedure pitzer_ln_gamma_u
    end interface pitzer_ln_gamma

    interface
        function c_pitzer_osmotic_coefficient_propagate(value, std_dev, z_m, z_x, nu_m, nu_x, corr, out_value, out_std_dev, out_note, out_grad, detail) result(code) &
            bind(c, name="rm_activity_pitzer_osmotic_coefficient_propagate")
            import
            real(c_double), intent(in) :: value(*)
            real(c_double), intent(in) :: std_dev(*)
            real(c_double), value :: z_m
            real(c_double), value :: z_x
            real(c_double), value :: nu_m
            real(c_double), value :: nu_x
            type(c_ptr), value :: corr
            real(c_double), intent(out) :: out_value(*)
            real(c_double), intent(out) :: out_std_dev(*)
            integer(c_int32_t), intent(out) :: out_note(*)
            real(c_double), intent(out) :: out_grad(*)
            type(rm_activity_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function c_pitzer_osmotic_coefficient_propagate
    end interface
    interface pitzer_osmotic_coefficient
        procedure pitzer_osmotic_coefficient
        module procedure pitzer_osmotic_coefficient_u
    end interface pitzer_osmotic_coefficient

    !> END GENERATED decls

contains

    !> The version of the C library.
    function library_version() result(text)
        character(len=:), allocatable :: text

        text = pointer_text(c_library_version())
    end function library_version

    !> The name of an error kind, such as invalid_input.
    function error_kind_name(kind) result(text)
        integer(c_int32_t), intent(in) :: kind
        character(len=:), allocatable :: text

        text = pointer_text(c_kind_name(kind))
    end function error_kind_name

    !> The text of a field or reason of an error detail.
    function detail_text(chars) result(text)
        character(kind=c_char), intent(in) :: chars(:)
        character(len=:), allocatable :: text
        integer :: i

        text = ""
        do i = 1, size(chars)
            if (chars(i) == c_null_char) exit
            text = text // chars(i)
        end do
    end function detail_text

    function pointer_text(address) result(text)
        type(c_ptr), intent(in) :: address
        character(len=:), allocatable :: text
        character(kind=c_char), pointer :: chars(:)

        text = ""
        if (.not. c_associated(address)) return
        call c_f_pointer(address, chars, [c_strlen(address)])
        text = detail_text(chars)
    end function pointer_text

    !> A table of interaction numbers, n by n, row by row. Absent tables are zero.
    !> The result points at the arrays of the caller: keep them alive while you use it.
    function interaction_table(n, a, b, e, f) result(table)
        integer, intent(in) :: n
        real(c_double), intent(in), target, contiguous, optional :: a(:), b(:), e(:), f(:)
        type(rm_activity_interaction) :: table

        table%n = int(n, c_size_t)
        if (present(a)) call point(a, table%a, table%a_len)
        if (present(b)) call point(b, table%b, table%b_len)
        if (present(e)) call point(e, table%e, table%e_len)
        if (present(f)) call point(f, table%f, table%f_len)
    end function interaction_table

    !> The NRTL model: a table tau and the n by n numbers alpha.
    function nrtl_model(tau, alpha) result(model)
        type(rm_activity_interaction), intent(in) :: tau
        real(c_double), intent(in), target, contiguous :: alpha(:)
        type(rm_activity_nrtl) :: model

        model%tau = tau
        call point(alpha, model%alpha, model%alpha_len)
    end function nrtl_model

    !> The UNIQUAC model: a table tau, sizes r and surfaces q.
    function uniquac_model(tau, r, q) result(model)
        type(rm_activity_interaction), intent(in) :: tau
        real(c_double), intent(in), target, contiguous :: r(:), q(:)
        type(rm_activity_uniquac) :: model

        model%tau = tau
        call point(r, model%r, model%r_len)
        call point(q, model%q, model%q_len)
    end function uniquac_model

    !> The regular solution model: molar volumes v and solubility parameters delta.
    function regular_model(v, delta) result(model)
        real(c_double), intent(in), target, contiguous :: v(:), delta(:)
        type(rm_activity_regular) :: model

        call point(v, model%v, model%v_len)
        call point(delta, model%delta, model%delta_len)
    end function regular_model

    !> The groups of n molecules. main counts main groups from 0; nu is row by row.
    function unifac_groups(n, m, r, q, main, nu) result(groups)
        integer, intent(in) :: n, m
        real(c_double), intent(in), target, contiguous :: r(:), q(:), nu(:)
        integer(c_size_t), intent(in), target, contiguous :: main(:)
        type(rm_activity_groups) :: groups

        groups%n = int(n, c_size_t)
        groups%m = int(m, c_size_t)
        call point(r, groups%r, groups%r_len)
        call point(q, groups%q, groups%q_len)
        call point(nu, groups%nu, groups%nu_len)
        groups%main_len = size(main, kind=c_size_t)
        if (size(main) > 0) groups%main = c_loc(main(1))
    end function unifac_groups

    !> A UNIFAC model (original or Dortmund): groups and the table psi.
    function unifac_model(groups, psi) result(model)
        type(rm_activity_groups), intent(in) :: groups
        type(rm_activity_interaction), intent(in) :: psi
        type(rm_activity_unifac) :: model

        model%groups = groups
        model%psi = psi
    end function unifac_model

    subroutine point(values, address, length)
        real(c_double), intent(in), target, contiguous :: values(:)
        type(c_ptr), intent(out) :: address
        integer(c_size_t), intent(out) :: length

        length = size(values, kind=c_size_t)
        address = c_null_ptr
        if (size(values) > 0) address = c_loc(values(1))
    end subroutine point

    !> A table of interaction numbers, n by n, row by row. Absent tables are zero.
    !> The result points at the arrays of the caller: keep them alive while you use it.
    function interaction_table_f32(n, a, b, e, f) result(table)
        integer, intent(in) :: n
        real(c_float), intent(in), target, contiguous, optional :: a(:), b(:), e(:), f(:)
        type(rm_activity_interaction_f32) :: table

        table%n = int(n, c_size_t)
        if (present(a)) call point_f32(a, table%a, table%a_len)
        if (present(b)) call point_f32(b, table%b, table%b_len)
        if (present(e)) call point_f32(e, table%e, table%e_len)
        if (present(f)) call point_f32(f, table%f, table%f_len)
    end function interaction_table_f32

    !> The NRTL model: a table tau and the n by n numbers alpha.
    function nrtl_model_f32(tau, alpha) result(model)
        type(rm_activity_interaction_f32), intent(in) :: tau
        real(c_float), intent(in), target, contiguous :: alpha(:)
        type(rm_activity_nrtl_f32) :: model

        model%tau = tau
        call point_f32(alpha, model%alpha, model%alpha_len)
    end function nrtl_model_f32

    !> The UNIQUAC model: a table tau, sizes r and surfaces q.
    function uniquac_model_f32(tau, r, q) result(model)
        type(rm_activity_interaction_f32), intent(in) :: tau
        real(c_float), intent(in), target, contiguous :: r(:), q(:)
        type(rm_activity_uniquac_f32) :: model

        model%tau = tau
        call point_f32(r, model%r, model%r_len)
        call point_f32(q, model%q, model%q_len)
    end function uniquac_model_f32

    !> The regular solution model: molar volumes v and solubility parameters delta.
    function regular_model_f32(v, delta) result(model)
        real(c_float), intent(in), target, contiguous :: v(:), delta(:)
        type(rm_activity_regular_f32) :: model

        call point_f32(v, model%v, model%v_len)
        call point_f32(delta, model%delta, model%delta_len)
    end function regular_model_f32

    !> The groups of n molecules. main counts main groups from 0; nu is row by row.
    function unifac_groups_f32(n, m, r, q, main, nu) result(groups)
        integer, intent(in) :: n, m
        real(c_float), intent(in), target, contiguous :: r(:), q(:), nu(:)
        integer(c_size_t), intent(in), target, contiguous :: main(:)
        type(rm_activity_groups_f32) :: groups

        groups%n = int(n, c_size_t)
        groups%m = int(m, c_size_t)
        call point_f32(r, groups%r, groups%r_len)
        call point_f32(q, groups%q, groups%q_len)
        call point_f32(nu, groups%nu, groups%nu_len)
        groups%main_len = size(main, kind=c_size_t)
        if (size(main) > 0) groups%main = c_loc(main(1))
    end function unifac_groups_f32

    !> A UNIFAC model (original or Dortmund): groups and the table psi.
    function unifac_model_f32(groups, psi) result(model)
        type(rm_activity_groups_f32), intent(in) :: groups
        type(rm_activity_interaction_f32), intent(in) :: psi
        type(rm_activity_unifac_f32) :: model

        model%groups = groups
        model%psi = psi
    end function unifac_model_f32

    subroutine point_f32(values, address, length)
        real(c_float), intent(in), target, contiguous :: values(:)
        type(c_ptr), intent(out) :: address
        integer(c_size_t), intent(out) :: length

        length = size(values, kind=c_size_t)
        address = c_null_ptr
        if (size(values) > 0) address = c_loc(values(1))
    end subroutine point_f32
    !> BEGIN GENERATED procs (tools/uncertain/gen_fortran_uncertain.py)
    !> The text of a note of an uncertain result.
    function note_text(note) result(text)
        integer(c_int32_t), intent(in) :: note
        character(len=:), allocatable :: text

        text = pointer_text(c_note_text(note))
    end function note_text

    !> The input position (1-based) that a note names, or 0.
    pure function note_input(note) result(position)
        integer(c_int32_t), intent(in) :: note
        integer :: position

        position = int(note / 256_c_int32_t)
    end function note_input

    !> The kind of a note: 0 none, 1 near_limit, 2 unavailable.
    pure function note_kind(note) result(kind)
        integer(c_int32_t), intent(in) :: note
        integer :: kind

        kind = int(iand(note, 255_c_int32_t))
    end function note_kind

    !> Uncertain form of margules_ln_gamma: one measured number for each real input.
    function margules_ln_gamma_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 2)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 2
        res%n_in = 3
        g = 0.0_c_double
        code = c_margules_ln_gamma_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 2
            res%grad(j, 1:3) = g(:, j)
        end do
    end function margules_ln_gamma_u

    !> Uncertain form of margules_gibbs_excess: one measured number for each real input.
    function margules_gibbs_excess_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 1)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 3
        g = 0.0_c_double
        code = c_margules_gibbs_excess_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:3) = g(:, j)
        end do
    end function margules_gibbs_excess_u

    !> Uncertain form of margules_ln_gamma_dx: one measured number for each real input.
    function margules_ln_gamma_dx_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 2)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 2
        res%n_in = 3
        g = 0.0_c_double
        code = c_margules_ln_gamma_dx_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 2
            res%grad(j, 1:3) = g(:, j)
        end do
    end function margules_ln_gamma_dx_u

    !> Uncertain form of margules_stability: one measured number for each real input.
    function margules_stability_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 1)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 3
        g = 0.0_c_double
        code = c_margules_stability_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:3) = g(:, j)
        end do
    end function margules_stability_u

    !> Uncertain form of van_laar_ln_gamma: one measured number for each real input.
    function van_laar_ln_gamma_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 2)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 2
        res%n_in = 3
        g = 0.0_c_double
        code = c_van_laar_ln_gamma_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 2
            res%grad(j, 1:3) = g(:, j)
        end do
    end function van_laar_ln_gamma_u

    !> Uncertain form of van_laar_gibbs_excess: one measured number for each real input.
    function van_laar_gibbs_excess_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 1)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 3
        g = 0.0_c_double
        code = c_van_laar_gibbs_excess_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:3) = g(:, j)
        end do
    end function van_laar_gibbs_excess_u

    !> Uncertain form of van_laar_ln_gamma_dx: one measured number for each real input.
    function van_laar_ln_gamma_dx_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 2)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 2
        res%n_in = 3
        g = 0.0_c_double
        code = c_van_laar_ln_gamma_dx_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 2
            res%grad(j, 1:3) = g(:, j)
        end do
    end function van_laar_ln_gamma_dx_u

    !> Uncertain form of van_laar_stability: one measured number for each real input.
    function van_laar_stability_u(a12, a21, x1, res, detail, corr) result(code)
        type(measured), intent(in) :: a12
        type(measured), intent(in) :: a21
        type(measured), intent(in) :: x1
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 1)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a12%value
        s(1) = a12%std_dev
        v(2) = a21%value
        s(2) = a21%std_dev
        v(3) = x1%value
        s(3) = x1%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 3
        g = 0.0_c_double
        code = c_van_laar_stability_propagate(v, s, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:3) = g(:, j)
        end do
    end function van_laar_stability_u

    !> Uncertain form of dhll_ln_gamma: one measured number for each real input.
    function dhll_ln_gamma_u(a, z_plus, z_minus, ionic_strength, res, detail, corr) result(code)
        type(measured), intent(in) :: a
        real(c_double), intent(in) :: z_plus
        real(c_double), intent(in) :: z_minus
        type(measured), intent(in) :: ionic_strength
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(2), s(2), g(2, 1)
        real(c_double), target :: c(2, 2)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a%value
        s(1) = a%std_dev
        v(2) = ionic_strength%value
        s(2) = ionic_strength%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 2
        g = 0.0_c_double
        code = c_dhll_ln_gamma_propagate(v, s, z_plus, z_minus, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:2) = g(:, j)
        end do
    end function dhll_ln_gamma_u

    !> Uncertain form of edh_ln_gamma: one measured number for each real input.
    function edh_ln_gamma_u(a, ba, z_plus, z_minus, ionic_strength, res, detail, corr) result(code)
        type(measured), intent(in) :: a
        type(measured), intent(in) :: ba
        real(c_double), intent(in) :: z_plus
        real(c_double), intent(in) :: z_minus
        type(measured), intent(in) :: ionic_strength
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(3), s(3), g(3, 1)
        real(c_double), target :: c(3, 3)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a%value
        s(1) = a%std_dev
        v(2) = ba%value
        s(2) = ba%std_dev
        v(3) = ionic_strength%value
        s(3) = ionic_strength%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 3
        g = 0.0_c_double
        code = c_edh_ln_gamma_propagate(v, s, z_plus, z_minus, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:3) = g(:, j)
        end do
    end function edh_ln_gamma_u

    !> Uncertain form of davies_ln_gamma: one measured number for each real input.
    function davies_ln_gamma_u(a, z_plus, z_minus, ionic_strength, res, detail, corr) result(code)
        type(measured), intent(in) :: a
        real(c_double), intent(in) :: z_plus
        real(c_double), intent(in) :: z_minus
        type(measured), intent(in) :: ionic_strength
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(2), s(2), g(2, 1)
        real(c_double), target :: c(2, 2)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a%value
        s(1) = a%std_dev
        v(2) = ionic_strength%value
        s(2) = ionic_strength%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 2
        g = 0.0_c_double
        code = c_davies_ln_gamma_propagate(v, s, z_plus, z_minus, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:2) = g(:, j)
        end do
    end function davies_ln_gamma_u

    !> Uncertain form of pitzer_ln_gamma: one measured number for each real input.
    function pitzer_ln_gamma_u(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, res, detail, corr) result(code)
        type(measured), intent(in) :: a_phi
        type(measured), intent(in) :: beta0
        type(measured), intent(in) :: beta1
        type(measured), intent(in) :: c_phi
        type(measured), intent(in) :: alpha
        real(c_double), intent(in) :: z_m
        real(c_double), intent(in) :: z_x
        real(c_double), intent(in) :: nu_m
        real(c_double), intent(in) :: nu_x
        type(measured), intent(in) :: molality
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(6), s(6), g(6, 1)
        real(c_double), target :: c(6, 6)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a_phi%value
        s(1) = a_phi%std_dev
        v(2) = beta0%value
        s(2) = beta0%std_dev
        v(3) = beta1%value
        s(3) = beta1%std_dev
        v(4) = c_phi%value
        s(4) = c_phi%std_dev
        v(5) = alpha%value
        s(5) = alpha%std_dev
        v(6) = molality%value
        s(6) = molality%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 6 .or. size(corr, 2) /= 6) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 6
        g = 0.0_c_double
        code = c_pitzer_ln_gamma_propagate(v, s, z_m, z_x, nu_m, nu_x, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:6) = g(:, j)
        end do
    end function pitzer_ln_gamma_u

    !> Uncertain form of pitzer_osmotic_coefficient: one measured number for each real input.
    function pitzer_osmotic_coefficient_u(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, res, detail, corr) result(code)
        type(measured), intent(in) :: a_phi
        type(measured), intent(in) :: beta0
        type(measured), intent(in) :: beta1
        type(measured), intent(in) :: c_phi
        type(measured), intent(in) :: alpha
        real(c_double), intent(in) :: z_m
        real(c_double), intent(in) :: z_x
        real(c_double), intent(in) :: nu_m
        real(c_double), intent(in) :: nu_x
        type(measured), intent(in) :: molality
        type(uncertain_result), intent(out) :: res
        type(rm_activity_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(:, :)
        integer(c_int32_t) :: code
        real(c_double) :: v(6), s(6), g(6, 1)
        real(c_double), target :: c(6, 6)
        type(c_ptr) :: cp
        integer :: j

        v(1) = a_phi%value
        s(1) = a_phi%std_dev
        v(2) = beta0%value
        s(2) = beta0%std_dev
        v(3) = beta1%value
        s(3) = beta1%std_dev
        v(4) = c_phi%value
        s(4) = c_phi%std_dev
        v(5) = alpha%value
        s(5) = alpha%std_dev
        v(6) = molality%value
        s(6) = molality%std_dev
        cp = c_null_ptr
        if (present(corr)) then
            if (size(corr, 1) /= 6 .or. size(corr, 2) /= 6) then
                code = RM_ACTIVITY_BAD_CORRELATION
                return
            end if
            c = corr
            cp = c_loc(c)
        end if
        res = uncertain_result()
        res%n_out = 1
        res%n_in = 6
        g = 0.0_c_double
        code = c_pitzer_osmotic_coefficient_propagate(v, s, z_m, z_x, nu_m, nu_x, cp, res%value, res%std_dev, res%note, g, detail)
        if (code /= RM_ACTIVITY_OK) return
        do j = 1, 1
            res%grad(j, 1:6) = g(:, j)
        end do
    end function pitzer_osmotic_coefficient_u

    !> END GENERATED procs
end module ricemath_activity
