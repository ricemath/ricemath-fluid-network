! Replays the fixtures of the repository (tests/fixtures, tests/data) through the Fortran module,
! in double and in single precision. RICEMATH_FLUIDNETWORK_ROOT names the repository (default ..).
module checks
  implicit none
contains
  subroutine expect(ok, what, faults)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    integer, intent(inout) :: faults
    if (ok) return
    faults = faults + 1
    print *, 'FAULT ', what
  end subroutine expect
end module checks

module replay_f64
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use checks
  include 'names_f64.inc'
  use ricemath_fluidnetwork, only: rm_string, rm_text_of, rm_fluidnetwork_error_kind, &
    rm_fluidnetwork_error_kind_name, rm_fluidnetwork_version, RM_FLUIDNETWORK_INVALID_INPUT, &
    RM_FLUIDNETWORK_SINGULAR, RM_FLUIDNETWORK_NO_CONVERGENCE, RM_FLUIDNETWORK_NO_VALUE, &
    RM_FLUIDNETWORK_PARSE
  implicit none
  integer, parameter :: wp = c_double
  real(wp), parameter :: tolerance = 1.0e-10_wp
  character(len=*), parameter :: suffix = ''
contains
  include 'replay_body.inc'
end module replay_f64

module replay_f32
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use checks
  include 'names_f32.inc'
  use ricemath_fluidnetwork, only: rm_string, rm_text_of, rm_fluidnetwork_error_kind, &
    rm_fluidnetwork_error_kind_name, rm_fluidnetwork_version, RM_FLUIDNETWORK_INVALID_INPUT, &
    RM_FLUIDNETWORK_SINGULAR, RM_FLUIDNETWORK_NO_CONVERGENCE, RM_FLUIDNETWORK_NO_VALUE, &
    RM_FLUIDNETWORK_PARSE
  implicit none
  integer, parameter :: wp = c_float
  real(wp), parameter :: tolerance = sqrt(epsilon(1.0_wp))
  character(len=*), parameter :: suffix = '_f32'
contains
  include 'replay_body.inc'
end module replay_f32

program replay_fixtures
  use checks
  use replay_f64, only: replay64 => replay, others64 => others
  use replay_f32, only: replay32 => replay, others32 => others
  implicit none
  character(len=22), parameter :: files(6) = [character(len=22) :: 'fixtures/values', &
    'data/colebrook', 'data/friction_explicit', 'data/pump_inverse', 'data/tank_curve', &
    'data/tank_time']
  character(len=4096) :: env
  character(len=:), allocatable :: root
  integer :: i, rows, faults, status

  call get_environment_variable('RICEMATH_FLUIDNETWORK_ROOT', env, status=status)
  root = '..'
  if (status == 0) root = trim(env)
  faults = 0
  do i = 1, size(files)
    rows = 0
    call replay64(root, trim(files(i)), rows, faults)
    call expect(rows > 0, 'no f64 rows', faults)
    rows = 0
    call replay32(root, trim(files(i)), rows, faults)
    call expect(rows > 0, 'no f32 rows', faults)
  end do
  call others64(faults)
  call others32(faults)
  if (faults /= 0) then
    print *, faults, 'faults'
    error stop 1
  end if
  print *, 'replay: ok'
end program replay_fixtures
