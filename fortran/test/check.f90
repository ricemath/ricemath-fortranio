! Tests of the Fortran binding. Run from the fortran/ folder (fpm test); the fixtures are in ../tests/data.
program check
  use, intrinsic :: iso_c_binding
  use ricemath_fortranio
  implicit none
  integer :: failures = 0

  call test_replay_fixtures()
  call test_compare_fixture()
  call test_compare_cases()
  call test_arrays()
  call test_errors()

  if (failures > 0) then
    print '(A,I0,A)', 'FAILED: ', failures, ' check(s)'
    error stop 1
  end if
  print '(A)', 'all checks passed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2A)', 'FAIL: ', what
    end if
  end subroutine

  integer function hexval(c)
    character, intent(in) :: c
    hexval = index('0123456789ABCDEF', c) - 1
  end function

  ! Bytes of the file `label` in tests/data/capture.out (hex lines after `FILE <label> <size>`).
  subroutine load_case_file(label, bytes)
    character(len=*), intent(in) :: label
    integer(c_int8_t), allocatable, intent(out) :: bytes(:)
    character(len=256) :: line
    integer :: u, ios, size_, n, i, v
    logical :: found
    open (newunit=u, file='../tests/data/capture.out', status='old', action='read', iostat=ios)
    call expect(ios == 0, 'open capture.out')
    allocate (bytes(0))
    if (ios /= 0) return
    found = .false.
    n = 0
    size_ = 0
    do
      read (u, '(A)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:5) == 'FILE ') then
        if (found) exit
        if (line(6:6) == label) then
          found = .true.
          read (line(8:), *) size_
          deallocate (bytes)
          allocate (bytes(size_))
        end if
      else if (found .and. len_trim(line) > 0) then
        do i = 1, len_trim(line) - 1, 2
          n = n + 1
          v = hexval(line(i:i)) * 16 + hexval(line(i + 1:i + 1))
          if (v > 127) v = v - 256
          bytes(n) = int(v, c_int8_t)
        end do
      end if
    end do
    close (u)
    call expect(found .and. n == size_, 'capture file ' // label // ' size')
  end subroutine

  subroutine test_replay_fixtures()
    integer(c_int8_t), allocatable :: bytes(:)
    character(len=:), allocatable :: report
    logical :: equal
    integer :: status
    character(len=1), parameter :: labels(2) = ['A', 'B']
    integer :: k
    do k = 1, 2
      call load_case_file(labels(k), bytes)
      call rmf_replay_report(bytes, equal, report, status, abs_tol=1.0d-12, rel_tol=1.0d-12)
      call expect(status == RMF_OK, 'replay status ' // labels(k))
      call expect(equal, 'replay equal ' // labels(k))
      call expect(len(report) > 0, 'replay report text ' // labels(k))
    end do
  end subroutine

  ! The columns of tests/data/compare.out hold one number in four gfortran output forms; they agree.
  subroutine test_compare_fixture()
    character(len=512) :: line
    character(len=:), allocatable :: report
    logical :: equal
    integer :: u, ios, status, p1, p2, p3, rows
    rows = 0
    open (newunit=u, file='../tests/data/compare.out', status='old', action='read', iostat=ios)
    call expect(ios == 0, 'open compare.out')
    if (ios /= 0) return
    do
      read (u, '(A)', iostat=ios) line
      if (ios /= 0) exit
      p1 = index(line, '|')
      if (p1 == 0) cycle
      p2 = p1 + index(line(p1 + 1:), '|')
      p3 = p2 + index(line(p2 + 1:), '|')
      if (index(line(1:len_trim(line)), 'Infinity') > 0 .or. index(line, 'NaN') > 0) cycle
      rows = rows + 1
      call rmf_compare_text(line(1:p1 - 1), line(p1 + 1:p2 - 1), equal, report, status, rel_tol=1.0d-14)
      call expect(status == RMF_OK .and. equal, 'compare F vs E form: ' // line(1:p1 - 1))
      call rmf_compare_text(line(p1 + 1:p2 - 1), line(p2 + 1:p3 - 1), equal, report, status, rel_tol=1.0d-14)
      call expect(status == RMF_OK .and. equal, 'compare E vs D form: ' // line(1:p1 - 1))
    end do
    close (u)
    call expect(rows > 5, 'compare rows read')
  end subroutine

  subroutine test_compare_cases()
    character(len=:), allocatable :: report
    logical :: equal
    integer :: status
    call rmf_compare_text('x = 0.1000E+01', 'x = 1.00000', equal, report, status)
    call expect(status == RMF_OK .and. equal, 'same number, different form')
    call rmf_compare_text('x = 1.0', 'x = 1.1', equal, report, status)
    call expect(status == RMF_OK .and. .not. equal, 'different numbers')
    call expect(len(report) > 0, 'difference report text')
    call rmf_compare_text('x = 1.0', 'x = 1.1', equal, report, status, abs_tol=0.2d0)
    call expect(status == RMF_OK .and. equal, 'within absolute tolerance')
    call rmf_compare_text('', '', equal, report, status)
    call expect(status == RMF_OK .and. equal, 'empty texts')
    call rmf_compare_text('v = NaN', 'v = NaN', equal, report, status, nan_equal=.true.)
    call expect(status == RMF_OK .and. equal, 'NaN equal when asked')
    call rmf_compare_text('v = NaN', 'v = NaN', equal, report, status, nan_equal=.false.)
    call expect(status == RMF_OK .and. .not. equal, 'NaN differs by default')
  end subroutine

  subroutine test_arrays()
    character(len=:), allocatable :: report
    logical :: equal
    integer :: status
    real(c_double) :: a(2, 2), b(2, 2)
    real(c_float) :: c(3), d(3)
    a = reshape([1.0d0, 2.0d0, 3.0d0, 4.0d0], [2, 2])
    b = a
    call rmf_compare_arrays(reshape(a, [4]), reshape(b, [4]), [2, 2], equal, report, status)
    call expect(status == RMF_OK .and. equal, 'arrays equal')
    b(2, 1) = 2.5d0
    call rmf_compare_arrays(reshape(a, [4]), reshape(b, [4]), [2, 2], equal, report, status)
    call expect(status == RMF_OK .and. .not. equal, 'arrays differ')
    call rmf_compare_arrays(reshape(a, [4]), reshape(b, [4]), [2, 2], equal, report, status, abs_tol=1.0d0)
    call expect(status == RMF_OK .and. equal, 'arrays within tolerance')
    c = [1.0, 2.0, 3.0]
    d = c
    call rmf_compare_arrays_f32(c, d, [3], equal, report, status)
    call expect(status == RMF_OK .and. equal, 'f32 arrays equal')
    d(3) = 4.0
    call rmf_compare_arrays_f32(c, d, [3], equal, report, status)
    call expect(status == RMF_OK .and. .not. equal, 'f32 arrays differ')
  end subroutine

  ! Input that the C library rejects gives a status and a message; the program goes on.
  subroutine test_errors()
    character(len=:), allocatable :: report, msg
    logical :: equal
    integer :: status
    integer(c_int8_t) :: junk(5)
    call rmf_compare_arrays([1.0d0, 2.0d0], [1.0d0, 2.0d0], [3], equal, report, status, msg)
    call expect(status /= RMF_OK, 'shape mismatch gives a status')
    call expect(.not. equal, 'shape mismatch is not equal')
    call expect(len(msg) > 0, 'shape mismatch gives a message')
    junk = int([1, 2, 3, 4, 5], c_int8_t)
    call rmf_replay_report(junk, equal, report, status, msg)
    call expect(status /= RMF_OK, 'bad case file gives a status')
    call expect(len(msg) > 0, 'bad case file gives a message')
    call rmf_replay_report(junk(1:0), equal, report, status, msg)
    call expect(status /= RMF_OK, 'empty case file gives a status')
  end subroutine

end program check
