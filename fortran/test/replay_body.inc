! The replay of one precision. The including module gives wp, tolerance, suffix and the names.

  subroutine loss_hw(index, q, out, ctx) bind(c, name='')
    integer(c_size_t), value :: index
    real(wp), value :: q
    real(wp), intent(inout) :: out(2)
    type(c_ptr), value :: ctx
    type(TPipe), pointer :: pipes(:)
    type(RmFluidnetworkErrorDetail) :: detail
    call c_f_pointer(ctx, pipes, [index + 1])
    if (c_pipe_loss(TLaw(0_c_int32_t, 0.0_wp), pipes(index + 1), q, out, detail) /= 0) then
      out = ieee_value(0.0_wp, ieee_quiet_nan)
    end if
  end subroutine loss_hw

  subroutine pipes_from(v, pipes)
    real(wp), intent(in) :: v(:)
    type(TPipe), intent(inout) :: pipes(:)
    integer :: i, b
    do i = 1, size(v)/7
      b = 7*(i - 1)
      pipes(i) = TPipe(int(v(b + 1), c_size_t), int(v(b + 2), c_size_t), v(b + 3), v(b + 4), &
                       v(b + 5), v(b + 6), int(v(b + 7), c_int32_t))
    end do
  end subroutine pipes_from

  function gga_row(a, got, detail) result(st)
    real(wp), intent(in) :: a(0:)
    real(wp), intent(out) :: got
    type(RmFluidnetworkErrorDetail), intent(inout) :: detail
    integer(c_int32_t) :: st
    type(TJunction), allocatable, target :: j(:)
    type(TFixedHead), allocatable, target :: f(:)
    type(TPipe), allocatable, target :: p(:)
    integer(c_int8_t), allocatable, target :: scratch(:)
    real(wp), allocatable :: work(:), heads(:), flows(:)
    type(TStats) :: stats
    type(TNetwork) :: net
    integer :: nj, nf, np, i, pos
    integer(c_size_t) :: nw
    got = 0
    nj = int(a(2))
    nf = int(a(3))
    np = int(a(4))
    allocate (j(max(1, nj)), f(max(1, nf)), p(max(1, np)), scratch(128*(nj + nf + np + 1)))
    pos = 5
    do i = 1, nj
      j(i) = TJunction(a(pos), a(pos + 1))
      pos = pos + 2
    end do
    do i = 1, nf
      f(i) = TFixedHead(a(pos))
      pos = pos + 1
    end do
    call pipes_from(a(pos:pos + 7*np - 1), p)
    st = c_work_len(int(nj, c_size_t), int(np, c_size_t), nw, detail)
    if (st /= 0) return
    allocate (work(max(1_c_size_t, nw)), heads(max(1, nj)), flows(max(1, np)))
    net = TNetwork(TSlice_RmJunction(c_loc(j), int(nj, c_size_t)), &
                   TSlice_RmFixedHead(c_loc(f), int(nf, c_size_t)), &
                   TSlice_RmPipe(c_loc(p), int(np, c_size_t)), &
                   RmSlice_u8(c_loc(scratch), int(size(scratch), c_size_t)))
    st = c_gga_solve(net, c_funloc(loss_hw), c_loc(p), TOptions(tolerance, 100_c_size_t), &
                     work, nw, heads, int(nj, c_size_t), flows, int(np, c_size_t), stats, detail)
    if (st /= 0) return
    if (int(a(0)) == 0) then
      got = heads(int(a(1)) + 1)
    else
      got = flows(int(a(1)) + 1)
    end if
  end function gga_row

  function eps_row(a, got, detail) result(st)
    real(wp), intent(in) :: a(0:)
    real(wp), intent(out) :: got
    type(RmFluidnetworkErrorDetail), intent(inout) :: detail
    integer(c_int32_t) :: st
    type(TJunction), allocatable, target :: j(:)
    type(TFixedHead), allocatable, target :: f(:)
    type(TTank), allocatable, target :: t(:)
    type(TPipe), allocatable, target :: p(:)
    integer(c_int8_t), allocatable, target :: scratch(:)
    real(wp), allocatable, target :: work(:), pattern(:), heads(:), flows(:), levels(:)
    type(TEpsModel) :: model
    integer :: nj, nf, nt, np, npat, steps, i, pos
    integer(c_size_t) :: nw
    got = 0
    nj = int(a(2))
    nf = int(a(3))
    nt = int(a(4))
    np = int(a(5))
    steps = int(a(6))
    npat = int(a(9))
    allocate (j(max(1, nj)), f(max(1, nf)), t(max(1, nt)), p(max(1, np)), pattern(max(1, npat)))
    allocate (scratch(1048576))
    pos = 10
    do i = 1, nj
      j(i) = TJunction(a(pos), a(pos + 1))
      pos = pos + 2
    end do
    do i = 1, nf
      f(i) = TFixedHead(a(pos))
      pos = pos + 1
    end do
    do i = 1, nt
      t(i) = TTank(a(pos), a(pos + 1), a(pos + 2), a(pos + 3), a(pos + 4))
      pos = pos + 5
    end do
    call pipes_from(a(pos:pos + 7*np - 1), p)
    pos = pos + 7*np
    pattern(1:npat) = a(pos:pos + npat - 1)
    st = c_work_len(int(nj, c_size_t), int(np, c_size_t), nw, detail)
    if (st /= 0) return
    allocate (work(max(1_c_size_t, nw)), heads(max(1, steps*nj)), flows(max(1, steps*np)))
    allocate (levels(max(1, (steps + 1)*nt)))
    model = TEpsModel(TSlice_RmJunction(c_loc(j), int(nj, c_size_t)), &
                      TSlice_RmFixedHead(c_loc(f), int(nf, c_size_t)), &
                      TSlice_RmTank(c_loc(t), int(nt, c_size_t)), &
                      TSlice_RmPipe(c_loc(p), int(np, c_size_t)), TLaw(0_c_int32_t, 0.0_wp), &
                      TSlice(c_loc(pattern), int(npat, c_size_t)), a(8), a(7), int(steps, c_size_t))
    st = c_eps_run(model, TOptions(tolerance, 100_c_size_t), &
                   TEpsBuffers(TSlice(c_loc(work), nw), &
                               RmSlice_u8(c_loc(scratch), int(size(scratch), c_size_t))), &
                   TEpsResults(TSlice(c_loc(heads), int(steps*nj, c_size_t)), &
                               TSlice(c_loc(flows), int(steps*np, c_size_t)), &
                               TSlice(c_loc(levels), int((steps + 1)*nt, c_size_t))), detail)
    if (st /= 0) return
    select case (int(a(0)))
    case (0)
      got = heads(int(a(1)) + 1)
    case (1)
      got = flows(int(a(1)) + 1)
    case default
      got = levels(int(a(1)) + 1)
    end select
  end function eps_row

  function inp_row(name, a, root, got, detail) result(st)
    character(len=*), intent(in) :: name, root
    real(wp), intent(in) :: a(0:)
    real(wp), intent(out) :: got
    type(RmFluidnetworkErrorDetail), intent(inout) :: detail
    integer(c_int32_t) :: st
    character(len=14), parameter :: files(8) = [character(len=14) :: 'net_1', 'net_2', &
      'bad_node', 'bad_number', 'bad_status', 'before_section', 'few_fields', 'bad_units']
    character(kind=c_char, len=:), allocatable :: text
    type(RmInpCounts) :: n
    type(RmInpOptions) :: options
    type(RmText), allocatable, target :: jid(:), fid(:), tid(:), pid(:)
    type(TJunction), allocatable, target :: j(:)
    type(TFixedHead), allocatable, target :: f(:)
    type(TTank), allocatable, target :: t(:)
    type(TPipe), allocatable, target :: p(:)
    integer(c_int8_t), allocatable, target :: scratch(:)
    type(TInpTables) :: tables
    integer(c_size_t) :: length
    integer :: unit, bytes, k, i
    got = 0
    open (newunit=unit, file=root//'/tests/fixtures/'//trim(files(int(a(0))))//'.inp', &
          access='stream', form='unformatted', status='old', action='read')
    inquire (unit=unit, size=bytes)
    allocate (character(kind=c_char, len=bytes) :: text)
    read (unit) text
    close (unit)
    length = int(bytes, c_size_t)
    st = c_inp_counts(text, length, n, detail)
    if (st /= 0) return
    if (name == 'inp_counts') then
      select case (int(a(1)))
      case (0)
        got = real(n%junctions, wp)
      case (1)
        got = real(n%reservoirs, wp)
      case (2)
        got = real(n%tanks, wp)
      case default
        got = real(n%pipes, wp)
      end select
      return
    end if
    allocate (jid(max(1_c_size_t, n%junctions)), j(max(1_c_size_t, n%junctions)))
    allocate (fid(max(1_c_size_t, n%reservoirs)), f(max(1_c_size_t, n%reservoirs)))
    allocate (tid(max(1_c_size_t, n%tanks)), t(max(1_c_size_t, n%tanks)))
    allocate (pid(max(1_c_size_t, n%pipes)), p(max(1_c_size_t, n%pipes)))
    allocate (scratch(128*(n%junctions + n%reservoirs + n%tanks + n%pipes + 1)))
    tables = TInpTables(RmSlice_RmText(c_loc(jid), n%junctions), &
                        TSlice_RmJunction(c_loc(j), n%junctions), &
                        RmSlice_RmText(c_loc(fid), n%reservoirs), &
                        TSlice_RmFixedHead(c_loc(f), n%reservoirs), &
                        RmSlice_RmText(c_loc(tid), n%tanks), TSlice_RmTank(c_loc(t), n%tanks), &
                        RmSlice_RmText(c_loc(pid), n%pipes), TSlice_RmPipe(c_loc(p), n%pipes), &
                        RmSlice_u8(c_loc(scratch), int(size(scratch), c_size_t)))
    st = c_inp_read(text, length, tables, options, detail)
    if (st /= 0) return
    k = int(a(1))
    i = int(a(2)) + 1
    select case (k)
    case (0)
      got = j(i)%elevation
    case (1)
      got = j(i)%demand
    case (2)
      got = f(i)%head
    case (3)
      got = t(i)%elevation
    case (4)
      got = t(i)%init_level
    case (5)
      got = t(i)%min_level
    case (6)
      got = t(i)%max_level
    case (7)
      got = t(i)%diameter
    case (8)
      got = real(p(i)%start, wp)
    case (9)
      got = real(p(i)%end, wp)
    case (10)
      got = p(i)%length
    case (11)
      got = p(i)%diameter
    case (12)
      got = p(i)%roughness
    case (13)
      got = p(i)%minor_loss
    case (14)
      got = real(p(i)%open, wp)
    case (15)
      got = real(options%units, wp)
    case default
      got = real(options%headloss, wp)
    end select
  end function inp_row

  !> Calls the function of one fixture row; st is the C status.
  function call_row(name, a, root, got, detail) result(st)
    character(len=*), intent(in) :: name, root
    real(wp), intent(in) :: a(0:)
    real(wp), intent(out) :: got
    type(RmFluidnetworkErrorDetail), intent(inout) :: detail
    integer(c_int32_t) :: st
    real(wp) :: two(2), three(3), points(2, 3), factor
    type(TTank) :: tank
    integer :: e, n
    got = 0
    two = 0
    three = 0
    factor = 0
    e = 0
    if (size(a) > 0) e = int(min(max(a(0), 0.0_wp), 2.0_wp))
    select case (name)
    case ('hazen_williams_loss')
      st = c_hazen_williams_loss(a(1), a(2), a(3), a(4), two, detail)
      got = two(e + 1)
    case ('darcy_weisbach_loss')
      st = c_darcy_weisbach_loss(a(1), a(2), a(3), a(4), a(5), two, detail)
      got = two(e + 1)
    case ('manning_loss')
      st = c_manning_loss(a(1), a(2), a(3), a(4), two, detail)
      got = two(e + 1)
    case ('minor_loss')
      st = c_minor_loss(a(1), a(2), a(3), two, detail)
      got = two(e + 1)
    case ('emitter_flow')
      st = c_emitter_flow(a(1), a(2), a(3), two, detail)
      got = two(e + 1)
    case ('pressure_demand')
      st = c_pressure_demand(a(1), a(2), a(3), a(4), a(5), two, detail)
      got = two(e + 1)
    case ('colebrook_friction_factor')
      st = c_colebrook_friction_factor(a(1), a(2), two, detail)
      got = two(e + 1)
    case ('pump_curve_one_point')
      st = c_pump_curve_one_point(a(1), a(2), three, detail)
      got = three(e + 1)
    case ('pump_curve_three_points')
      points = reshape(a(1:6), [2, 3])
      st = c_pump_curve_three_points(points, three, detail)
      got = three(e + 1)
    case ('pump_gain')
      st = c_pump_gain(a(1:3), a(4), a(5), two, detail)
      got = two(e + 1)
    case ('pump_flow_at_head')
      st = c_pump_flow_at_head(a(1:3), a(4), a(5), two, detail)
      got = two(e + 1)
    case ('hazen_williams_resistance')
      st = c_hazen_williams_resistance(a(0), a(1), a(2), got, detail)
    case ('reynolds')
      st = c_reynolds(a(0), a(1), a(2), got, detail)
    case ('darcy_friction_factor')
      st = c_darcy_friction_factor(a(0), a(1), got, detail)
    case ('churchill_friction_factor')
      st = c_churchill_friction_factor(a(0), a(1), got, detail)
    case ('haaland_friction_factor')
      st = c_haaland_friction_factor(a(0), a(1), got, detail)
    case ('tank_area', 'tank_volume', 'tank_step', 'tank_fill_time')
      tank = TTank(a(0), a(1), a(2), a(3), a(4))
      select case (name)
      case ('tank_area')
        st = c_tank_area(tank, got, detail)
      case ('tank_volume')
        st = c_tank_volume(tank, a(5), got, detail)
      case ('tank_step')
        st = c_tank_step(tank, a(5), a(6), a(7), got, detail)
      case default
        st = c_tank_fill_time(tank, a(5), a(6), got, detail)
      end select
    case ('curve_tank_volume', 'curve_tank_level', 'curve_tank_fill_time', 'curve_tank_step')
      n = int(a(0))
      block
        real(wp) :: curve(2, max(1, n))
        curve = 0
        curve(:, 1:n) = reshape(a(1:2*n), [2, n])
        select case (name)
        case ('curve_tank_volume')
          st = c_curve_tank_volume(curve, int(n, c_size_t), a(2*n + 1), got, detail)
        case ('curve_tank_level')
          st = c_curve_tank_level(curve, int(n, c_size_t), a(2*n + 1), got, detail)
        case ('curve_tank_fill_time')
          st = c_curve_tank_fill_time(curve, int(n, c_size_t), a(2*n + 1), a(2*n + 2), got, detail)
        case default
          st = c_curve_tank_step(curve, int(n, c_size_t), a(2*n + 1), a(2*n + 2), a(2*n + 3), &
                                 got, detail)
        end select
      end block
    case ('pattern_factor')
      n = int(a(0))
      st = c_pattern_factor(a(1:n), int(n, c_size_t), a(n + 1), a(n + 2), got, detail)
    case ('pipe_loss')
      st = c_pipe_loss(TLaw(int(a(1), c_int32_t), a(2)), &
                       TPipe(0_c_size_t, 1_c_size_t, a(4), a(5), a(6), a(7), 1_c_int32_t), &
                       a(3), two, detail)
      got = two(e + 1)
    case ('flow_unit_factor')
      st = c_flow_unit_factor(int(a(0), c_int32_t), factor, detail)
      got = factor
    case ('gga_solve')
      st = gga_row(a, got, detail)
    case ('eps_run')
      st = eps_row(a, got, detail)
    case ('inp_counts', 'inp_read')
      st = inp_row(name, a, root, got, detail)
    case default
      error stop 'no Fortran call for a fixture function'
    end select
  end function call_row

  !> Replays one fixture file; counts the rows and the faults.
  subroutine replay(root, path, rows, faults)
    character(len=*), intent(in) :: root, path
    integer, intent(inout) :: rows, faults
    character(len=65536) :: line
    character(len=65536) :: col(6)
    character(len=64) :: want
    real(wp), allocatable :: a(:)
    real(wp) :: got, o, scale, k
    real(c_double) :: bound
    type(RmFluidnetworkErrorDetail) :: detail
    integer(c_int32_t) :: st, kind
    integer :: unit, ios, i, tab, n, c
    logical :: ok
    open (newunit=unit, file=root//'/tests/'//path//suffix//'.tsv', status='old', action='read')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function' .or. len_trim(line) == 0) cycle
      do i = 1, 6
        tab = index(line, char(9))
        if (tab == 0) tab = len_trim(line) + 1
        col(i) = line(:tab - 1)
        line = line(tab + 1:)
      end do
      n = 1
      do c = 1, len_trim(col(2))
        if (col(2)(c:c) == ',') n = n + 1
      end do
      allocate (a(n))
      read (col(2), *) a
      rows = rows + 1
      st = call_row(trim(col(1)), a, root, got, detail)
      if (trim(col(3)) == '-') then
        read (col(4), *) o
        read (col(5), *) scale
        read (col(6), *) k
        bound = real(k, c_double)*(real(epsilon(o), c_double)*real(scale, c_double) &
                                   + real(tiny(o), c_double))
        ok = st == 0
        if (ok) ok = got == o .or. abs(real(got, c_double) - real(o, c_double)) <= bound
      else
        want = col(3)(:len(want))
        kind = RM_FLUIDNETWORK_INVALID_INPUT
        if (want == 'NoValue') kind = RM_FLUIDNETWORK_NO_VALUE
        if (want == 'Singular') kind = RM_FLUIDNETWORK_SINGULAR
        if (want == 'NoConvergence') kind = RM_FLUIDNETWORK_NO_CONVERGENCE
        if (want(1:6) == 'Parse:') kind = RM_FLUIDNETWORK_PARSE
        ok = st /= 0
        if (ok) ok = rm_fluidnetwork_error_kind(st) == kind
        if (ok .and. kind == RM_FLUIDNETWORK_INVALID_INPUT) then
          want = want(index(want, ':') + 1:)
          if (want == 'code') want = 'units'
          ok = rm_text_of(detail%field) == trim(want)
        end if
      end if
      if (.not. ok) then
        faults = faults + 1
        if (faults <= 15) print *, 'FAULT ', path//suffix, ' ', trim(col(1)), ' ', &
          trim(col(2)(:200)), ' want ', trim(col(3)), ' ', trim(col(4)), ' got ', got, st
      end if
      deallocate (a)
    end do
    close (unit)
  end subroutine replay

  !> The calls that have no fixture rows.
  subroutine others(faults)
    integer, intent(inout) :: faults
    type(RmFluidnetworkErrorDetail) :: detail
    type(TJunction), target :: j(1)
    type(TFixedHead), target :: f(1)
    type(TPipe), target :: p(1)
    integer(c_int8_t), target :: bytes(1024)
    type(TNetwork) :: net
    real(wp) :: matrix(4), m0(4), b(2), b0(2), out
    real(wp), allocatable :: work(:)
    real(wp) :: heads(1), flows(1)
    integer(c_size_t) :: nw
    integer(c_int32_t) :: st

    call expect(c_work_len(1_c_size_t, 1_c_size_t, nw, detail) == 0 .and. nw > 0, &
                'work_len', faults)
    allocate (work(nw))
    work = 0
    heads = 0
    flows = 0
    j(1) = TJunction(0.0_wp, 0.0_wp)
    f(1) = TFixedHead(1.0_wp)
    p(1) = TPipe(0_c_size_t, 1_c_size_t, 1.0_wp, 1.0_wp, 1.0_wp, 0.0_wp, 1_c_int32_t)
    net = TNetwork(TSlice_RmJunction(c_loc(j), 1_c_size_t), &
                   TSlice_RmFixedHead(c_loc(f), 1_c_size_t), &
                   TSlice_RmPipe(c_loc(p), 1_c_size_t), RmSlice_u8(c_loc(bytes), 1024_c_size_t))
    st = c_check_slices(net, work, nw, heads, 1_c_size_t, flows, 1_c_size_t, detail)
    call expect(st == 0, 'check_slices accepts', faults)
    st = c_check_slices(net, work, nw - 1, heads, 1_c_size_t, flows, 1_c_size_t, detail)
    call expect(st /= 0, 'check_slices rejects', faults)

    matrix = [4.0_wp, 1.0_wp, 1.0_wp, 3.0_wp]
    b = [1.0_wp, 2.0_wp]
    m0 = matrix
    b0 = b
    st = c_ldlt_solve(matrix, 4_c_size_t, b, 2_c_size_t, &
                      RmSlice_u8(c_loc(bytes), 1024_c_size_t), detail)
    call expect(st == 0, 'ldlt_solve status', faults)
    call expect(maxval(abs(matmul(reshape(m0, [2, 2]), b) - b0)) <= 32*epsilon(out), &
                'ldlt_solve residual', faults)

    ! Rejected input gives a status and detail; the program goes on.
    out = -7
    st = c_reynolds(1.0_wp, -1.0_wp, 1.0_wp, out, detail)
    call expect(rm_fluidnetwork_error_kind(st) == RM_FLUIDNETWORK_INVALID_INPUT, 'kind', faults)
    call expect(out == -7, 'output unchanged', faults)
    call expect(rm_text_of(detail%field) == 'diameter', 'field name', faults)
    call expect(rm_string(rm_fluidnetwork_error_kind_name(st)) /= '', 'kind name', faults)
    call expect(c_reynolds(1.0_wp, -1.0_wp, 1.0_wp, out) == st, 'without detail', faults)
    call expect(rm_string(rm_fluidnetwork_version()) /= '', 'version', faults)
  end subroutine others
