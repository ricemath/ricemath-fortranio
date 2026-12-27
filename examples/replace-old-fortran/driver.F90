! Driver of the example. Compile with -DCAPTURE (and rm_capture.f90) to record the calls of OLD_MEAN.
program driver
#ifdef CAPTURE
  use rm_capture
#endif
  implicit none
  integer :: n, c, k
  integer, parameter :: sizes(3) = (/ 4, 5, 3 /)
  double precision, allocatable :: x(:)
  double precision :: total, avg
#ifdef CAPTURE
  call rmc_open('cases.rmcase')
#endif
  do c = 1, 3
    n = sizes(c)
    allocate(x(n))
    do k = 1, n
      x(k) = 0.5d0 * dble(k) + 0.25d0 * dble(c) - 1.0d0 / dble(k + c)
    end do
    total = 0.0d0
    avg = 0.0d0
#ifdef CAPTURE
    call rmc_begin('OLD_MEAN')
    call rmc_in('N', n)
    call rmc_in('X', x)
#endif
    call old_mean(n, x, total, avg)
#ifdef CAPTURE
    call rmc_out('TOTAL', total)
    call rmc_out('AVG', avg)
    call rmc_end()
#endif
    write (*, '(i3,2es25.16e3)') c, total, avg
    deallocate(x)
  end do
#ifdef CAPTURE
  call rmc_close()
#endif
end program driver
