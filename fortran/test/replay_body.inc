! Replays every row of one fixture file. The including module sets wp (the precision)
! and renames the _f32 names of the binding for single precision.
    real(wp), allocatable, target :: cb_a(:), cb_b(:), cb_e(:), cb_f(:)
    type(interaction_t) :: cb_table
    real(wp) :: cb_t
    integer :: cb_n

contains

    function wilson_callback(x, n, ln_gamma) result(status) bind(c, name="")
        integer(c_size_t), value :: n
        real(wp), intent(in) :: x(n)
        real(wp), intent(out) :: ln_gamma(n)
        real(wp) :: status
        real(c_double) :: work(64)
        integer(c_int32_t) :: code

        code = wilson_ln_gamma(cb_table, cb_t, x, n, work, size(work, kind=c_size_t), ln_gamma, n)
        status = 0
        if (code /= 0) status = ieee_value(status, ieee_quiet_nan)
    end function wilson_callback

    function field(id, name) result(values)
        integer, intent(in) :: id
        character(len=*), intent(in) :: name
        real(wp), allocatable :: values(:)

        values = real(case_field(id, name), wp)
    end function field

    function one(id, name) result(value)
        integer, intent(in) :: id
        character(len=*), intent(in) :: name
        real(wp) :: value
        real(wp), allocatable :: values(:)

        values = field(id, name)
        value = values(1)
    end function one

    ! The length that the case sets, else the usual length.
    function length_of(id, name, usual) result(length)
        integer, intent(in) :: id, usual
        character(len=*), intent(in) :: name
        integer :: length
        real(c_double), allocatable :: values(:)

        values = case_field(id, name)
        length = usual
        if (size(values) > 0) length = int(values(1))
    end function length_of

    subroutine call_row(name, id, t, x, y, code, detail)
        character(len=*), intent(in) :: name
        integer, intent(in) :: id
        real(wp), intent(in) :: t, x(:)
        real(wp), allocatable, intent(out) :: y(:)
        integer(c_int32_t), intent(out) :: code
        type(rm_activity_error_detail), intent(out) :: detail
        real(wp), allocatable, target :: a(:), b(:), e(:), f(:), r(:), q(:), nu(:), v(:), delta(:), alpha(:)
        integer(c_size_t), allocatable, target :: main(:)
        real(wp), allocatable :: psat(:), out(:), dew_work(:)
        real(c_double), allocatable :: work(:)
        real(wp) :: single
        type(interaction_t) :: table
        type(nrtl_t) :: nrtl
        type(uniquac_t) :: uniquac
        type(regular_t) :: regular
        type(unifac_t) :: unifac
        integer(c_size_t) :: nx, nw, no, needed
        integer :: n, m, pm, i

        nx = size(x, kind=c_size_t)
        if (index(name, "margules") == 1 .or. index(name, "van_laar") == 1) then
            allocate (y(2))
            y = 0
            select case (name)
            case ("margules_ln_gamma")
                code = margules_ln_gamma(one(id, "a12"), one(id, "a21"), x(1), y, detail)
            case ("margules_gibbs_excess")
                code = margules_gibbs_excess(one(id, "a12"), one(id, "a21"), x(1), y(1), detail)
            case ("van_laar_ln_gamma")
                code = van_laar_ln_gamma(one(id, "a12"), one(id, "a21"), x(1), y, detail)
            case ("van_laar_gibbs_excess")
                code = van_laar_gibbs_excess(one(id, "a12"), one(id, "a21"), x(1), y(1), detail)
            case default
                error stop "unknown function " // name
            end select
            return
        end if

        n = length_of(id, "n", size(x))
        a = field(id, "a")
        b = field(id, "b")
        e = field(id, "e")
        f = field(id, "f")

        if (index(name, "regular") == 1) then
            v = field(id, "v")
            delta = field(id, "delta")
            n = size(v)
            regular = regular_model(v, delta)
            allocate (out(length_of(id, "out", size(x))))
            out = 0
            no = size(out, kind=c_size_t)
            select case (name)
            case ("regular_ln_gamma")
                code = regular_ln_gamma(regular, t, x, nx, out, no, detail)
                y = out
            case ("regular_flory_huggins_ln_gamma")
                code = regular_flory_huggins_ln_gamma(regular, t, x, nx, out, no, detail)
                y = out
            case ("regular_gibbs_excess")
                allocate (y(1))
                code = regular_gibbs_excess(regular, t, x, nx, y(1), detail)
            case ("regular_flory_huggins_gibbs_excess")
                allocate (y(1))
                code = regular_flory_huggins_gibbs_excess(regular, t, x, nx, y(1), detail)
            case default
                error stop "unknown function " // name
            end select
            return
        end if

        allocate (out(length_of(id, "out", n)))
        out = 0
        no = size(out, kind=c_size_t)

        if (index(name, "unifac") == 1) then
            r = field(id, "R")
            q = field(id, "Q")
            nu = field(id, "nu")
            main = int(case_field(id, "main"), c_size_t)
            m = length_of(id, "m", 0)
            pm = length_of(id, "pm", m)
            unifac = unifac_model(unifac_groups(n, m, r, q, main, nu), interaction_table(pm, a, b, e, f))
            needed = 0
            code = unifac_work_len(int(n, c_size_t), size(r, kind=c_size_t), needed)
            nw = length_of(id, "work", int(needed))
            allocate (work(nw))
            select case (name)
            case ("unifac_ln_gamma")
                code = unifac_ln_gamma(unifac, t, x, nx, work, nw, out, no, detail)
                y = out
            case ("unifac_dortmund_ln_gamma")
                code = unifac_dortmund_ln_gamma(unifac, t, x, nx, work, nw, out, no, detail)
                y = out
            case ("unifac_gibbs_excess")
                allocate (y(1))
                code = unifac_gibbs_excess(unifac, t, x, nx, work, nw, y(1), detail)
            case ("unifac_dortmund_gibbs_excess")
                allocate (y(1))
                code = unifac_dortmund_gibbs_excess(unifac, t, x, nx, work, nw, y(1), detail)
            case default
                error stop "unknown function " // name
            end select
            return
        end if

        table = interaction_table(n, a, b, e, f)
        if (name == "bubble_pressure" .or. name == "dew_pressure") then
            psat = field(id, "psat")
            cb_a = a
            cb_b = b
            cb_e = e
            cb_f = f
            cb_table = interaction_table(n, cb_a, cb_b, cb_e, cb_f)
            cb_t = t
            allocate (dew_work(length_of(id, "work", n)))
            single = 0
            if (name == "bubble_pressure") then
                code = bubble_pressure(psat, size(psat, kind=c_size_t), x, nx, c_funloc(wilson_callback), &
                    out, no, single, detail)
            else
                code = dew_pressure(psat, size(psat, kind=c_size_t), x, nx, c_funloc(wilson_callback), &
                    dew_work, size(dew_work, kind=c_size_t), out, no, single, detail)
            end if
            y = [single, (out(i), i=1, size(out))]
            return
        end if

        select case (name)
        case ("wilson_ln_gamma")
            nw = length_of(id, "work", RM_ACTIVITY_WILSON_WORK * n)
            allocate (work(nw))
            code = wilson_ln_gamma(table, t, x, nx, work, nw, out, no, detail)
            y = out
        case ("nrtl_ln_gamma", "nrtl_gibbs_excess")
            alpha = field(id, "alpha")
            nrtl = nrtl_model(table, alpha)
            if (name == "nrtl_ln_gamma") then
                nw = length_of(id, "work", RM_ACTIVITY_NRTL_WORK * n)
                allocate (work(nw))
                code = nrtl_ln_gamma(nrtl, t, x, nx, work, nw, out, no, detail)
                y = out
            else
                allocate (y(1))
                code = nrtl_gibbs_excess(nrtl, t, x, nx, y(1), detail)
            end if
        case ("uniquac_ln_gamma", "uniquac_gibbs_excess")
            r = field(id, "r")
            q = field(id, "q")
            uniquac = uniquac_model(table, r, q)
            if (name == "uniquac_ln_gamma") then
                nw = length_of(id, "work", RM_ACTIVITY_UNIQUAC_WORK * n)
                allocate (work(nw))
                code = uniquac_ln_gamma(uniquac, t, x, nx, work, nw, out, no, detail)
                y = out
            else
                allocate (y(1))
                code = uniquac_gibbs_excess(uniquac, t, x, nx, y(1), detail)
            end if
        case ("wilson_gibbs_excess")
            allocate (y(1))
            code = wilson_gibbs_excess(table, t, x, nx, y(1), detail)
        case default
            error stop "unknown function " // name
        end select
    end subroutine call_row

    subroutine replay(file, rows, failures)
        character(len=*), intent(in) :: file
        integer, intent(out) :: rows
        integer, intent(inout) :: failures
        character(len=line_length) :: line
        character(len=line_length) :: part(9)
        real(wp), allocatable :: x(:), y(:)
        real(wp) :: t
        real(c_double) :: o, scale, k, bound
        type(rm_activity_error_detail) :: detail
        integer(c_int32_t) :: code
        integer :: unit, status, id, i
        logical :: ok, header

        rows = 0
        header = .true.
        open (newunit=unit, file=fixtures // file, status="old", action="read")
        do
            read (unit, "(a)", iostat=status) line
            if (status /= 0) exit
            if (line(1:1) == "#") cycle
            if (header) then
                header = .false.
                cycle
            end if
            call split(line, part)
            rows = rows + 1
            read (part(2), *) id
            t = 0
            if (trim(part(3)) /= "-") read (part(3), *) t
            x = real(numbers(part(4)), wp)
            call call_row(trim(part(1)), id, t, x, y, code, detail)
            if (trim(part(6)) == "NoValue") then
                ok = error_kind(code) == RM_ACTIVITY_NO_VALUE
            else if (index(part(6), "InvalidInput:") == 1) then
                ok = error_kind(code) == RM_ACTIVITY_INVALID_INPUT &
                    .and. detail_text(detail%field) == trim(part(6)(14:))
            else
                read (part(5), *) i
                read (part(7), *) o
                read (part(8), *) scale
                read (part(9), *) k
                bound = k * real(epsilon(t), c_double) * scale
                ok = code == 0
                if (ok) ok = abs(real(y(i + 1), c_double) - o) <= bound
            end if
            if (.not. ok) then
                failures = failures + 1
                print *, file, " row ", rows, " ", trim(part(1)), " code ", code, " ", detail_text(detail%field)
            end if
        end do
        close (unit)
    end subroutine replay
