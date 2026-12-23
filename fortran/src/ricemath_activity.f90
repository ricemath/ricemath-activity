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
end module ricemath_activity
