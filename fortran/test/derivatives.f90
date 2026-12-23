!> The temperature and composition derivatives against the reference files of tests/data/, one invalid input each.
module derivative_read
    use, intrinsic :: iso_c_binding, only: c_double
    implicit none
    integer, parameter :: line_length = 4096
    character(len=*), parameter :: fixtures = "../tests/fixtures/"
    character(len=*), parameter :: data_dir = "../tests/data/"

contains

    subroutine split(line, part)
        character(len=*), intent(in) :: line
        character(len=*), intent(out) :: part(:)
        integer :: i, start, stop

        start = 1
        do i = 1, size(part)
            stop = index(line(start:), achar(9))
            if (stop == 0) then
                part(i) = line(start:)
                start = len(line)
            else
                part(i) = line(start:start + stop - 2)
                start = start + stop
            end if
        end do
    end subroutine split

    !> A comma-separated list; "-" is empty.
    function numbers(text) result(values)
        character(len=*), intent(in) :: text
        real(c_double), allocatable :: values(:)
        integer :: i, count

        count = 0
        if (trim(text) /= "-") then
            count = 1
            do i = 1, len_trim(text)
                if (text(i:i) == ",") count = count + 1
            end do
        end if
        allocate (values(count))
        if (count > 0) read (text, *) values
    end function numbers

    function first(text) result(value)
        character(len=*), intent(in) :: text
        real(c_double) :: value
        real(c_double), allocatable :: values(:)

        values = numbers(text)
        value = values(1)
    end function first

    !> One field of one case of cases.tsv; empty when the case has no such field.
    function case_field(id, name) result(values)
        integer, intent(in) :: id
        character(len=*), intent(in) :: name
        real(c_double), allocatable :: values(:)
        character(len=line_length), save :: lines(1000)
        integer, save :: total = 0
        character(len=line_length) :: part(3)
        character(len=12) :: key
        integer :: unit, status, i

        if (total == 0) then
            open (newunit=unit, file=fixtures // "cases.tsv", status="old", action="read")
            do
                read (unit, "(a)", iostat=status) lines(total + 1)
                if (status /= 0) exit
                total = total + 1
            end do
            close (unit)
        end if
        write (key, "(i0)") id
        do i = 1, total
            call split(lines(i), part)
            if (part(1) == key .and. part(2) == name) then
                values = numbers(part(3))
                return
            end if
        end do
        allocate (values(0))
    end function case_field

end module derivative_read

module derivative_f64
    use, intrinsic :: iso_c_binding
    use derivative_read
    use ricemath_activity, only: &
        rm_activity_error_detail, &
        RM_ACTIVITY_OK, &
        RM_ACTIVITY_INVALID_INPUT, &
        wilson_ln_gamma_dt, &
        wilson_ln_gamma_dn, &
        wilson_excess_enthalpy, &
        nrtl_ln_gamma_dt, &
        nrtl_excess_enthalpy, &
        uniquac_ln_gamma_dt, &
        uniquac_excess_enthalpy, &
        interaction_table, &
        nrtl_model, &
        uniquac_model, &
        interaction_t => rm_activity_interaction, &
        nrtl_t => rm_activity_nrtl, &
        uniquac_t => rm_activity_uniquac
    implicit none
    integer, parameter :: wp = c_double

    include "derivatives_body.inc"
end module derivative_f64

module derivative_f32
    use, intrinsic :: iso_c_binding
    use derivative_read
    use ricemath_activity, only: &
        rm_activity_error_detail, &
        RM_ACTIVITY_OK, &
        RM_ACTIVITY_INVALID_INPUT, &
        interaction_t => rm_activity_interaction_f32, &
        nrtl_t => rm_activity_nrtl_f32, &
        uniquac_t => rm_activity_uniquac_f32, &
        wilson_ln_gamma_dt => wilson_ln_gamma_dt_f32, &
        wilson_ln_gamma_dn => wilson_ln_gamma_dn_f32, &
        wilson_excess_enthalpy => wilson_excess_enthalpy_f32, &
        nrtl_ln_gamma_dt => nrtl_ln_gamma_dt_f32, &
        nrtl_excess_enthalpy => nrtl_excess_enthalpy_f32, &
        uniquac_ln_gamma_dt => uniquac_ln_gamma_dt_f32, &
        uniquac_excess_enthalpy => uniquac_excess_enthalpy_f32, &
        interaction_table => interaction_table_f32, &
        nrtl_model => nrtl_model_f32, &
        uniquac_model => uniquac_model_f32
    implicit none
    integer, parameter :: wp = c_float

    include "derivatives_body.inc"
end module derivative_f32

program derivatives
    use derivative_f64, only: replay64 => replay, invalid64 => invalid
    use derivative_f32, only: replay32 => replay, invalid32 => invalid
    implicit none
    integer :: rows64, rows32, failures

    failures = 0
    rows64 = 0
    rows32 = 0
    call replay64("derivatives_t.tsv", rows64, failures)
    call replay64("derivatives_n.tsv", rows64, failures)
    call replay32("derivatives_t.tsv", rows32, failures)
    call replay32("derivatives_n.tsv", rows32, failures)
    call invalid64(failures)
    call invalid32(failures)
    print *, "derivative rows:", rows64, rows32, " failed:", failures
    if (failures > 0 .or. rows64 < 70 .or. rows32 < 70) error stop 1
end program derivatives
