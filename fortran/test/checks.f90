! Shared check helpers of the Fortran tests.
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

