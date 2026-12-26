! Oracle for ricemath-fortranio: NAMELIST output of gfortran. Each case is the input record, read into the group,
! then the group written to the standard output. Output: a line '#<input>' and then the lines of the group.
! tests/namelist_oracle.rs reads the group text again and writes it in the form of gfortran.
program nmlout
  implicit none
  integer, parameter :: ni = 6
  character(len=200) :: inp(ni)
  real(8) :: x, a(4), y
  integer :: n, j(4), k(3), q
  logical :: l(4)
  character(len=8) :: c(3)
  complex(8) :: z(3)
  namelist /g/ x, a, y, n, j, k, l, c, z
  inp = (/ character(len=200) :: &
    '&g /', &
    '&g x=-1.5 a=1,1,2,2 y=1e20 n=-7 j=3*0,5 k=1,2,2 l=t,t,f,f c=3*"x" z=3*(1,2) /', &
    '&g a=-0.001,3*7.25 j=5,3*5 k=1,1,1 l=4*.true. c="q","q","r" z=(0,0),(1,1),(1,1) /', &
    '&g c=''a"b'',''a"b'',''x'' x=1d-5 y=123456789.123 /', &
    '&g a=4*-0.5 j=1,2,2,1 k=-1,-1,-1 l=f,2*t,f /', &
    '&g n=2147483647 x=0 y=-0.0 a=1,1,1,1 /' /)
  do q = 1, ni
    x = 0.5d0; a = (/1d0, 2d0, 3d0, 4d0/); y = 2d0; n = 3; j = (/1, 2, 3, 4/); k = 0
    l = .false.; c = 'abc'; z = (1d0, -2d0)
    read (inp(q), nml=g)
    write (*, '(A)') '#' // trim(inp(q))
    write (*, nml=g)
  end do
end program nmlout
