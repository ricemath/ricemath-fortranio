! Reader for ricemath-fortranio: reads files that the crate wrote and prints the values, so that
! tests/unformatted_oracle.rs can compare them. Not run by tools/check_oracle.sh (it is in a subfolder).
! Files in the current folder: rw_seq.bin (sequential), rw_dir.bin (direct, recl=16), rw_str.bin (stream).
program unfread
  implicit none
  character(len=20) :: s20
  integer(4) :: i4, iv(8)
  real(8) :: r8(3), d2(2)
  logical(4) :: la, lb
  complex(4) :: c4
  integer(2) :: i2
  integer(1) :: i1
  integer(8) :: i8, d1(2)
  character(len=16) :: s16
  character(len=3) :: s3
  real(8) :: x8
  open(10, file='rw_seq.bin', form='unformatted', access='sequential', status='old')
  read(10) s20
  write(*, '(A,A)') 'S1 ', s20
  read(10) i4
  write(*, '(A,I0)') 'S2 ', i4
  read(10) i4, r8
  write(*, '(A,I0,3(1X,Z16.16))') 'S3 ', i4, transfer(r8(1), 1_8), transfer(r8(2), 1_8), transfer(r8(3), 1_8)
  read(10)
  write(*, '(A)') 'S4'
  read(10) iv
  write(*, '(A,8(1X,I0))') 'S5 ', iv
  read(10) la, lb, c4, i2, i1, i8
  write(*, '(A,2(1X,L1),2(1X,Z8.8),3(1X,I0))') 'S6 ', la, lb, transfer(real(c4), 1_4), transfer(aimag(c4), 1_4), i2, i1, i8
  close(10)
  open(11, file='rw_dir.bin', form='unformatted', access='direct', recl=16, status='old')
  read(11, rec=1) d1
  write(*, '(A,2(1X,I0))') 'D1 ', d1
  read(11, rec=2) d2
  write(*, '(A,2(1X,Z16.16))') 'D2 ', transfer(d2(1), 1_8), transfer(d2(2), 1_8)
  read(11, rec=3) s16
  write(*, '(A,A)') 'D3 ', s16
  close(11)
  open(12, file='rw_str.bin', form='unformatted', access='stream', status='old')
  read(12) i4, x8, s3
  write(*, '(A,I0,1X,Z16.16,1X,A)') 'T1 ', i4, transfer(x8, 1_8), s3
  close(12)
end program unfread
