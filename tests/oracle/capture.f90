! Oracle for src/capture.rs: records calls of every kind with rm_capture.f90 and prints the case files as hex.
include '../../fortran-capture/rm_capture.f90'

program capture_oracle
  use rm_capture
  implicit none
  integer :: i
  integer(8) :: i8(0:1)
  real(4) :: r4
  real(8) :: r8(2, 3), r3(2, 2, 2)
  complex(4) :: c8
  complex(8) :: c16(2)
  logical :: l4
  character(len=5) :: t, ta(2)
  integer :: n
  common /blk/ n
  n = 3
  i8 = (/ 10_8, -20_8 /)
  r4 = 1.5
  r8 = reshape((/ (1.5d0 * i, i = 1, 6) /), (/ 2, 3 /))
  r3 = reshape((/ (0.25d0 * i, i = 1, 8) /), (/ 2, 2, 2 /))
  l4 = .true.
  t = 'AB'
  ta(1) = 'xy'
  ta(2) = 'zzzzz'

  call rmc_open('a.rmcase')
  call rmc_begin('ALLKINDS')
  call rmc_in('I4', 7)
  call rmc_in('I8', i8, (/ 0 /))
  call rmc_in('R4', r4)
  call rmc_in('R8', r8)
  call rmc_in('R3', r3, (/ -1, 0, 1 /))
  call rmc_in('L4', l4)
  call rmc_in('T', t)
  call rmc_in('/BLK/N', n)
  r8 = r8 * 2.0d0
  c8 = (1.0, -2.0)
  c16 = (/ (3.0d0, 4.0d0), (5.0d0, 6.0d0) /)
  call rmc_out('R8', r8)
  call rmc_out('C8', c8)
  call rmc_out('C16', c16)
  call rmc_out('TA', ta)
  n = n + 1
  call rmc_out('/BLK/N', n)
  call rmc_end()
  call rmc_begin('SECOND')
  call rmc_in('X', 2.5d0)
  call rmc_out('Y', 5.0d0)
  call rmc_end()
  call rmc_close()

  call rmc_open('b.rmcase', 2, 2)
  do i = 1, 6
    call rmc_begin('LOOP')
    call rmc_in('K', i)
    call rmc_end()
  end do
  call rmc_close()

  call dump('a.rmcase', 'A')
  call dump('b.rmcase', 'B')

contains

  subroutine dump(file, label)
    character(len=*), intent(in) :: file, label
    integer(1), allocatable :: b(:)
    integer :: u, sz, k, m
    open(newunit=u, file=file, access='stream', form='unformatted', status='old')
    inquire(unit=u, size=sz)
    allocate(b(sz))
    read(u) b
    close(u)
    write (*, '(a,1x,a,1x,i0)') 'FILE', label, sz
    do k = 1, sz, 32
      m = min(k + 31, sz)
      write (*, '(32z2.2)') b(k:m)
    end do
  end subroutine dump
end program capture_oracle
