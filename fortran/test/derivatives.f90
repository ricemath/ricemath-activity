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

!> Replay UNIFAC derivatives with the exact workspace returned by each length binding.
module unifac_derivative_tests
    use, intrinsic :: iso_c_binding
    use, intrinsic :: ieee_arithmetic, only: ieee_is_finite
    use derivative_read
    use ricemath_activity
    implicit none
    character(len=36), parameter :: names(6) = [character(len=36) :: &
        "unifac_ln_gamma_dt", "unifac_excess_enthalpy", "unifac_ln_gamma_dn", &
        "unifac_dortmund_ln_gamma_dt", "unifac_dortmund_excess_enthalpy", "unifac_dortmund_ln_gamma_dn"]

contains

    subroutine evaluate_unifac(name, id, t, x, y, code, detail, short_work, short_out)
        character(len=*), intent(in) :: name
        integer, intent(in) :: id
        real(c_double), intent(in) :: t, x(:)
        real(c_double), allocatable, intent(out) :: y(:)
        integer(c_int32_t), intent(out) :: code
        type(rm_activity_error_detail), intent(out) :: detail
        logical, intent(in), optional :: short_work, short_out
        real(c_double), allocatable, target :: a(:), b(:), e(:), f(:), r(:), q(:), nu(:)
        integer(c_size_t), allocatable, target :: main(:)
        real(c_double), allocatable :: work(:)
        type(rm_activity_unifac) :: model
        integer(c_size_t) :: nw, nx, no, g
        integer :: n, m

        n = size(x)
        nx = size(x, kind=c_size_t)
        a = case_field(id, "a")
        b = case_field(id, "b")
        e = case_field(id, "e")
        f = case_field(id, "f")
        r = case_field(id, "R")
        q = case_field(id, "Q")
        nu = case_field(id, "nu")
        main = int(case_field(id, "main"), c_size_t)
        m = int(first_value(id, "m"))
        model = unifac_model(unifac_groups(n, m, r, q, main, nu), interaction_table(m, a, b, e, f))
        g = size(r, kind=c_size_t)
        if (index(name, "_dn") > 0) then
            code = unifac_dn_work_len(g, nw, detail)
            no = nx * nx
            if (code /= RM_ACTIVITY_OK .or. nw /= 6 * g) error stop "dn workspace length"
        else
            code = unifac_dt_work_len(g, nw, detail)
            no = nx
            if (index(name, "enthalpy") > 0) no = 1
            if (code /= RM_ACTIVITY_OK .or. nw /= 7 * g) error stop "dt workspace length"
        end if
        allocate (work(nw), y(no))
        y = -huge(1.0_c_double)
        if (present(short_work)) then
            if (short_work) nw = nw - 1
        end if
        if (present(short_out)) then
            if (short_out) no = no - 1
        end if
        select case (name)
        case ("unifac_ln_gamma_dt")
            code = unifac_ln_gamma_dt(model, t, x, nx, work, nw, y, no, detail)
        case ("unifac_excess_enthalpy")
            code = unifac_excess_enthalpy(model, t, x, nx, work, nw, y(1), detail)
        case ("unifac_ln_gamma_dn")
            code = unifac_ln_gamma_dn(model, t, x, nx, work, nw, y, no, detail)
        case ("unifac_dortmund_ln_gamma_dt")
            code = unifac_dortmund_ln_gamma_dt(model, t, x, nx, work, nw, y, no, detail)
        case ("unifac_dortmund_excess_enthalpy")
            code = unifac_dortmund_excess_enthalpy(model, t, x, nx, work, nw, y(1), detail)
        case ("unifac_dortmund_ln_gamma_dn")
            code = unifac_dortmund_ln_gamma_dn(model, t, x, nx, work, nw, y, no, detail)
        case default
            error stop "unknown UNIFAC derivative"
        end select
    end subroutine evaluate_unifac

    function first_value(id, field) result(value)
        integer, intent(in) :: id
        character(len=*), intent(in) :: field
        real(c_double) :: value
        real(c_double), allocatable :: values(:)

        values = case_field(id, field)
        value = values(1)
    end function first_value

    !> Given reference rows, when each binding runs, then values meet the row tolerance.
    subroutine replay_unifac(failures)
        integer, intent(inout) :: failures
        character(len=line_length) :: line, part(7)
        real(c_double), allocatable :: x(:), y(:), expected(:)
        real(c_double) :: bound
        type(rm_activity_error_detail) :: detail
        integer(c_int32_t) :: code
        integer :: unit, status, id, i, count(6)

        count = 0
        open (newunit=unit, file=data_dir // "unifac_derivatives.tsv", status="old", action="read")
        do
            read (unit, "(a)", iostat=status) line
            if (status /= 0) exit
            if (line(1:1) == "#" .or. line(1:8) == "function") cycle
            call split(line, part)
            read (part(2), *) id
            x = numbers(part(4))
            expected = numbers(part(5))
            call evaluate_unifac(trim(part(1)), id, first(part(3)), x, y, code, detail)
            do i = 1, size(names)
                if (part(1) == names(i)) count(i) = count(i) + 1
            end do
            bound = first(part(6)) * first(part(7)) * epsilon(1.0_c_double)
            if (code /= RM_ACTIVITY_OK .or. size(y) /= size(expected)) then
                failures = failures + 1
                print *, "UNIFAC status/shape:", trim(part(1)), id, code
            else if (.not. all(ieee_is_finite(y)) .or. any(abs(y - expected) > bound)) then
                failures = failures + 1
                print *, "UNIFAC mismatch:", trim(part(1)), id, y, expected
            end if
            if (detail%code /= 0 .or. detail%set /= 0) failures = failures + 1
        end do
        close (unit)
        if (any(count == 0)) failures = failures + 1
        print *, "UNIFAC derivative rows:", sum(count), " per function:", count
    end subroutine replay_unifac

    !> Given invalid temperature or short buffers, then every binding preserves output and reports the field.
    subroutine invalid_unifac(failures)
        integer, intent(inout) :: failures
        real(c_double), allocatable :: y(:), x(:)
        type(rm_activity_error_detail) :: detail
        integer(c_int32_t) :: code
        integer(c_size_t) :: length
        integer :: i, mode, unit, status
        character(len=line_length) :: line, part(7)
        real(c_double) :: t
        character(len=4) :: field

        open (newunit=unit, file=data_dir // "unifac_derivatives.tsv", status="old", action="read")
        do
            read (unit, "(a)", iostat=status) line
            if (status /= 0) error stop "no UNIFAC reference row"
            if (line(1:1) == "#" .or. line(1:8) == "function") cycle
            call split(line, part)
            x = numbers(part(4))
            t = first(part(3))
            exit
        end do
        close (unit)
        do i = 1, size(names)
            do mode = 1, 3
                select case (mode)
                case (1)
                    call evaluate_unifac(trim(names(i)), 301, 0.0_c_double, x, y, code, detail)
                    field = "t"
                case (2)
                    call evaluate_unifac(trim(names(i)), 301, t, x, y, code, detail, short_work=.true.)
                    field = "work"
                case (3)
                    if (index(names(i), "enthalpy") > 0) cycle
                    call evaluate_unifac(trim(names(i)), 301, t, x, y, code, detail, short_out=.true.)
                    field = "out"
                end select
                if (error_kind(code) /= RM_ACTIVITY_INVALID_INPUT .or. detail_text(detail%field) /= trim(field) &
                    .or. any(y /= -huge(1.0_c_double))) then
                    failures = failures + 1
                    print *, "UNIFAC rejected input:", trim(names(i)), mode, code, detail_text(detail%field)
                end if
            end do
        end do
        code = unifac_dt_work_len(0_c_size_t, length)
        if (code /= RM_ACTIVITY_OK .or. length /= 0) failures = failures + 1
        code = unifac_dn_work_len(0_c_size_t, length, detail)
        if (code /= RM_ACTIVITY_OK .or. length /= 0 .or. detail%code /= 0) failures = failures + 1
        length = 123
        code = unifac_dt_work_len(huge(0_c_size_t), length, detail)
        if (error_kind(code) /= RM_ACTIVITY_INVALID_INPUT .or. length /= 123) failures = failures + 1
        code = unifac_dn_work_len(huge(0_c_size_t), length, detail)
        if (error_kind(code) /= RM_ACTIVITY_INVALID_INPUT .or. length /= 123) failures = failures + 1
    end subroutine invalid_unifac
end module unifac_derivative_tests

program derivatives
    use unifac_derivative_tests, only: replay_unifac, invalid_unifac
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
    call replay_unifac(failures)
    call invalid_unifac(failures)
    call invalid64(failures)
    call invalid32(failures)
    print *, "derivative rows:", rows64, rows32, " failed:", failures
    if (failures > 0 .or. rows64 < 70 .or. rows32 < 70) error stop 1
end program derivatives
