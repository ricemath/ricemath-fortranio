! The old routine: adds the values of X in order and returns the total and the average.
subroutine old_mean(n, x, total, avg)
  implicit none
  integer, intent(in) :: n
  double precision, intent(in) :: x(n)
  double precision, intent(out) :: total, avg
  integer :: i
  total = 0.0d0
  do i = 1, n
    total = total + x(i)
  end do
  avg = total / dble(n)
end subroutine old_mean
