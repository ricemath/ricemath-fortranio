! Oracle for ricemath-fortranio: list-directed output (PRINT *) of gfortran.
! Each case: a line "#SPEC" (items split by ';': R8:<hex>, R4:<hex>, I4:<dec>, I8:<dec>, L:<T|F>, A:<text>,
! C8:<hex>:<hex>, C4:<hex>:<hex>), then the records that PRINT * wrote. tests/list_oracle.rs reads them.
program listout
  implicit none
  integer, parameter :: nv = 30
  real(8) :: v(nv)
  real(4) :: s(nv)
  integer(4) :: iv(8)
  integer(8) :: jv(6)
  integer :: i, j
  real(8) :: zero
  character(len=300) :: sp
  zero = 0d0
  v = (/ 0d0, -0d0, 1d0, 1.5d0, 0.1d0, -0.1d0, 0.09999d0, 3.14159265358979d0, 1d6, 9999999d0, 1d7, 1d-5, 123456.789d0, &
         1d100, -1d-100, 1d15, 1d16, 12345678901234567d0, huge(1d0), tiny(1d0), 5d-324, 100d0, 0.5d0, 2d0/3d0, &
         1d0/zero, -1d0/zero, zero/zero, 999999.99999999d0, 0.999999999999999999d0, 1234.5d0 /)
  do i = 1, nv
    s(i) = real(v(i), 4)
  end do
  s(19) = huge(1e0)
  s(20) = tiny(1e0)
  s(21) = nearest(0e0, 1e0)
  iv = (/ 0, 1, -1, 12, -123, 99999, huge(1_4), -huge(1_4) - 1_4 /)
  jv = (/ 0_8, 1_8, -1_8, 123456789012_8, huge(1_8), -huge(1_8) - 1_8 /)
  do i = 1, nv
    write (sp, '(A,Z16.16)') '#R8:', transfer(v(i), 1_8)
    print '(A)', sp(1:len_trim(sp))
    print *, v(i)
    write (sp, '(A,Z8.8)') '#R4:', transfer(s(i), 1_4)
    print '(A)', sp(1:len_trim(sp))
    print *, s(i)
    write (sp, '(A,Z16.16,A,Z16.16)') '#C8:', transfer(v(i), 1_8), ':', transfer(v(nv + 1 - i), 1_8)
    print '(A)', sp(1:len_trim(sp))
    print *, cmplx(v(i), v(nv + 1 - i), 8)
    write (sp, '(A,Z8.8,A,Z8.8)') '#C4:', transfer(s(i), 1_4), ':', transfer(s(nv + 1 - i), 1_4)
    print '(A)', sp(1:len_trim(sp))
    print *, cmplx(s(i), s(nv + 1 - i), 4)
  end do
  do i = 1, 8
    write (sp, '(A,I0)') '#I4:', iv(i)
    print '(A)', sp(1:len_trim(sp))
    print *, iv(i)
  end do
  do i = 1, 6
    write (sp, '(A,I0)') '#I8:', jv(i)
    print '(A)', sp(1:len_trim(sp))
    print *, jv(i)
  end do
  print '(A)', '#L:T'
  print *, .true.
  print '(A)', '#L:F'
  print *, .false.
  print '(A)', '#A:abc'
  print *, 'abc'
  print '(A)', '#A:'
  print *, ''
  print '(A)', '#A:ab;A:cd'
  print *, 'ab', 'cd'
  print '(A)', '#A:ab;I4:5;A:cd;L:T;R8:3FF8000000000000'
  print *, 'ab', 5_4, 'cd', .true., 1.5d0
  print '(A)', '#I4:1;I4:2;I4:3;L:T;L:F'
  print *, 1_4, 2_4, 3_4, .true., .false.
  print '(A)', '#R4:3DCCCCCD;R4:3F800000;R8:3FB999999999999A'
  print *, 0.1e0, 1e0, 0.1d0
  print '(A)', '#I4:7;C8:3FF0000000000000:4000000000000000;A:xy;C4:3F800000:40000000;L:F'
  print *, 7_4, (1d0, 2d0), 'xy', (1e0, 2e0), .false.
  print '(A)', '#I4:1;I4:1;I4:1;R8:3FF0000000000000;R8:3FF0000000000000'
  print *, 1_4, 1_4, 1_4, 1d0, 1d0
  ! Note: with RECL=80 gfortran does not wrap list-directed output: it stops with "End of record".
end program listout
