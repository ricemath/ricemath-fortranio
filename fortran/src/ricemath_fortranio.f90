! ricemath_fortranio: Fortran 2008 binding of the C library in capi/ (header capi/include/ricemath_fortranio.h).
! Bound: compare of texts and arrays, and replay of recorded calls. Fortran has FORMAT, NAMELIST and
! unformatted files itself, so those functions are left out.
module ricemath_fortranio
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rmf_compare_text, rmf_compare_arrays, rmf_compare_arrays_f32, rmf_replay_report
  public :: RMF_OK, RMF_INVALID_INPUT, RMF_LENGTH, RMF_OVERFLOW, RMF_NULL_POINTER, RMF_INTERNAL

  integer, parameter :: RMF_OK = 0, RMF_INVALID_INPUT = 1, RMF_LENGTH = 2
  integer, parameter :: RMF_OVERFLOW = 3, RMF_NULL_POINTER = 4, RMF_INTERNAL = 5

  type, bind(C) :: c_detail
    integer(c_int32_t) :: kind
    integer(c_int64_t) :: position
    character(kind=c_char) :: arg(32)
    character(kind=c_char) :: reason(128)
  end type c_detail

  type, bind(C) :: c_options
    real(c_double) :: abs_tol
    real(c_double) :: rel_tol
    integer(c_int32_t) :: printed_digits
    integer(c_int32_t) :: nan_equal
    integer(c_int32_t) :: exact_blanks
  end type c_options

  interface
    function c_compare_text(a, a_len, b, b_len, opts, out, cap, needed, equal, detail) &
        bind(C, name="rm_fortranio_compare_text") result(r)
      import :: c_char, c_size_t, c_int32_t, c_ptr, c_options, c_detail
      character(kind=c_char), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: a_len, b_len, cap
      type(c_options), intent(in) :: opts
      character(kind=c_char), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: needed
      integer(c_int32_t), intent(out) :: equal
      type(c_detail), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function c_compare_arrays(a, b, n, shape, ndim, opts, out, cap, needed, equal, detail) &
        bind(C, name="rm_fortranio_compare_arrays") result(r)
      import :: c_char, c_size_t, c_int32_t, c_double, c_options, c_detail
      real(c_double), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: n, ndim, cap
      integer(c_size_t), intent(in) :: shape(*)
      type(c_options), intent(in) :: opts
      character(kind=c_char), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: needed
      integer(c_int32_t), intent(out) :: equal
      type(c_detail), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function c_compare_arrays_f32(a, b, n, shape, ndim, opts, out, cap, needed, equal, detail) &
        bind(C, name="rm_fortranio_compare_arrays_f32") result(r)
      import :: c_char, c_size_t, c_int32_t, c_float, c_options, c_detail
      real(c_float), intent(in) :: a(*), b(*)
      integer(c_size_t), value :: n, ndim, cap
      integer(c_size_t), intent(in) :: shape(*)
      type(c_options), intent(in) :: opts
      character(kind=c_char), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: needed
      integer(c_int32_t), intent(out) :: equal
      type(c_detail), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
    function c_replay_report(cases, len, abs_tol, rel_tol, out, cap, needed, equal, detail) &
        bind(C, name="rm_fortranio_replay_report") result(r)
      import :: c_char, c_size_t, c_int32_t, c_int8_t, c_double, c_detail
      integer(c_int8_t), intent(in) :: cases(*)
      integer(c_size_t), value :: len, cap
      real(c_double), value :: abs_tol, rel_tol
      character(kind=c_char), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: needed
      integer(c_int32_t), intent(out) :: equal
      type(c_detail), intent(out) :: detail
      integer(c_int32_t) :: r
    end function
  end interface

