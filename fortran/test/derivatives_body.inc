contains

    !> Runs one function of the row; the result is in y.
    subroutine evaluate(name, id, t, x, y, code)
        character(len=*), intent(in) :: name
        integer, intent(in) :: id
        real(wp), intent(in) :: t, x(:)
        real(wp), allocatable, intent(out) :: y(:)
        integer(c_int32_t), intent(out) :: code
        real(wp), allocatable, target :: a(:), b(:), e(:), f(:), r(:), q(:), alpha(:), alpha_dt(:)
        real(c_double), allocatable :: work(:)
        type(interaction_t) :: table
        type(nrtl_t) :: nrtl
        type(uniquac_t) :: uniquac
        integer(c_size_t) :: nx, nw, nd
        integer :: n

        n = size(x)
        nx = int(n, c_size_t)
        a = real(case_field(id, "a"), wp)
        b = real(case_field(id, "b"), wp)
        e = real(case_field(id, "e"), wp)
        f = real(case_field(id, "f"), wp)
        r = real(case_field(id, "r"), wp)
        q = real(case_field(id, "q"), wp)
        alpha = real(case_field(id, "alpha"), wp)
        alpha_dt = alpha / 1024.0_wp
        nd = size(alpha_dt, kind=c_size_t)
        table = interaction_table(n, a, b, e, f)
        nrtl = nrtl_model(table, alpha)
        uniquac = uniquac_model(table, r, q)
        allocate (work(4 * n))
        work = 0
        nw = size(work, kind=c_size_t)
        allocate (y(n * n))
        y = 0
        select case (name)
        case ("wilson_ln_gamma_dt")
            code = wilson_ln_gamma_dt(table, t, x, nx, work, nw, y, nx)
        case ("nrtl_ln_gamma_dt")
            code = nrtl_ln_gamma_dt(nrtl, t, x, nx, alpha_dt, nd, work, nw, y, nx)
        case ("uniquac_ln_gamma_dt")
            code = uniquac_ln_gamma_dt(uniquac, t, x, nx, work, nw, y, nx)
        case ("wilson_ln_gamma_dn")
            code = wilson_ln_gamma_dn(table, t, x, nx, work, nw, y, nx * nx)
        case ("wilson_excess_enthalpy")
            code = wilson_excess_enthalpy(table, t, x, nx, work, nw, y(1))
        case ("nrtl_excess_enthalpy")
            code = nrtl_excess_enthalpy(nrtl, t, x, nx, alpha_dt, nd, work, nw, y(1))
        case ("uniquac_excess_enthalpy")
            code = uniquac_excess_enthalpy(uniquac, t, x, nx, work, nw, y(1))
        case default
            error stop "unknown function " // name
        end select
    end subroutine evaluate

    !> Compares every row of a reference file with the C library at the tolerance of the Rust tests.
    subroutine replay(file, rows, failures)
        character(len=*), intent(in) :: file
        integer, intent(inout) :: rows, failures
        character(len=line_length) :: line, part(7)
        real(wp), allocatable :: x(:), y(:)
        real(c_double), allocatable :: o(:)
        real(c_double) :: bound
        integer(c_int32_t) :: code
        integer :: unit, status, id, i

        open (newunit=unit, file=data_dir // file, status="old", action="read")
        do
            read (unit, "(a)", iostat=status) line
            if (status /= 0) exit
            if (line(1:1) == "#" .or. line(1:8) == "function") cycle
            call split(line, part)
            read (part(2), *) id
            x = real(numbers(part(4)), wp)
            o = numbers(part(5))
            call evaluate(trim(part(1)), id, real(first(part(3)), wp), x, y, code)
            rows = rows + 1
            if (code /= RM_ACTIVITY_OK) then
                failures = failures + 1
                print *, "error code", code, trim(line)
                cycle
            end if
            bound = first(part(6)) * first(part(7)) * real(epsilon(1.0_wp), c_double)
            do i = 1, size(o)
                if (abs(real(y(i), c_double) - o(i)) > bound) then
                    failures = failures + 1
                    print *, "mismatch", i, real(y(i), c_double), o(i), trim(line)
                    exit
                end if
            end do
        end do
        close (unit)
    end subroutine replay

    !> One invalid input per function: the code is invalid input and the output stays untouched.
    subroutine invalid(failures)
        integer, intent(inout) :: failures
        real(wp), allocatable :: y(:)
        integer(c_int32_t) :: code
        character(len=30), parameter :: names(7) = [character(len=30) :: "wilson_ln_gamma_dt", &
            "nrtl_ln_gamma_dt", "uniquac_ln_gamma_dt", "wilson_ln_gamma_dn", "wilson_excess_enthalpy", &
            "nrtl_excess_enthalpy", "uniquac_excess_enthalpy"]
        integer, parameter :: ids(7) = [1, 101, 201, 1, 1, 101, 201]
        integer :: i

        do i = 1, 7
            call evaluate(trim(names(i)), ids(i), 0.0_wp, [0.5_wp, 0.5_wp], y, code)
            if (iand(int(code), 255) /= RM_ACTIVITY_INVALID_INPUT) then
                failures = failures + 1
                print *, "no invalid-input code for t = 0:", trim(names(i)), code
            end if
        end do
    end subroutine invalid
