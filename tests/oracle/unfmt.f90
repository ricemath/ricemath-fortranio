! Oracle for ricemath-fortranio: writes unformatted sequential, direct and stream files and prints their bytes.
! Output lines:  FILE <SEQ|DIR|STR> <hex>   the bytes of a file, 32 bytes per line
!                DATA <name> <hex>          the bytes of the items of one record, written to a stream file
! The program is compiled with the options of tests/oracle/unfmt.variants (marker size, byte order, subrecords).
program unfmt
  implicit none
  character(len=20) :: s20 = 'ABCDEFGHIJKLMNOPQRST'
  character(len=16) :: s16 = 'abcdefghijklmnop'
  character(len=3) :: s3 = 'xyz'
  integer(4) :: i4 = 7, i4b = 42, iv(8), k
  integer(2) :: i2 = -3
  integer(1) :: i1 = -1
  integer(8) :: i8 = 1234567890123_8, d1(2) = (/ 1_8, 2_8 /)
  real(8) :: r8(3) = (/ 1.5d0, -2.25d0, 1.0d100 /), d2(2) = (/ 3.5d0, -0.125d0 /)
  real(8) :: x8 = 2.5d0
  logical(4) :: la = .true., lb = .false.
  complex(4) :: c4 = (1.0, -2.0)

  do k = 1, 8
    iv(k) = k * 1000 + k
  end do

  open(10, file='unf_seq.bin', form='unformatted', access='sequential', status='replace')
  open(30, file='unf_tmp.bin', form='unformatted', access='stream', status='replace')

  write(10) s20
  write(30) s20
  call scratch('DATA S1')
  write(10) i4
  write(30) i4
  call scratch('DATA S2')
  write(10) i4b, r8
  write(30) i4b, r8
  call scratch('DATA S3')
  write(10)
  write(30)
  call scratch('DATA S4')
  write(10) iv
  write(30) iv
  call scratch('DATA S5')
  write(10) la, lb, c4, i2, i1, i8
  write(30) la, lb, c4, i2, i1, i8
  call scratch('DATA S6')
  close(10)
  call dump('FILE SEQ', 'unf_seq.bin')

  open(11, file='unf_dir.bin', form='unformatted', access='direct', recl=16, status='replace')
  write(11, rec=1) d1
  write(30) d1
  call scratch('DATA D1')
  write(11, rec=2) d2
  write(30) d2
  call scratch('DATA D2')
  write(11, rec=3) s16
  write(30) s16
  call scratch('DATA D3')
  close(11)
  call dump('FILE DIR', 'unf_dir.bin')

  open(12, file='unf_str.bin', form='unformatted', access='stream', status='replace')
  write(12) i4, x8, s3
  close(12)
  call dump('FILE STR', 'unf_str.bin')

  open(13, file='unf_seq.bin'); close(13, status='delete')
  open(13, file='unf_dir.bin'); close(13, status='delete')
  open(13, file='unf_str.bin'); close(13, status='delete')
  open(13, file='unf_tmp.bin'); close(13, status='delete')

contains

  ! Prints the bytes of a closed file as hex, 32 bytes per line.
  subroutine dump(tag, name)
    character(len=*), intent(in) :: tag, name
    character(len=:), allocatable :: buf
    integer :: n, j, m, k
    inquire(file=name, size=n)
    allocate(character(len=max(n, 1)) :: buf)
    open(40, file=name, form='unformatted', access='stream', status='old')
    if (n > 0) read(40) buf(1:n)
    close(40)
    if (n == 0) then
      write(*, '(A)') tag
    else
      do j = 1, n, 32
        m = min(j + 31, n)
        write(*, '(A,1X,32Z2.2)') tag, (iand(ichar(buf(k:k)), 255), k = j, m)
      end do
    end if
  end subroutine dump

  ! Prints the scratch file (the items of one record) and starts it again.
  subroutine scratch(tag)
    character(len=*), intent(in) :: tag
    close(30)
    call dump(tag, 'unf_tmp.bin')
    open(30, file='unf_tmp.bin', form='unformatted', access='stream', status='replace')
  end subroutine scratch

end program unfmt
