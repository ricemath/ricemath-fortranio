! Driver of the example. Compile with -DCAPTURE (and rm_capture.f90) to record the calls of TINTERP.
program driver
#ifdef CAPTURE
  use rm_capture
#endif
  implicit none
  integer, parameter :: n = 6, m = 8
  double precision :: xt(n), yt(n), x(0:m-1), y(0:m-1)
  integer :: iseg(0:m-1), ncall, c, k
  double precision :: scale
  common /tstat/ scale, ncall
  xt = (/ 0.0d0, 1.0d0, 2.5d0, 4.0d0, 6.0d0, 10.0d0 /)
  yt = (/ 1.0d0, 3.0d0, 2.0d0, 5.0d0, 4.0d0, 9.0d0 /)
  ncall = 0
  scale = 2.0d0
#ifdef CAPTURE
  call rmc_open('cases.rmcase')
#endif
  do c = 1, 5
    do k = 0, m - 1
      x(k) = -1.0d0 + 0.37d0 * dble(k + m * (c - 1))
    end do
    if (c == 3) scale = 0.5d0
    y = 0.0d0
#ifdef CAPTURE
    call rmc_begin('TINTERP')
    call rmc_in('N', n)
    call rmc_in('XT', xt)
    call rmc_in('YT', yt)
    call rmc_in('M', m)
    call rmc_in('X', x, (/ 0 /))
    call rmc_in('/TSTAT/NCALL', ncall)
    call rmc_in('/TSTAT/SCALE', scale)
#endif
    call tinterp(n, xt, yt, m, x, y, iseg)
#ifdef CAPTURE
    call rmc_out('Y', y, (/ 0 /))
    call rmc_out('ISEG', iseg, (/ 0 /))
    call rmc_out('/TSTAT/NCALL', ncall)
    call rmc_end()
#endif
    do k = 0, m - 1
      write (*, '(i3,i3,es25.16e3,i3)') c, k, y(k), iseg(k)
    end do
  end do
  write (*, '(a,i3)') 'ncall', ncall
#ifdef CAPTURE
  call rmc_close()
#endif
end program driver
