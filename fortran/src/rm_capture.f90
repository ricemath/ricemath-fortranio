! rm_capture: record the inputs and outputs of a routine in a case file `rmcase 1` (spec/rmcase.md).
! Fortran 2003, one module, no dependency. Copy this file into the old program and add `use rm_capture`
! to each routine that calls it (fixed form allows `use` as first statement; FORTRAN 77 code stays valid).
!
!   call rmc_open('cases.rmcase')            ! optional: every n-th call, at most m calls
!   call rmc_begin('NAME')                   ! before the call of the routine NAME
!   call rmc_in('X', x)                      ! value before the call (scalar or array of rank 1 to 3)
!   call routine(x, y)
!   call rmc_out('Y', y)                     ! value after the call; the same name as in rmc_in gives `inout`
!   call rmc_end()
!   call rmc_close()
!
! Arrays: the optional third argument gives the lower bounds, for example rmc_in('T', t, [0]).
! COMMON variables: record them with their names, for example rmc_in('/BLK/N', n).
! The module only reads the values of the program. It does no byte order change: the header says the order.
module rm_capture
  implicit none
  private
  public :: rmc_open, rmc_begin, rmc_in, rmc_out, rmc_end, rmc_close

  integer, parameter :: int8 = selected_int_kind(2), int32 = selected_int_kind(9)
  integer, parameter :: int64 = selected_int_kind(18)
  integer, parameter :: real32 = selected_real_kind(6, 30), real64 = selected_real_kind(15, 300)
  integer, parameter :: maxarg = 256
  integer(int8), parameter :: bytes_mold(1) = 0_int8

  type :: arg_t
    character(len=256) :: name = ' '
    integer :: nlen = 0, kind = 0, elem = 0, rank = 0
    integer :: lb(3) = 1, ext(3) = 0
    logical :: has_in = .false., has_out = .false.
    integer(int8), allocatable :: bin(:), bout(:)
  end type arg_t

  type(arg_t), save :: args(maxarg)
  integer, save :: nargs = 0, unit = -1, every = 1, maxcalls = huge(1_int32)
  integer, save :: ncalls = 0, nrec = 0
  logical, save :: recording = .false.
  character(len=256), save :: rname = ' '
  integer, save :: rlen = 0
  integer(int8), allocatable, save :: obuf(:)
  integer, save :: nobuf = 0

  interface rmc_in
    module procedure in_i4_0
    module procedure in_i4_1
    module procedure in_i4_2
    module procedure in_i4_3
    module procedure in_i8_0
    module procedure in_i8_1
    module procedure in_i8_2
    module procedure in_i8_3
    module procedure in_r4_0
    module procedure in_r4_1
    module procedure in_r4_2
    module procedure in_r4_3
    module procedure in_r8_0
    module procedure in_r8_1
    module procedure in_r8_2
    module procedure in_r8_3
    module procedure in_c8_0
    module procedure in_c8_1
    module procedure in_c8_2
    module procedure in_c8_3
    module procedure in_c16_0
    module procedure in_c16_1
    module procedure in_c16_2
    module procedure in_c16_3
    module procedure in_l4_0
    module procedure in_l4_1
    module procedure in_l4_2
    module procedure in_l4_3
    module procedure in_text_0
    module procedure in_text_1
    module procedure in_text_2
    module procedure in_text_3
  end interface

  interface rmc_out
    module procedure out_i4_0
    module procedure out_i4_1
    module procedure out_i4_2
    module procedure out_i4_3
    module procedure out_i8_0
    module procedure out_i8_1
    module procedure out_i8_2
    module procedure out_i8_3
    module procedure out_r4_0
    module procedure out_r4_1
    module procedure out_r4_2
    module procedure out_r4_3
    module procedure out_r8_0
    module procedure out_r8_1
    module procedure out_r8_2
    module procedure out_r8_3
    module procedure out_c8_0
    module procedure out_c8_1
    module procedure out_c8_2
    module procedure out_c8_3
    module procedure out_c16_0
    module procedure out_c16_1
    module procedure out_c16_2
    module procedure out_c16_3
    module procedure out_l4_0
    module procedure out_l4_1
    module procedure out_l4_2
    module procedure out_l4_3
    module procedure out_text_0
    module procedure out_text_1
    module procedure out_text_2
    module procedure out_text_3
  end interface

