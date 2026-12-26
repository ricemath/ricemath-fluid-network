! Checks the two curve runs of the Fortran module against tests/data/eps_curve.tsv, and one invalid curve.
! RICEMATH_FLUIDNETWORK_ROOT names the repository (default ..).
program curve
  use, intrinsic :: iso_c_binding
  use checks
  use ricemath_fluidnetwork
  implicit none
  real(c_double), parameter :: tol = 1.0e-8_c_double
  real(c_double), target :: bad(4)
  integer :: faults, unit, io, rows
  character(len=1024) :: root, line, path
  real(c_double) :: level, dt, euler, trap

  faults = 0
  rows = 0
  call get_environment_variable('RICEMATH_FLUIDNETWORK_ROOT', root)
  if (len_trim(root) == 0) root = '..'
  path = trim(root)//'/tests/data/eps_curve.tsv'
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=io)
  if (io /= 0) error stop 'cannot read the reference data'
  do
    read (unit, '(a)', iostat=io) line
    if (io /= 0) exit
    if (line(1:1) == '#' .or. line(1:5) == 'level') cycle
    read (line, *) level, dt, euler, trap
    call expect(close_to(step(level, dt, .false., 1), euler), 'euler level '//trim(line), faults)
    call expect(close_to(step(level, dt, .true., 1), trap), 'trap level '//trim(line), faults)
    rows = rows + 1
  end do
  close (unit)
  call expect(rows == 4, 'four reference rows', faults)
  bad = [0.0_c_double, 0.0_c_double, 5.0_c_double, 9.0_c_double]
  call expect(step(2.0_c_double, 10.0_c_double, .false., 2) < 0.0_c_double, 'euler refuses a short curve', faults)
  call expect(step(2.0_c_double, 10.0_c_double, .true., 2) < 0.0_c_double, 'trap refuses a short curve', faults)
  if (faults /= 0) error stop 'the curve checks failed'
  print *, 'curve checks passed'

contains

  logical function close_to(a, b)
    real(c_double), intent(in) :: a, b
    close_to = abs(a - b) <= tol*abs(b)
  end function close_to

  ! One step of the network of tests/eps_curve.rs. which = 1: the good curve; 2: a curve that stops at 5 m.
  ! Returns the new level, or -1 when the C call gives an error code.
  real(c_double) function step(level0, dt0, trapezoidal, which)
    real(c_double), intent(in) :: level0, dt0
    logical, intent(in) :: trapezoidal
    integer, intent(in) :: which
    type(RmJunction), target :: j(1)
    type(RmFixedHead), target :: f(1)
    type(RmTank), target :: t(1)
    type(RmPipe), target :: p(2)
    real(c_double), target :: pattern(1), work(64), heads(1), flows(2), levels(2), good(8), tail(4)
    integer(c_size_t), target :: counts(1)
    integer(c_int8_t), target :: scratch(8192)
    type(RmEpsModel) :: model
    type(RmEpsCurves) :: curves
    type(RmEpsBuffers) :: buffers
    type(RmEpsResults) :: results
    type(RmFluidnetworkErrorDetail) :: detail
    integer(c_int32_t) :: status

    good = [0.0_c_double, 0.0_c_double, 2.0_c_double, 10.0_c_double, 3.0_c_double, 30.0_c_double, &
            6.0_c_double, 45.0_c_double]
    tail = bad
    j(1) = RmJunction(0.0_c_double, 0.0_c_double)
    f(1) = RmFixedHead(60.0_c_double)
    t(1) = RmTank(40.0_c_double, level0, 0.0_c_double, 6.0_c_double, 3.0_c_double)
    p(1) = RmPipe(1_c_size_t, 0_c_size_t, 400.0_c_double, 0.3_c_double, 120.0_c_double, 0.0_c_double, 1_c_int32_t)
    p(2) = RmPipe(0_c_size_t, 2_c_size_t, 400.0_c_double, 0.3_c_double, 120.0_c_double, 0.0_c_double, 1_c_int32_t)
    pattern = 1.0_c_double
    work = 0.0_c_double
    heads = 0.0_c_double
    flows = 0.0_c_double
    levels = 0.0_c_double
    scratch = 0_c_int8_t
    model = RmEpsModel(RmSlice_RmJunction_f64(c_loc(j), 1_c_size_t), RmSlice_RmFixedHead_f64(c_loc(f), 1_c_size_t), &
                       RmSlice_RmTank_f64(c_loc(t), 1_c_size_t), RmSlice_RmPipe_f64(c_loc(p), 2_c_size_t), &
                       RmLaw(0_c_int32_t, 0.0_c_double), RmSlice(c_loc(pattern), 1_c_size_t), dt0, dt0, 1_c_size_t)
    if (which == 1) then
      counts = 4
      curves = RmEpsCurves(RmSlice_usize(c_loc(counts), 1_c_size_t), RmSlice(c_loc(good), 8_c_size_t))
    else
      counts = 2
      curves = RmEpsCurves(RmSlice_usize(c_loc(counts), 1_c_size_t), RmSlice(c_loc(tail), 4_c_size_t))
    end if
    buffers = RmEpsBuffers(RmSlice(c_loc(work), 64_c_size_t), RmSlice_u8(c_loc(scratch), 8192_c_size_t))
    results = RmEpsResults(RmSlice(c_loc(heads), 1_c_size_t), RmSlice(c_loc(flows), 2_c_size_t), &
                           RmSlice(c_loc(levels), 2_c_size_t))
    if (trapezoidal) then
      status = rm_fluidnetwork_eps_run_curve_trap(model, curves, RmOptions(1.0e-12_c_double, 100_c_size_t), &
                                                  buffers, results, detail)
    else
      status = rm_fluidnetwork_eps_run_curve_euler(model, curves, RmOptions(1.0e-12_c_double, 100_c_size_t), &
                                                   buffers, results, detail)
    end if
    step = merge(levels(2), -1.0_c_double, status == 0)
  end function step

end program curve