contains

  function make_options(abs_tol, rel_tol, nan_equal) result(o)
    real(c_double), intent(in), optional :: abs_tol, rel_tol
    logical, intent(in), optional :: nan_equal
    type(c_options) :: o
    o = c_options(0.0_c_double, 0.0_c_double, 0_c_int32_t, 0_c_int32_t, 0_c_int32_t)
    if (present(abs_tol)) o%abs_tol = abs_tol
    if (present(rel_tol)) o%rel_tol = rel_tol
    if (present(nan_equal)) then
      if (nan_equal) o%nan_equal = 1_c_int32_t
    end if
  end function

  subroutine finish(status, detail, errmsg)
    integer(c_int32_t), intent(in) :: status
    type(c_detail), intent(in) :: detail
    character(len=:), allocatable, intent(out), optional :: errmsg
    integer :: i
    character(len=128) :: buf
    if (.not. present(errmsg)) return
    if (status == 0) then
      errmsg = ''
      return
    end if
    buf = ' '
    do i = 1, 128
      if (detail%reason(i) == c_null_char) exit
      buf(i:i) = detail%reason(i)
    end do
    errmsg = trim(buf)
  end subroutine

  subroutine to_report(buf, report)
    character(kind=c_char), intent(in) :: buf(:)
    character(len=:), allocatable, intent(out) :: report
    integer :: i, n
    n = 0
    do i = 1, size(buf)
      if (buf(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: report)
    do i = 1, n
      report(i:i) = buf(i)
    end do
  end subroutine

  ! Compares two texts by their numbers. status is 0 on success, else an RMF_ code; errmsg gets the reason.
  subroutine rmf_compare_text(a, b, equal, report, status, errmsg, abs_tol, rel_tol, nan_equal)
    character(len=*), intent(in) :: a, b
    logical, intent(out) :: equal
    character(len=:), allocatable, intent(out) :: report
    integer, intent(out) :: status
    character(len=:), allocatable, intent(out), optional :: errmsg
    real(c_double), intent(in), optional :: abs_tol, rel_tol
    logical, intent(in), optional :: nan_equal
    character(kind=c_char), allocatable :: out(:)
    character(kind=c_char) :: ca(max(1, len(a))), cb(max(1, len(b)))
    type(c_options) :: o
    type(c_detail) :: d
    integer(c_size_t) :: needed
    integer(c_int32_t) :: eq, st
    integer :: i
    do i = 1, len(a)
      ca(i) = a(i:i)
    end do
    do i = 1, len(b)
      cb(i) = b(i:i)
    end do
    o = make_options(abs_tol, rel_tol, nan_equal)
    allocate (out(4096))
    needed = 0
    st = c_compare_text(ca, int(len(a), c_size_t), cb, int(len(b), c_size_t), o, out, &
                        int(size(out), c_size_t), needed, eq, d)
    if (st == RMF_LENGTH .and. needed > 0) then
      deallocate (out)
      allocate (out(needed + 1))
      st = c_compare_text(ca, int(len(a), c_size_t), cb, int(len(b), c_size_t), o, out, &
                          int(size(out), c_size_t), needed, eq, d)
    end if
    status = int(st)
    equal = (st == 0 .and. eq /= 0)
    call to_report(out, report)
    if (st /= 0) report = ''
    call finish(st, d, errmsg)
  end subroutine

  subroutine rmf_compare_arrays(a, b, shape, equal, report, status, errmsg, abs_tol, rel_tol, nan_equal)
    real(c_double), intent(in) :: a(:), b(:)
    integer, intent(in) :: shape(:)
    logical, intent(out) :: equal
    character(len=:), allocatable, intent(out) :: report
    integer, intent(out) :: status
    character(len=:), allocatable, intent(out), optional :: errmsg
    real(c_double), intent(in), optional :: abs_tol, rel_tol
    logical, intent(in), optional :: nan_equal
    character(kind=c_char), allocatable :: out(:)
    integer(c_size_t) :: sh(max(1, size(shape))), needed
    type(c_options) :: o
    type(c_detail) :: d
    integer(c_int32_t) :: eq, st
    sh(1:size(shape)) = int(shape, c_size_t)
    o = make_options(abs_tol, rel_tol, nan_equal)
    allocate (out(4096))
    needed = 0
    st = c_compare_arrays(a, b, int(size(a), c_size_t), sh, int(size(shape), c_size_t), o, out, &
                          int(size(out), c_size_t), needed, eq, d)
    if (st == RMF_LENGTH .and. needed > 0) then
      deallocate (out)
      allocate (out(needed + 1))
      st = c_compare_arrays(a, b, int(size(a), c_size_t), sh, int(size(shape), c_size_t), o, out, &
                            int(size(out), c_size_t), needed, eq, d)
    end if
    status = int(st)
    equal = (st == 0 .and. eq /= 0)
    call to_report(out, report)
    if (st /= 0) report = ''
    call finish(st, d, errmsg)
  end subroutine

  subroutine rmf_compare_arrays_f32(a, b, shape, equal, report, status, errmsg, abs_tol, rel_tol, nan_equal)
    real(c_float), intent(in) :: a(:), b(:)
    integer, intent(in) :: shape(:)
    logical, intent(out) :: equal
    character(len=:), allocatable, intent(out) :: report
    integer, intent(out) :: status
    character(len=:), allocatable, intent(out), optional :: errmsg
    real(c_double), intent(in), optional :: abs_tol, rel_tol
    logical, intent(in), optional :: nan_equal
    character(kind=c_char), allocatable :: out(:)
    integer(c_size_t) :: sh(max(1, size(shape))), needed
    type(c_options) :: o
    type(c_detail) :: d
    integer(c_int32_t) :: eq, st
    sh(1:size(shape)) = int(shape, c_size_t)
    o = make_options(abs_tol, rel_tol, nan_equal)
    allocate (out(4096))
    needed = 0
    st = c_compare_arrays_f32(a, b, int(size(a), c_size_t), sh, int(size(shape), c_size_t), o, out, &
                              int(size(out), c_size_t), needed, eq, d)
    if (st == RMF_LENGTH .and. needed > 0) then
      deallocate (out)
      allocate (out(needed + 1))
      st = c_compare_arrays_f32(a, b, int(size(a), c_size_t), sh, int(size(shape), c_size_t), o, out, &
                                int(size(out), c_size_t), needed, eq, d)
    end if
    status = int(st)
    equal = (st == 0 .and. eq /= 0)
    call to_report(out, report)
    if (st /= 0) report = ''
    call finish(st, d, errmsg)
  end subroutine

  ! Replays the recorded calls of a case file (the bytes of an `rmcase 1` file) against their recorded outputs.
  subroutine rmf_replay_report(cases, equal, report, status, errmsg, abs_tol, rel_tol)
    integer(c_int8_t), intent(in) :: cases(:)
    logical, intent(out) :: equal
    character(len=:), allocatable, intent(out) :: report
    integer, intent(out) :: status
    character(len=:), allocatable, intent(out), optional :: errmsg
    real(c_double), intent(in), optional :: abs_tol, rel_tol
    character(kind=c_char), allocatable :: out(:)
    integer(c_size_t) :: needed
    type(c_detail) :: d
    integer(c_int32_t) :: eq, st
    real(c_double) :: at, rt
    at = 0.0_c_double
    rt = 0.0_c_double
    if (present(abs_tol)) at = abs_tol
    if (present(rel_tol)) rt = rel_tol
    allocate (out(4096))
    needed = 0
    st = c_replay_report(cases, int(size(cases), c_size_t), at, rt, out, int(size(out), c_size_t), needed, eq, d)
    if (st == RMF_LENGTH .and. needed > 0) then
      deallocate (out)
      allocate (out(needed + 1))
      st = c_replay_report(cases, int(size(cases), c_size_t), at, rt, out, int(size(out), c_size_t), needed, eq, d)
    end if
    status = int(st)
    equal = (st == 0 .and. eq /= 0)
    call to_report(out, report)
    if (st /= 0) report = ''
    call finish(st, d, errmsg)
  end subroutine

end module ricemath_fortranio
