! Oracle for ricemath-fortranio: one value written in five forms, for the number-aware compare.
! A record is "forms": list-directed | ES25.16E3 | D25.16 | E25.16E3 | F20.3, split by '|'.
! tests/compare_oracle.rs compares the forms of each record with each other.
program cmpforms
  implicit none
  integer, parameter :: nv = 16
  real(8) :: v(nv), zero
  character(len=400) :: l1, l2, l3, l4, l5
  integer :: i
  zero = 0d0
  v = (/ 1d0/3d0, 2d0/3d0, 1d0, 123456.789d0, 1d-5, 1d10, -2.5d0, 0d0, 3.14159265358979d0, 0.5d0, &
         9.9996d0, 1d0/zero, -1d0/zero, zero/zero, -1d-3, 1234567.125d0 /)
  do i = 1, nv
    write (l1, *) v(i)
    write (l2, '(ES25.16E3)') v(i)
    write (l3, '(D25.16)') v(i)
    write (l4, '(E25.16E3)') v(i)
    write (l5, '(F20.3)') v(i)
    print '(A)', trim(adjustl(l1)) // '|' // trim(adjustl(l2)) // '|' // trim(adjustl(l3)) // '|' // &
      trim(adjustl(l4)) // '|' // trim(adjustl(l5))
  end do
end program cmpforms