contains

  subroutine rmc_open(file, every_n, max_calls)
    character(len=*), intent(in) :: file
    integer, intent(in), optional :: every_n, max_calls
    integer :: u
    logical :: used
    character(len=:), allocatable :: head
    integer(int8) :: probe(4)
    if (unit >= 0) call rmc_close()
    every = 1
    maxcalls = huge(1_int32)
    if (present(every_n)) every = max(1, every_n)
    if (present(max_calls)) maxcalls = max_calls
    ncalls = 0
    nrec = 0
    nargs = 0
    do u = 900, 999
      inquire(unit=u, opened=used)
      if (.not. used) exit
    end do
    open(unit=u, file=file, access='stream', form='unformatted', status='replace', action='write')
    unit = u
    probe = transfer(1_int32, [0_int8, 0_int8, 0_int8, 0_int8])
    if (probe(1) == 1_int8) then
      head = 'rmcase 1' // achar(10) // 'byte-order little' // achar(10) // 'writer rm_capture.f90' // &
             achar(10) // 'data' // achar(10)
    else
      head = 'rmcase 1' // achar(10) // 'byte-order big' // achar(10) // 'writer rm_capture.f90' // &
             achar(10) // 'data' // achar(10)
    end if
    write(unit) transfer(head, bytes_mold, len(head))
  end subroutine rmc_open

  subroutine rmc_begin(name)
    character(len=*), intent(in) :: name
    integer :: i
    do i = 1, nargs
      if (allocated(args(i)%bin)) deallocate(args(i)%bin)
      if (allocated(args(i)%bout)) deallocate(args(i)%bout)
    end do
    nargs = 0
    ncalls = ncalls + 1
    recording = unit >= 0 .and. mod(ncalls - 1, every) == 0 .and. nrec < maxcalls
    rlen = min(len_trim(name), 256)
    rname = name(1:rlen)
  end subroutine rmc_begin

  subroutine rmc_end()
    integer :: i, nb
    if (.not. recording) return
    recording = .false.
    nrec = nrec + 1
    nobuf = 0
    call put_bytes(transfer('CALL', bytes_mold, 4))
    call put_i32(rlen)
    call put_bytes(transfer(rname(1:rlen), bytes_mold, rlen))
    call put_i32(ncalls)
    call put_i32(nargs)
    do i = 1, nargs
      call put_i32(args(i)%nlen)
      call put_bytes(transfer(args(i)%name(1:args(i)%nlen), bytes_mold, args(i)%nlen))
      call put_i32(args(i)%kind)
      if (args(i)%has_in .and. args(i)%has_out) then
        call put_i32(3)
      else if (args(i)%has_in) then
        call put_i32(1)
      else
        call put_i32(2)
      end if
      call put_i32(max(args(i)%elem, 1))
      call put_i32(args(i)%rank)
      do nb = 1, args(i)%rank
        call put_i32(args(i)%lb(nb))
        call put_i32(args(i)%ext(nb))
      end do
      if (args(i)%has_in) then
        call put_i32(size(args(i)%bin))
        call put_bytes(args(i)%bin)
      else
        call put_i32(0)
      end if
      if (args(i)%has_out) then
        call put_i32(size(args(i)%bout))
        call put_bytes(args(i)%bout)
      else
        call put_i32(0)
      end if
    end do
    write(unit) obuf(1:nobuf)
  end subroutine rmc_end

  subroutine rmc_close()
    if (unit >= 0) close(unit)
    unit = -1
    recording = .false.
  end subroutine rmc_close

  subroutine put_i32(v)
    integer, intent(in) :: v
    call put_bytes(transfer(int(v, int32), bytes_mold, 4))
  end subroutine put_i32

  subroutine put_bytes(b)
    integer(int8), intent(in) :: b(:)
    integer(int8), allocatable :: tmp(:)
    integer :: need
    need = nobuf + size(b)
    if (.not. allocated(obuf)) allocate(obuf(max(need, 4096)))
    if (size(obuf) < need) then
      allocate(tmp(max(need, 2 * size(obuf))))
      tmp(1:nobuf) = obuf(1:nobuf)
      call move_alloc(tmp, obuf)
    end if
    if (size(b) > 0) obuf(nobuf + 1:need) = b
    nobuf = need
  end subroutine put_bytes

  subroutine fill(lbnd, rank, lb)
    integer, intent(in), optional :: lbnd(:)
    integer, intent(in) :: rank
    integer, intent(out) :: lb(3)
    lb = 1
    if (present(lbnd)) lb(1:min(rank, size(lbnd))) = lbnd(1:min(rank, size(lbnd)))
  end subroutine fill

  subroutine do_arg(name, isin, code, elem, rank, lb, ext, bytes)
    character(len=*), intent(in) :: name
    logical, intent(in) :: isin
    integer, intent(in) :: code, elem, rank, lb(3), ext(3)
    integer(int8), intent(in) :: bytes(:)
    integer :: i, k
    if (.not. recording) return
    k = 0
    do i = 1, nargs
      if (args(i)%name(1:args(i)%nlen) == name) k = i
    end do
    if (k == 0) then
      if (nargs >= maxarg) return
      nargs = nargs + 1
      k = nargs
      args(k)%nlen = min(len_trim(name), 256)
      args(k)%name = name(1:args(k)%nlen)
      args(k)%kind = code
      args(k)%elem = elem
      args(k)%rank = rank
      args(k)%lb = lb
      args(k)%ext = ext
      args(k)%has_in = .false.
      args(k)%has_out = .false.
    end if
    if (isin) then
      args(k)%has_in = .true.
      args(k)%bin = bytes
    else
      args(k)%has_out = .true.
      args(k)%bout = bytes
    end if
  end subroutine do_arg

  subroutine in_i4_0(name, x)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 1, 4, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i4_0

  subroutine in_i4_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 1, 4, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i4_1

  subroutine in_i4_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 1, 4, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i4_2

  subroutine in_i4_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 1, 4, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i4_3

  subroutine in_i8_0(name, x)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 2, 8, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i8_0

  subroutine in_i8_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 2, 8, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i8_1

  subroutine in_i8_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 2, 8, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i8_2

  subroutine in_i8_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 2, 8, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_i8_3

  subroutine in_r4_0(name, x)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 3, 4, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r4_0

  subroutine in_r4_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 3, 4, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r4_1

  subroutine in_r4_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 3, 4, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r4_2

  subroutine in_r4_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 3, 4, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r4_3

  subroutine in_r8_0(name, x)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 4, 8, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r8_0

  subroutine in_r8_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 4, 8, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r8_1

  subroutine in_r8_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 4, 8, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r8_2

  subroutine in_r8_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 4, 8, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_r8_3

  subroutine in_c8_0(name, x)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 5, 8, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c8_0

  subroutine in_c8_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 5, 8, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c8_1

  subroutine in_c8_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 5, 8, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c8_2

  subroutine in_c8_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 5, 8, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c8_3

  subroutine in_c16_0(name, x)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 6, 16, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c16_0

  subroutine in_c16_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 6, 16, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c16_1

  subroutine in_c16_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 6, 16, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c16_2

  subroutine in_c16_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 6, 16, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_c16_3

  subroutine in_l4_0(name, x)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 7, 4, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_l4_0

  subroutine in_l4_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 7, 4, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_l4_1

  subroutine in_l4_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 7, 4, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_l4_2

  subroutine in_l4_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 7, 4, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_l4_3

  subroutine in_text_0(name, x)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .true., 8, len(x), 0, lb, ext, transfer(x, bytes_mold))
  end subroutine in_text_0

  subroutine in_text_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .true., 8, len(x), 1, lb, ext, transfer(x, bytes_mold))
  end subroutine in_text_1

  subroutine in_text_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .true., 8, len(x), 2, lb, ext, transfer(x, bytes_mold))
  end subroutine in_text_2

  subroutine in_text_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .true., 8, len(x), 3, lb, ext, transfer(x, bytes_mold))
  end subroutine in_text_3

  subroutine out_i4_0(name, x)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 1, 4, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i4_0

  subroutine out_i4_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 1, 4, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i4_1

  subroutine out_i4_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 1, 4, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i4_2

  subroutine out_i4_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 1, 4, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i4_3

  subroutine out_i8_0(name, x)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 2, 8, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i8_0

  subroutine out_i8_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 2, 8, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i8_1

  subroutine out_i8_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 2, 8, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i8_2

  subroutine out_i8_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    integer(int64), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 2, 8, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_i8_3

  subroutine out_r4_0(name, x)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 3, 4, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r4_0

  subroutine out_r4_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 3, 4, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r4_1

  subroutine out_r4_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 3, 4, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r4_2

  subroutine out_r4_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 3, 4, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r4_3

  subroutine out_r8_0(name, x)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 4, 8, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r8_0

  subroutine out_r8_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 4, 8, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r8_1

  subroutine out_r8_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 4, 8, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r8_2

  subroutine out_r8_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    real(real64), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 4, 8, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_r8_3

  subroutine out_c8_0(name, x)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 5, 8, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c8_0

  subroutine out_c8_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 5, 8, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c8_1

  subroutine out_c8_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 5, 8, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c8_2

  subroutine out_c8_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 5, 8, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c8_3

  subroutine out_c16_0(name, x)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 6, 16, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c16_0

  subroutine out_c16_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 6, 16, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c16_1

  subroutine out_c16_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 6, 16, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c16_2

  subroutine out_c16_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    complex(real64), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 6, 16, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_c16_3

  subroutine out_l4_0(name, x)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 7, 4, 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_l4_0

  subroutine out_l4_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 7, 4, 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_l4_1

  subroutine out_l4_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 7, 4, 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_l4_2

  subroutine out_l4_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    logical(int32), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 7, 4, 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_l4_3

  subroutine out_text_0(name, x)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x
    integer :: lb(3), ext(3)
    lb = 1
    ext = 0
    call do_arg(name, .false., 8, len(x), 0, lb, ext, transfer(x, bytes_mold))
  end subroutine out_text_0

  subroutine out_text_1(name, x, lbnd)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x(:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 1, lb)
    ext = 1
    ext(1:1) = shape(x)
    call do_arg(name, .false., 8, len(x), 1, lb, ext, transfer(x, bytes_mold))
  end subroutine out_text_1

  subroutine out_text_2(name, x, lbnd)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x(:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 2, lb)
    ext = 1
    ext(1:2) = shape(x)
    call do_arg(name, .false., 8, len(x), 2, lb, ext, transfer(x, bytes_mold))
  end subroutine out_text_2

  subroutine out_text_3(name, x, lbnd)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: x(:,:,:)
    integer, intent(in), optional :: lbnd(:)
    integer :: lb(3), ext(3)
    call fill(lbnd, 3, lb)
    ext = 1
    ext(1:3) = shape(x)
    call do_arg(name, .false., 8, len(x), 3, lb, ext, transfer(x, bytes_mold))
  end subroutine out_text_3
end module rm_capture
