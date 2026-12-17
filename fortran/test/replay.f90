!> Reads the fixture files of the repository.
module replay_read
    use, intrinsic :: iso_c_binding, only: c_double
    implicit none
    integer, parameter :: line_length = 4096
    character(len=*), parameter :: fixtures = "../tests/fixtures/"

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

end module replay_read

module replay_f64
    use, intrinsic :: iso_c_binding
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use replay_read
    use ricemath_activity, only: &
        rm_activity_error_detail, &
        error_kind, &
        detail_text, &
        RM_ACTIVITY_NO_VALUE, &
        RM_ACTIVITY_INVALID_INPUT, &
        RM_ACTIVITY_WILSON_WORK, &
        RM_ACTIVITY_NRTL_WORK, &
        RM_ACTIVITY_UNIQUAC_WORK, &
        margules_ln_gamma, &
        margules_gibbs_excess, &
        van_laar_ln_gamma, &
        van_laar_gibbs_excess, &
        wilson_ln_gamma, &
        wilson_gibbs_excess, &
        nrtl_ln_gamma, &
        nrtl_gibbs_excess, &
        uniquac_ln_gamma, &
        uniquac_gibbs_excess, &
        regular_ln_gamma, &
        regular_gibbs_excess, &
        regular_flory_huggins_ln_gamma, &
        regular_flory_huggins_gibbs_excess, &
        unifac_ln_gamma, &
        unifac_gibbs_excess, &
        unifac_dortmund_ln_gamma, &
        unifac_dortmund_gibbs_excess, &
        unifac_work_len, &
        bubble_pressure, &
        dew_pressure, &
        interaction_table, &
        nrtl_model, &
        uniquac_model, &
        regular_model, &
        unifac_groups, &
        unifac_model, &
        interaction_t => rm_activity_interaction, &
        nrtl_t => rm_activity_nrtl, &
        uniquac_t => rm_activity_uniquac, &
        regular_t => rm_activity_regular, &
        unifac_t => rm_activity_unifac
    implicit none
    integer, parameter :: wp = c_double

    include "replay_body.inc"
end module replay_f64

module replay_f32
    use, intrinsic :: iso_c_binding
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use replay_read
    use ricemath_activity, only: &
        rm_activity_error_detail, &
        error_kind, &
        detail_text, &
        RM_ACTIVITY_NO_VALUE, &
        RM_ACTIVITY_INVALID_INPUT, &
        RM_ACTIVITY_WILSON_WORK, &
        RM_ACTIVITY_NRTL_WORK, &
        RM_ACTIVITY_UNIQUAC_WORK, &
        unifac_work_len, &
        interaction_t => rm_activity_interaction_f32, &
        nrtl_t => rm_activity_nrtl_f32, &
        uniquac_t => rm_activity_uniquac_f32, &
        regular_t => rm_activity_regular_f32, &
        unifac_t => rm_activity_unifac_f32, &
        margules_ln_gamma => margules_ln_gamma_f32, &
        margules_gibbs_excess => margules_gibbs_excess_f32, &
        van_laar_ln_gamma => van_laar_ln_gamma_f32, &
        van_laar_gibbs_excess => van_laar_gibbs_excess_f32, &
        wilson_ln_gamma => wilson_ln_gamma_f32, &
        wilson_gibbs_excess => wilson_gibbs_excess_f32, &
        nrtl_ln_gamma => nrtl_ln_gamma_f32, &
        nrtl_gibbs_excess => nrtl_gibbs_excess_f32, &
        uniquac_ln_gamma => uniquac_ln_gamma_f32, &
        uniquac_gibbs_excess => uniquac_gibbs_excess_f32, &
        regular_ln_gamma => regular_ln_gamma_f32, &
        regular_gibbs_excess => regular_gibbs_excess_f32, &
        regular_flory_huggins_ln_gamma => regular_flory_huggins_ln_gamma_f32, &
        regular_flory_huggins_gibbs_excess => regular_flory_huggins_gibbs_excess_f32, &
        unifac_ln_gamma => unifac_ln_gamma_f32, &
        unifac_gibbs_excess => unifac_gibbs_excess_f32, &
        unifac_dortmund_ln_gamma => unifac_dortmund_ln_gamma_f32, &
        unifac_dortmund_gibbs_excess => unifac_dortmund_gibbs_excess_f32, &
        bubble_pressure => bubble_pressure_f32, &
        dew_pressure => dew_pressure_f32, &
        interaction_table => interaction_table_f32, &
        nrtl_model => nrtl_model_f32, &
        uniquac_model => uniquac_model_f32, &
        regular_model => regular_model_f32, &
        unifac_groups => unifac_groups_f32, &
        unifac_model => unifac_model_f32
    implicit none
    integer, parameter :: wp = c_float

    include "replay_body.inc"
end module replay_f32

program replay
    use replay_f64, only: replay64 => replay
    use replay_f32, only: replay32 => replay
    implicit none
    integer :: rows64, rows32, failures

    failures = 0
    call replay64("values.tsv", rows64, failures)
    call replay32("values_f32.tsv", rows32, failures)
    print *, "replayed rows:", rows64, rows32, " failed:", failures
    if (failures > 0 .or. rows64 == 0 .or. rows32 == 0) error stop 1
end program replay
