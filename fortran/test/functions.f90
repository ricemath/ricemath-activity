! Functions without fixture rows give the results of the C library, and
! rejected input gives a status while the program goes on.
program functions
    use, intrinsic :: iso_c_binding
    implicit none
    integer :: failures

    failures = 0
    call compare_f64(failures)
    call compare_f32(failures)
    call rejected(failures)
    print *, "functions without fixtures, failed:", failures
    if (failures > 0) error stop 1

contains

    subroutine compare_f64(failures)
        use ricemath_activity, only: &
            margules_ln_gamma_dx, &
            margules_stability, &
            van_laar_ln_gamma_dx, &
            van_laar_stability, &
            nrtl_ln_gamma_dn, &
            regular_ln_gamma_dn, &
            regular_flory_huggins_ln_gamma_dn, &
            uniquac_ln_gamma_dn, &
            dhll_ln_gamma, &
            edh_ln_gamma, &
            davies_ln_gamma, &
            pitzer_ln_gamma, &
            pitzer_osmotic_coefficient, &
            interaction_table, &
            nrtl_model, &
            uniquac_model, &
            regular_model, &
            interaction_t => rm_activity_interaction, &
            nrtl_t => rm_activity_nrtl, &
            uniquac_t => rm_activity_uniquac, &
            regular_t => rm_activity_regular
        integer, intent(inout) :: failures
        integer, parameter :: wp = c_double
        interface
            subroutine reference_values(values, codes) bind(c, name="reference_values")
                import :: c_double, c_int32_t
                real(c_double), intent(out) :: values(*)
                integer(c_int32_t), intent(out) :: codes(*)
            end subroutine reference_values
        end interface
        real(wp), target :: a(4), b(4), alpha(4), r(2), q(2), v(2), delta(2)
        real(wp) :: x(2), got(4)
        real(c_double) :: values(52), work(64)
        integer(c_int32_t) :: codes(13), code
        type(interaction_t) :: tau
        type(nrtl_t) :: nrtl
        type(uniquac_t) :: uniquac
        type(regular_t) :: regular

        a = [0.0_wp, -0.25_wp, 0.5_wp, 0.0_wp]
        b = [0.0_wp, -100.0_wp, -200.0_wp, 0.0_wp]
        alpha = [0.0_wp, 0.25_wp, 0.25_wp, 0.0_wp]
        r = [2.5_wp, 1.0_wp]
        q = [2.0_wp, 1.5_wp]
        v = [0.0001_wp, 0.0002_wp]
        delta = [18000.0_wp, 16000.0_wp]
        x = [0.25_wp, 0.75_wp]
        tau = interaction_table(2, a, b)
        nrtl = nrtl_model(tau, alpha)
        uniquac = uniquac_model(tau, r, q)
        regular = regular_model(v, delta)
        call reference_values(values, codes)
        got = 0
        code = margules_ln_gamma_dx(1.5_wp, 0.5_wp, 0.25_wp, got)
        call check(0, code, real(got, c_double), 2, codes, values, failures)
        got = 0
        code = margules_stability(1.5_wp, 0.5_wp, 0.25_wp, got(1))
        call check(1, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = van_laar_ln_gamma_dx(1.5_wp, 0.5_wp, 0.25_wp, got)
        call check(2, code, real(got, c_double), 2, codes, values, failures)
        got = 0
        code = van_laar_stability(1.5_wp, 0.5_wp, 0.25_wp, got(1))
        call check(3, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = nrtl_ln_gamma_dn(nrtl, 300.0_wp, x, 2_c_size_t, work, 64_c_size_t, got, 4_c_size_t)
        call check(4, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = regular_ln_gamma_dn(regular, 300.0_wp, x, 2_c_size_t, got, 4_c_size_t)
        call check(5, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = regular_flory_huggins_ln_gamma_dn(regular, 300.0_wp, x, 2_c_size_t, got, 4_c_size_t)
        call check(6, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = uniquac_ln_gamma_dn(uniquac, 300.0_wp, x, 2_c_size_t, work, 64_c_size_t, got, 4_c_size_t)
        call check(7, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = dhll_ln_gamma(0.5_wp, 1.0_wp, 2.0_wp, 0.25_wp, got(1))
        call check(8, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = edh_ln_gamma(0.5_wp, 1.5_wp, 1.0_wp, 2.0_wp, 0.25_wp, got(1))
        call check(9, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = davies_ln_gamma(0.5_wp, 1.0_wp, 2.0_wp, 0.25_wp, got(1))
        call check(10, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = pitzer_ln_gamma(0.375_wp, &
            0.125_wp, &
            0.25_wp, &
            0.0_wp, &
            2.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            0.5_wp, &
            got(1))
        call check(11, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = pitzer_osmotic_coefficient(0.375_wp, &
            0.125_wp, &
            0.25_wp, &
            0.0_wp, &
            2.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            0.5_wp, &
            got(1))
        call check(12, code, real(got, c_double), 1, codes, values, failures)

    end subroutine compare_f64

    subroutine compare_f32(failures)
        use ricemath_activity, only: &
            margules_ln_gamma_dx_f32, &
            margules_stability_f32, &
            van_laar_ln_gamma_dx_f32, &
            van_laar_stability_f32, &
            nrtl_ln_gamma_dn_f32, &
            regular_ln_gamma_dn_f32, &
            regular_flory_huggins_ln_gamma_dn_f32, &
            uniquac_ln_gamma_dn_f32, &
            dhll_ln_gamma_f32, &
            edh_ln_gamma_f32, &
            davies_ln_gamma_f32, &
            pitzer_ln_gamma_f32, &
            pitzer_osmotic_coefficient_f32, &
            interaction_table => interaction_table_f32, &
            nrtl_model => nrtl_model_f32, &
            uniquac_model => uniquac_model_f32, &
            regular_model => regular_model_f32, &
            interaction_t => rm_activity_interaction_f32, &
            nrtl_t => rm_activity_nrtl_f32, &
            uniquac_t => rm_activity_uniquac_f32, &
            regular_t => rm_activity_regular_f32
        integer, intent(inout) :: failures
        integer, parameter :: wp = c_float
        interface
            subroutine reference_values(values, codes) bind(c, name="reference_values_f32")
                import :: c_double, c_int32_t
                real(c_double), intent(out) :: values(*)
                integer(c_int32_t), intent(out) :: codes(*)
            end subroutine reference_values
        end interface
        real(wp), target :: a(4), b(4), alpha(4), r(2), q(2), v(2), delta(2)
        real(wp) :: x(2), got(4)
        real(c_double) :: values(52), work(64)
        integer(c_int32_t) :: codes(13), code
        type(interaction_t) :: tau
        type(nrtl_t) :: nrtl
        type(uniquac_t) :: uniquac
        type(regular_t) :: regular

        a = [0.0_wp, -0.25_wp, 0.5_wp, 0.0_wp]
        b = [0.0_wp, -100.0_wp, -200.0_wp, 0.0_wp]
        alpha = [0.0_wp, 0.25_wp, 0.25_wp, 0.0_wp]
        r = [2.5_wp, 1.0_wp]
        q = [2.0_wp, 1.5_wp]
        v = [0.0001_wp, 0.0002_wp]
        delta = [18000.0_wp, 16000.0_wp]
        x = [0.25_wp, 0.75_wp]
        tau = interaction_table(2, a, b)
        nrtl = nrtl_model(tau, alpha)
        uniquac = uniquac_model(tau, r, q)
        regular = regular_model(v, delta)
        call reference_values(values, codes)
        got = 0
        code = margules_ln_gamma_dx_f32(1.5_wp, 0.5_wp, 0.25_wp, got)
        call check(0, code, real(got, c_double), 2, codes, values, failures)
        got = 0
        code = margules_stability_f32(1.5_wp, 0.5_wp, 0.25_wp, got(1))
        call check(1, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = van_laar_ln_gamma_dx_f32(1.5_wp, 0.5_wp, 0.25_wp, got)
        call check(2, code, real(got, c_double), 2, codes, values, failures)
        got = 0
        code = van_laar_stability_f32(1.5_wp, 0.5_wp, 0.25_wp, got(1))
        call check(3, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = nrtl_ln_gamma_dn_f32(nrtl, 300.0_wp, x, 2_c_size_t, work, 64_c_size_t, got, 4_c_size_t)
        call check(4, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = regular_ln_gamma_dn_f32(regular, 300.0_wp, x, 2_c_size_t, got, 4_c_size_t)
        call check(5, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = regular_flory_huggins_ln_gamma_dn_f32(regular, 300.0_wp, x, 2_c_size_t, got, 4_c_size_t)
        call check(6, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = uniquac_ln_gamma_dn_f32(uniquac, &
            300.0_wp, &
            x, &
            2_c_size_t, &
            work, &
            64_c_size_t, &
            got, &
            4_c_size_t)
        call check(7, code, real(got, c_double), 4, codes, values, failures)
        got = 0
        code = dhll_ln_gamma_f32(0.5_wp, 1.0_wp, 2.0_wp, 0.25_wp, got(1))
        call check(8, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = edh_ln_gamma_f32(0.5_wp, 1.5_wp, 1.0_wp, 2.0_wp, 0.25_wp, got(1))
        call check(9, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = davies_ln_gamma_f32(0.5_wp, 1.0_wp, 2.0_wp, 0.25_wp, got(1))
        call check(10, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = pitzer_ln_gamma_f32(0.375_wp, &
            0.125_wp, &
            0.25_wp, &
            0.0_wp, &
            2.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            0.5_wp, &
            got(1))
        call check(11, code, real(got, c_double), 1, codes, values, failures)
        got = 0
        code = pitzer_osmotic_coefficient_f32(0.375_wp, &
            0.125_wp, &
            0.25_wp, &
            0.0_wp, &
            2.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            1.0_wp, &
            0.5_wp, &
            got(1))
        call check(12, code, real(got, c_double), 1, codes, values, failures)

    end subroutine compare_f32

    subroutine rejected(failures)
        use ricemath_activity
        integer, intent(inout) :: failures
        type(rm_activity_error_detail) :: detail
        real(c_double) :: out(1)
        integer(c_size_t) :: length
        integer(c_int32_t) :: code

        code = dhll_ln_gamma(0.5_c_double, 1.0_c_double, 1.0_c_double, -1.0_c_double, out(1), detail)
        call expect(error_kind(code) == RM_ACTIVITY_INVALID_INPUT, "status", failures)
        call expect(error_kind_name(error_kind(code)) == "invalid_input", "kind name", failures)
        call expect(detail_text(detail%field) == "ionic_strength", "field", failures)
        call expect(len(detail_text(detail%reason)) > 0, "reason", failures)
        ! The detail argument can be left out.
        code = dhll_ln_gamma(0.5_c_double, 1.0_c_double, 1.0_c_double, -1.0_c_double, out(1))
        call expect(error_kind(code) == RM_ACTIVITY_INVALID_INPUT, "no detail", failures)
        code = unifac_work_len(2_c_size_t, 3_c_size_t, length, detail)
        call expect(code == 0 .and. length > 0, "work length", failures)
        call expect(library_version() == "0.1.2", "version", failures)
    end subroutine rejected

    subroutine check(index, code, got, count, codes, values, failures)
        integer, intent(in) :: index, count
        integer(c_int32_t), intent(in) :: code, codes(*)
        real(c_double), intent(in) :: got(:), values(*)
        integer, intent(inout) :: failures

        if (code == codes(index + 1) .and. code == 0 &
            .and. all(got(:count) == values(4 * index + 1:4 * index + count))) return
        failures = failures + 1
        print *, "call ", index, " code ", code, got(:count)
    end subroutine check

    subroutine expect(passed, what, failures)
        logical, intent(in) :: passed
        character(len=*), intent(in) :: what
        integer, intent(inout) :: failures

        if (passed) return
        failures = failures + 1
        print *, "failed: ", what
    end subroutine expect
end program functions
