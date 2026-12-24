! Checks the measured calls of the Fortran module: the plain calls stay the same, the numbers agree with
! tests/data/uncertain_reference.tsv, the covariance, the errors and the notes. RICEMATH_FLUIDNETWORK_ROOT
! names the repository (default ..).
program uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use checks
  use ricemath_fluidnetwork
  implicit none
  integer :: faults

  faults = 0
  call plain_matches(faults)
  call reference(faults)
  call covariance(faults)
  call errors(faults)
  call seams(faults)
  call single(faults)
  if (faults /= 0) error stop 'the measured checks failed'
  print *, 'measured checks passed'

contains

  logical function same_bits(a, b)
    real(c_double), intent(in) :: a, b
    same_bits = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function same_bits

  logical function close_to(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    close_to = abs(a - b) <= tol*max(abs(b), 1.0e-12_c_double)
  end function close_to

  type(RmMeasured) function exact(x)
    real(c_double), intent(in) :: x
    exact = RmMeasured(x, 0.0_c_double)
  end function exact

  ! The plain call and the measured call give the same nominal bits; the plain call has its own generic name.
  subroutine plain_matches(faults)
    integer, intent(inout) :: faults
    real(c_double) :: plain, pair(2), lossp(2), tank
    type(RmMeasuredOut) :: m1, m2(2)
    integer(c_int32_t) :: s1, s2
    s1 = rm_fluidnetwork_reynolds(0.05_c_double, 0.3_c_double, 1.0e-6_c_double, plain)
    s2 = rm_fluidnetwork_reynolds(exact(0.05_c_double), exact(0.3_c_double), exact(1.0e-6_c_double), m1)
    call expect(s1 == 0 .and. s2 == 0, 'reynolds status', faults)
    call expect(same_bits(plain, m1%value), 'reynolds bits', faults)
    call expect(m1%std_dev == 0.0_c_double .and. m1%note == 0, 'reynolds exact inputs', faults)
    s1 = rm_fluidnetwork_colebrook_friction_factor(1.0e5_c_double, 1.0e-3_c_double, pair)
    s2 = rm_fluidnetwork_colebrook_friction_factor(exact(1.0e5_c_double), exact(1.0e-3_c_double), m2)
    call expect(s1 == 0 .and. s2 == 0, 'colebrook status', faults)
    call expect(same_bits(pair(1), m2(1)%value) .and. same_bits(pair(2), m2(2)%value), 'colebrook bits', faults)
    s1 = rm_fluidnetwork_darcy_weisbach_loss(0.05_c_double, 100.0_c_double, 0.3_c_double, 1.0e-4_c_double, &
        1.0e-6_c_double, lossp)
    s2 = rm_fluidnetwork_darcy_weisbach_loss(exact(0.05_c_double), exact(100.0_c_double), exact(0.3_c_double), &
        exact(1.0e-4_c_double), exact(1.0e-6_c_double), m2)
    call expect(s1 == 0 .and. s2 == 0, 'darcy_weisbach_loss status', faults)
    call expect(same_bits(lossp(1), m2(1)%value) .and. same_bits(lossp(2), m2(2)%value), 'loss bits', faults)
    s1 = rm_fluidnetwork_tank_cmix_step(100.0_c_double, 0.5_c_double, 1.0_c_double, 0.2_c_double, 0.1_c_double, &
        10.0_c_double, tank)
    s2 = rm_fluidnetwork_tank_cmix_step(exact(100.0_c_double), exact(0.5_c_double), exact(1.0_c_double), &
        exact(0.2_c_double), exact(0.1_c_double), exact(10.0_c_double), m1)
    call expect(s1 == 0 .and. s2 == 0 .and. same_bits(tank, m1%value), 'tank_cmix_step', faults)
  end subroutine plain_matches

  ! Each row of the reference file: the gradient of the measured call agrees with the high precision value.
  subroutine reference(faults)
    integer, intent(inout) :: faults
    character(len=:), allocatable :: root
    character(len=2048) :: line
    character(len=64) :: name
    character(len=256) :: path
    integer :: unit, ios, n, rows, length
    root = '..'
    call get_environment_variable('RICEMATH_FLUIDNETWORK_ROOT', path, length)
    if (length > 0) root = trim(path)
    open (newunit=unit, file=root//'/tests/data/uncertain_reference.tsv', status='old', action='read', iostat=ios)
    call expect(ios == 0, 'open uncertain_reference.tsv', faults)
    if (ios /= 0) return
    rows = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      n = index(line, char(9))
      name = line(1:n - 1)
      call check_row(trim(name), line(n + 1:), faults)
      rows = rows + 1
    end do
    close (unit)
    call expect(rows >= 48, 'reference rows', faults)
  end subroutine reference

  subroutine check_row(name, rest, faults)
    character(len=*), intent(in) :: name, rest
    integer, intent(inout) :: faults
    character(len=:), allocatable :: inputs, derivs
    real(c_double) :: x(6), d(6), grad(2, 6)
    type(RmMeasured) :: m(6)
    type(RmMeasuredOut) :: o(2)
    integer :: t1, t2, t3, output, nin, nout, j
    integer(c_int32_t) :: status
    t1 = index(rest, char(9))
    read (rest(1:t1 - 1), *) output
    t2 = t1 + index(rest(t1 + 1:), char(9))
    inputs = rest(t1 + 1:t2 - 1)
    derivs = rest(t2 + 1:)
    t3 = len(derivs)
    nin = 1 + count([(inputs(j:j) == ',', j=1, len(inputs))])
    x = 0
    d = 0
    read (inputs, *) x(1:nin)
    read (derivs(1:t3), *) d(1:nin)
    m = [(exact(x(j)), j=1, 6)]
    grad = 0
    select case (name)
    case ('hazen_williams_resistance')
      nout = 1
      status = rm_fluidnetwork_hazen_williams_resistance(m(1), m(2), m(3), o(1), grad=grad(1:1, 1:3))
    case ('hazen_williams_loss')
      nout = 2
      status = rm_fluidnetwork_hazen_williams_loss(m(1), m(2), m(3), m(4), o, grad=grad(1:2, 1:4))
    case ('manning_loss')
      nout = 2
      status = rm_fluidnetwork_manning_loss(m(1), m(2), m(3), m(4), o, grad=grad(1:2, 1:4))
    case ('emitter_flow')
      nout = 2
      status = rm_fluidnetwork_emitter_flow(m(1), m(2), m(3), o, grad=grad(1:2, 1:3))
    case default
      call expect(.false., 'unknown reference function '//name, faults)
      return
    end select
    call expect(status == 0, 'reference status '//name, faults)
    if (status /= 0 .or. output >= nout) return
    do j = 1, nin
      call expect(close_to(grad(output + 1, j), d(j), 1.0e-9_c_double), 'reference gradient '//name, faults)
    end do
  end subroutine check_row

  ! The variance is the full covariance sum; no matrix means the identity; exact inputs give zero.
  subroutine covariance(faults)
    integer, intent(inout) :: faults
    type(RmMeasured) :: q, dia, nu
    type(RmMeasuredOut) :: a, b, c
    real(c_double) :: grad(1, 3), corr(3, 3), id(3, 3), var, gs(3)
    integer :: i
    q = RmMeasured(0.05_c_double, 0.002_c_double)
    dia = RmMeasured(0.3_c_double, 0.01_c_double)
    nu = RmMeasured(1.0e-6_c_double, 2.0e-8_c_double)
    id = 0
    forall (i=1:3) id(i, i) = 1
    corr = id
    corr(1, 2) = 0.4_c_double
    corr(2, 1) = 0.4_c_double
    corr(2, 3) = -0.3_c_double
    corr(3, 2) = -0.3_c_double
    call expect(rm_fluidnetwork_reynolds(q, dia, nu, a, grad=grad) == 0, 'covariance omitted', faults)
    call expect(rm_fluidnetwork_reynolds(q, dia, nu, b, corr=id) == 0, 'covariance identity', faults)
    call expect(same_bits(a%std_dev, b%std_dev) .or. close_to(a%std_dev, b%std_dev, 1.0e-14_c_double), &
        'identity is the default', faults)
    gs = grad(1, :)*[q%std_dev, dia%std_dev, nu%std_dev]
    call expect(close_to(a%std_dev**2, sum(gs**2), 1.0e-9_c_double), 'independent variance', faults)
    call expect(rm_fluidnetwork_reynolds(q, dia, nu, c, corr=corr) == 0, 'covariance explicit', faults)
    var = dot_product(gs, matmul(corr, gs))
    call expect(close_to(c%std_dev**2, var, 1.0e-9_c_double), 'correlated variance', faults)
    call expect(rm_fluidnetwork_reynolds(exact(0.05_c_double), exact(0.3_c_double), exact(1.0e-6_c_double), c, &
        corr=corr) == 0, 'exact status', faults)
    call expect(c%std_dev == 0.0_c_double, 'all exact inputs', faults)
    call expect(rm_fluidnetwork_reynolds(q, dia, nu, c, corr=reshape(spread(0.0_c_double, 1, 4), [2, 2])) /= 0, &
        'a matrix of the wrong size is refused', faults)
  end subroutine covariance

  ! A bad std_dev or a bad nominal value is an error with a detail; a valid input near its limit is a success.
  subroutine errors(faults)
    integer, intent(inout) :: faults
    type(RmMeasuredOut) :: o
    type(RmFluidnetworkErrorDetail) :: detail
    real(c_double) :: bad(3)
    integer :: k
    integer(c_int32_t) :: status
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), ieee_value(1.0_c_double, ieee_quiet_nan)]
    do k = 1, 3
      o = RmMeasuredOut(-7.0_c_double, -7.0_c_double, -7)
      status = rm_fluidnetwork_reynolds(exact(0.05_c_double), RmMeasured(0.3_c_double, bad(k)), &
          exact(1.0e-6_c_double), o, detail)
      call expect(status /= 0, 'bad std_dev is an error', faults)
      call expect(index(rm_text_of(detail%field)//rm_text_of(detail%reason), 'std_dev') > 0, 'the error names std_dev', faults)
      call expect(o%value == -7.0_c_double .and. o%note == -7, 'a failed call leaves the output', faults)
    end do
    status = rm_fluidnetwork_reynolds(exact(0.05_c_double), exact(-0.3_c_double), exact(1.0e-6_c_double), o, detail)
    call expect(rm_fluidnetwork_error_kind(status) == RM_FLUIDNETWORK_INVALID_INPUT, 'bad nominal is an error', faults)
    call expect(index(rm_text_of(detail%field), 'diameter') > 0, 'the error names the input', faults)
    ! re must be more than 0; two standard deviations of 700 leave that range.
    status = rm_fluidnetwork_darcy_friction_factor(RmMeasured(1000.0_c_double, 700.0_c_double), &
        exact(1.0e-3_c_double), o, detail)
    call expect(status == 0, 'near limit is a success', faults)
    call expect(rm_note_kind(o%note) == RM_FLUID_NETWORK_NOTE_NEAR_LIMIT, 'near_limit kind', faults)
    call expect(rm_note_input(o%note) == 1, 'near_limit names input 1', faults)
    call expect(index(rm_note_text(o%note, rm_fluidnetwork_darcy_friction_factor_inputs), 'near_limit: re') > 0, &
        'note text names the input', faults)
    call expect(o%value > 0.0_c_double .and. o%std_dev >= 0.0_c_double, 'near_limit gives the full result', faults)
    call expect(len(rm_note_text(RM_FLUID_NETWORK_NOTE_NONE)) >= 0, 'note none text', faults)
  end subroutine errors

  ! Near a seam the call gives a success with a note, or marks an output unavailable; it never gives NaN
  ! without the note unavailable, and a zero standard deviation gives a finite result.
  subroutine seams(faults)
    integer, intent(inout) :: faults
    type(RmMeasuredOut) :: o(2)
    type(RmFluidnetworkErrorDetail) :: detail
    real(c_double) :: grad(2, 5), sigma
    integer(c_int32_t) :: status
    integer :: i, k
    do i = 0, 4
      sigma = 0.0_c_double
      if (i > 0) sigma = 10.0_c_double**(i - 4)
      status = rm_fluidnetwork_pressure_demand(exact(1.0_c_double), exact(0.0_c_double), exact(20.0_c_double), &
          RmMeasured(0.0_c_double, sigma), exact(0.5_c_double), o, detail, grad=grad)
      if (status /= 0) then
        call expect(i > 0, 'a zero standard deviation at a seam gives a result', faults)
        cycle
      end if
      do k = 1, 2
        call expect(rm_note_kind(o(k)%note) <= RM_FLUID_NETWORK_NOTE_UNAVAILABLE, 'note kind', faults)
        if (rm_note_kind(o(k)%note) == RM_FLUID_NETWORK_NOTE_UNAVAILABLE) then
          call expect(ieee_is_nan(o(k)%value) .and. ieee_is_nan(o(k)%std_dev), 'unavailable is NaN', faults)
          call expect(index(rm_note_text(o(k)%note), 'unavailable') > 0, 'unavailable note text', faults)
        else
          call expect(ieee_is_finite(o(k)%value) .and. ieee_is_finite(o(k)%std_dev), 'usable output', faults)
          call expect(o(k)%std_dev >= 0.0_c_double, 'standard deviation', faults)
        end if
        if (rm_note_kind(o(k)%note) == RM_FLUID_NETWORK_NOTE_NEAR_LIMIT) then
          call expect(index(rm_note_text(o(k)%note), 'near_limit') > 0, 'near_limit note text', faults)
        end if
      end do
    end do
  end subroutine seams

  subroutine single(faults)
    integer, intent(inout) :: faults
    type(RmMeasured_f32) :: q
    type(RmMeasuredOut_f32) :: o
    real(c_float) :: plain
    q = RmMeasured_f32(0.05_c_float, 0.001_c_float)
    call expect(rm_fluidnetwork_reynolds_f32(q, RmMeasured_f32(0.3_c_float, 0.0_c_float), &
        RmMeasured_f32(1.0e-6_c_float, 0.0_c_float), o) == 0, 'single status', faults)
    call expect(rm_fluidnetwork_reynolds_f32(0.05_c_float, 0.3_c_float, 1.0e-6_c_float, plain) == 0, &
        'single plain', faults)
    call expect(plain == o%value .and. o%std_dev > 0.0_c_float, 'single value', faults)
  end subroutine single
end program uncertain
