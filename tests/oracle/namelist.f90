! Oracle for ricemath-fortranio: NAMELIST input of gfortran, from internal records (one record for each '~' part).
! Output lines:  INPUT|ios|a=...;b=...;i=...;j=...;m=...;l=...;c=...;z=...;sx=...;sy=...
! ios: OK or ERR. a (5 values), b: R8 hex; i, j (4 values), m (3x2, column-major): decimal; l: T/F; c: 8 characters;
! z: two R8 hex; sx, sy: R8 hex of the components x and y of the array s(2). Unset variables keep the start values
! a=-999, b=-999, i=-999, j=-999, m=-999, l=F, c='unset', z=(-999,-999), s%x=-999, s%y=-999.
! tests/namelist_oracle.rs reads them.
program nmlin
  implicit none
  integer, parameter :: ni = 34
  character(len=100) :: inp(ni)
  integer :: k
  inp = (/ character(len=100) :: &
    '&g a=1,2,3 /', '&G A = 1.5d0 , 2*3 /', '&g a(3)=5 /', '&g a(2:4)=1,2,3 /', '&g a=1,,3 /', '&g a=3*1.5 b=2 /', &
    '&g b=1 b=2 /', '&g a=1,2 a(2)=9 /', '&g i=7 j(2)=3 j(4)=4 /', '&g m(2,2)=5 /', '&g m(:,2)=1,2,3 /', &
    '&g m=1,2,3,4,5,6 /', '&g m(3,1)=9 m(1,2)=8 /', '&g l=.true. /', '&g l=t /', '&g l=.f. /', "&g c='abc' /", &
    '&g c="it''s" /', "&g c='it''s' /", '&g z=(1.5,2.5) /', '&g s(2)%x=4 s(2)%y=5 /', '&g s%x=4 /', &
    '&g a=1 ! comment~ b=2 /', '&g a=1,~ 2, 3 /', '&g a=1 2 3 /', '&g A=1,2,3,4,5,6 /', '&g a(0)=1 /', '&g q=1 /', &
    '&g a=x /', '&g i=1.5 /', '&g a=1d2 b=-0.5e-1 /', '&g a=2*,4 /', '&g j=2*5, 7 /', '&g b=inf /' /)
  do k = 1, ni
    call run(inp(k))
  end do
contains
  subroutine split(s, rec, nr)
    character(len=*), intent(in) :: s
    character(len=100), intent(out) :: rec(4)
    integer, intent(out) :: nr
    integer :: i, st
    rec = ' '
    nr = 1
    st = 1
    do i = 1, len_trim(s)
      if (s(i:i) == '~') then
        rec(nr) = s(st:i - 1)
        nr = nr + 1
        st = i + 1
      end if
    end do
    rec(nr) = s(st:len_trim(s))
  end subroutine split

  function h8(x) result(r)
    real(8), intent(in) :: x
    character(len=16) :: r
    integer(8) :: n
    n = transfer(x, n)
    write (r, '(Z16.16)') n
  end function h8

  subroutine run(inl)
    character(len=*), intent(in) :: inl
    type t
      real(8) :: x = -999d0, y = -999d0
    end type t
    namelist /g/ a, b, i, j, m, l, c, z, s
    real(8) :: a(5), b
    integer :: i, j(4), m(3, 2), ios, nr, q
    logical :: l
    character(len=8) :: c
    complex(8) :: z
    type(t) :: s(3)
    character(len=100) :: rec(4)
    character(len=2000) :: line
    a = -999d0; b = -999d0; i = -999; j = -999; m = -999; l = .false.; c = 'unset'; z = (-999d0, -999d0)
    call split(inl, rec, nr)
    read (rec(1:nr), nml=g, iostat=ios)
    line = trim(inl) // '|'
    if (ios == 0) then
      line = trim(line) // 'OK|'
    else
      line = trim(line) // 'ERR|'
    end if
    write (line(len_trim(line) + 1:), '(A)') 'a='
    do q = 1, 5
      line = trim(line) // h8(a(q)) // merge('#', ';', q < 5)
    end do
    line = trim(line) // 'b=' // h8(b) // ';i='
    write (line(len_trim(line) + 1:), '(I0)') i
    line = trim(line) // ';j='
    do q = 1, 4
      write (line(len_trim(line) + 1:), '(I0,A)') j(q), merge('#', ';', q < 4)
    end do
    line = trim(line) // 'm='
    do q = 1, 6
      write (line(len_trim(line) + 1:), '(I0,A)') m(mod(q - 1, 3) + 1, (q - 1) / 3 + 1), merge('#', ';', q < 6)
    end do
    line = trim(line) // 'l=' // merge('T', 'F', l) // ';c=' // c // ';z=' // h8(real(z)) // '#' // h8(aimag(z))
    line = trim(line) // ';sx=' // h8(s(2)%x) // ';sy=' // h8(s(2)%y)
    write (*, '(A)') trim(line)
  end subroutine run
end program nmlin
