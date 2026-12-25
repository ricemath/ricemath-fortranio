! Oracle for ricemath-fortranio: list-directed input (READ *) of gfortran, from internal records.
! Output lines:  INPUT|KIND|ios|VALUES   (INPUT: records split by '~', each padded with blanks to 40 characters;
! ios: OK or ERR; VALUES split by '#': R8:<hex>, R4:<hex>, I4:<dec>, L:<T|F>, A:<8 characters>, C8:<hex>:<hex>,
! C4:<hex>:<hex>). KIND is R8 R4 I4 L A C8 C4 (three values; two for C8 and C4) or R8D (decimal comma, three values).
! The values before the first one that fails are set; the others keep their start values. tests/list_oracle.rs reads them.
program listin
  implicit none
  integer, parameter :: ni = 61
  character(len=60) :: inp(ni)
  integer :: k
  inp = (/ character(len=60) :: &
    '1 2 3', '1,2,3', '1, 2, 3', ' 1 , 2 , 3 ', '1,,3', ',,3', ',2', '2*4,/', '3*1.5', '2*', '2*,5', '1 2 /', '/', &
    '1/', '1.5d0 2.5e1 -3', '1.5+2 .5 5.', '.5 5. 1e3', 'T F T', '.true. .false. t', "'ab' 'cd' 'ef'", '"ab" "cd" "ef"', &
    'ab cd ef', "'it''s' x y", "'a,b' c d", '(1.0,2.0) (3,4)', '(1.0, 2.0)', '( 1.0 , 2.0 ) 7', 'inf nan -inf', '1~2~3', &
    '1,~2,~3', '~~1 2 3', "'abc~def' x y", '1 2', '1', '', 'x', '1;2;3', '  7  ', '0 0 0', '+5 -5 5', '99999999999 1 1', &
    '3*(1,2)', '1 ,, 3', '1,2,3,4', '2*1 2*2', '1*5', '1.5 x 3', '-0 -0.0 0.0', '1e400 1e-400 1d2', '0*5', '2*T F', &
    '5 /ignored', "'' 'a' ''", 'abcdefghij k l', '"say ""hi""" a b', '1e 2 3', '1.5e+ 2 3', '  ,  ,  ', 'F,T,F', '.f .t .f', &
    '1 2 3 ! c' /)
  do k = 1, ni
    call run_r8(inp(k))
    call run_r4(inp(k))
    call run_i4(inp(k))
    call run_l(inp(k))
    call run_a(inp(k))
    call run_c8(inp(k))
    call run_c4(inp(k))
    call run_r8d(inp(k))
  end do
contains
  subroutine split(s, rec, nr)
    character(len=*), intent(in) :: s
    character(len=40), intent(out) :: rec(8)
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
    character(len=19) :: r
    write (r, '(A,Z16.16)') 'R8:', transfer(x, 1_8)
  end function h8
  function h4(x) result(r)
    real(4), intent(in) :: x
    character(len=11) :: r
    write (r, '(A,Z8.8)') 'R4:', transfer(x, 1_4)
  end function h4

  subroutine show(s, kind, ios, vals)
    character(len=*), intent(in) :: s, kind, vals
    integer, intent(in) :: ios
    character(len=3) :: st
    st = 'OK'
    if (ios /= 0) st = 'ERR'
    print '(A)', trim(s) // '|' // kind // '|' // trim(st) // '|' // trim(vals)
  end subroutine show

  subroutine run_r8(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    real(8) :: a(3)
    integer :: nr, ios
    call split(s, rec, nr)
    a = -99d0
    read (rec(1:nr), *, iostat = ios) a
    call show(s, 'R8', ios, h8(a(1)) // '#' // h8(a(2)) // '#' // h8(a(3)))
  end subroutine run_r8
  subroutine run_r8d(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    real(8) :: a(3)
    integer :: nr, ios
    call split(s, rec, nr)
    a = -99d0
    read (rec(1:nr), *, iostat = ios, decimal = 'comma') a
    call show(s, 'R8D', ios, h8(a(1)) // '#' // h8(a(2)) // '#' // h8(a(3)))
  end subroutine run_r8d
  subroutine run_r4(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    real(4) :: a(3)
    integer :: nr, ios
    call split(s, rec, nr)
    a = -99e0
    read (rec(1:nr), *, iostat = ios) a
    call show(s, 'R4', ios, h4(a(1)) // '#' // h4(a(2)) // '#' // h4(a(3)))
  end subroutine run_r4
  subroutine run_i4(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    integer(4) :: a(3)
    integer :: nr, ios
    character(len=80) :: v
    call split(s, rec, nr)
    a = -99
    read (rec(1:nr), *, iostat = ios) a
    write (v, '(A,I0,A,I0,A,I0)') 'I4:', a(1), '#I4:', a(2), '#I4:', a(3)
    call show(s, 'I4', ios, v)
  end subroutine run_i4
  subroutine run_l(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    logical :: a(3)
    integer :: nr, ios
    character(len=3) :: t(3)
    integer :: i
    call split(s, rec, nr)
    a = (/ .false., .true., .false. /)
    read (rec(1:nr), *, iostat = ios) a
    do i = 1, 3
      t(i) = 'L:F'
      if (a(i)) t(i) = 'L:T'
    end do
    call show(s, 'L', ios, t(1) // '#' // t(2) // '#' // t(3))
  end subroutine run_l
  subroutine run_a(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    character(len=8) :: a(3)
    integer :: nr, ios
    call split(s, rec, nr)
    a = '########'
    read (rec(1:nr), *, iostat = ios) a
    call show(s, 'A', ios, 'A:' // a(1) // '#A:' // a(2) // '#A:' // a(3))
  end subroutine run_a
  subroutine run_c8(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    complex(8) :: a(2)
    integer :: nr, ios
    character(len=80) :: v
    call split(s, rec, nr)
    a = cmplx(-99d0, -99d0, 8)
    read (rec(1:nr), *, iostat = ios) a
    write (v, '(A,Z16.16,A,Z16.16,A,Z16.16,A,Z16.16)') 'C8:', transfer(real(a(1)), 1_8), ':', transfer(aimag(a(1)), 1_8), &
      '#C8:', transfer(real(a(2)), 1_8), ':', transfer(aimag(a(2)), 1_8)
    call show(s, 'C8', ios, v)
  end subroutine run_c8
  subroutine run_c4(s)
    character(len=*), intent(in) :: s
    character(len=40) :: rec(8)
    complex(4) :: a(2)
    integer :: nr, ios
    character(len=80) :: v
    call split(s, rec, nr)
    a = cmplx(-99e0, -99e0, 4)
    read (rec(1:nr), *, iostat = ios) a
    write (v, '(A,Z8.8,A,Z8.8,A,Z8.8,A,Z8.8)') 'C4:', transfer(real(a(1)), 1_4), ':', transfer(aimag(a(1)), 1_4), &
      '#C4:', transfer(real(a(2)), 1_4), ':', transfer(aimag(a(2)), 1_4)
    call show(s, 'C4', ios, v)
  end subroutine run_c4
end program listin
