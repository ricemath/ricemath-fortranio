! Oracle for ricemath-fortranio: reads number texts and prints the result bits, and writes digits.
! Output lines are  KIND|inputs...|result  ; the Rust test tests/numbers_oracle.rs reads them.
program numread
  implicit none
  integer(8) :: seed = 20260101_8
  integer :: i, j, nd, pt, ex, k
  character(len=96) :: s
  character(len=1) :: letters(3) = (/ 'E', 'D', ' ' /)
  real(8) :: x

  ! free-form texts
  call fr('1.5'); call fr('.5'); call fr('5.'); call fr('1E3'); call fr('1D3'); call fr('1.5Q2')
  call fr('1.5+3'); call fr('1.5-3'); call fr('inf'); call fr('-Infinity'); call fr('nan'); call fr('nan(abc)')
  call fr('+7'); call fr('0.1'); call fr('1e400'); call fr('1e-400'); call fr('123456789012345678901234567890')
  call fr('2.2250738585072014e-308'); call fr('4.9e-324'); call fr('2.4703282292062328e-324')
  call fr('2.4703282292062329e-324'); call fr('0.30000000000000004'); call fr('9007199254740993')
  call fr('9007199254740993.0000000000000000000000000001'); call fr('1.7976931348623157e308')
  call fr('1.7976931348623159e308'); call fr('1.5x'); call fr('abc'); call fr('1e'); call fr('e5'); call fr('-.5E-2')
  call fr('16777217'); call fr('0.000000059604644775390625'); call fr('0.000000059604644775390626')
  do i = 1, 300
    nd = 1 + int(rnd() / 8, 4) * 0 + mod(int(rnd(), 4), 25)
    s = ''
    do j = 1, nd
      s(j:j) = achar(48 + mod(int(rnd() / 16, 4), 10))
    end do
    pt = mod(int(rnd(), 4), nd + 1)
    s = s(1:pt) // '.' // s(pt + 1:nd)
    k = 1 + mod(int(rnd(), 4), 3)
    ex = mod(int(rnd(), 4), 640) - 330
    if (k == 3) then
      write (s, '(A,SP,I0)') trim(s), ex
    else
      write (s, '(A,A,I0)') trim(s), letters(k), ex
    end if
    call fr(trim(s))
  end do

  ! F, E, D, G fields: text, w, d, scale, blanks, letter
  call fld('  1234', 6, 2, 0, 'N', 'F'); call fld('  1234', 6, 2, 0, 'Z', 'F'); call fld('1 5', 3, 0, 0, 'Z', 'F')
  call fld('1 5', 3, 0, 0, 'N', 'F'); call fld('      ', 6, 2, 0, 'N', 'F'); call fld('      ', 6, 2, 0, 'Z', 'F')
  call fld('1.5E2', 5, 2, 0, 'N', 'F'); call fld('1.5E2', 5, 2, 2, 'N', 'F'); call fld('1.5', 3, 2, 2, 'N', 'F')
  call fld('1.5', 3, 2, -2, 'N', 'F'); call fld('15', 2, 1, 1, 'N', 'F'); call fld('1E2', 3, 1, 0, 'N', 'F')
  call fld('-.5', 3, 2, 0, 'N', 'F'); call fld('+1.5+3', 6, 2, 0, 'N', 'F'); call fld('1.5 E 2', 7, 2, 0, 'N', 'F')
  call fld('1,5', 3, 2, 0, 'N', 'F'); call fld('1.5D2', 5, 2, 0, 'N', 'E'); call fld('12345678', 8, 3, 0, 'N', 'D')
  call fld('1E', 2, 2, 0, 'N', 'F'); call fld('inf', 3, 2, 0, 'N', 'F'); call fld('  nan', 5, 2, 0, 'N', 'F')
  call fld('1.5e+', 5, 2, 0, 'N', 'F'); call fld('0.1', 3, 0, 0, 'N', 'F'); call fld('123', 3, 5, 0, 'N', 'G')
  call fld('1.5E2 ', 6, 2, 0, 'Z', 'E'); call fld('1.5  ', 5, 2, 0, 'Z', 'F'); call fld(' 1 . 5 ', 7, 2, 0, 'N', 'F')
  call fld('12', 2, 0, 3, 'N', 'F'); call fld('1.5', 3, 0, 1, 'N', 'G'); call fld('1234567', 4, 2, 0, 'N', 'F')
  call fld('1E-2', 4, 5, 2, 'N', 'F'); call fld('-0', 2, 0, 0, 'N', 'F'); call fld('.', 1, 0, 0, 'N', 'F')
  call fld('+', 1, 0, 0, 'N', 'F'); call fld('1..5', 4, 0, 0, 'N', 'F'); call fld('0.1D+400', 8, 0, 0, 'N', 'D')

  ! integers: text, w, blanks
  call ing('  12', 4, 'N'); call ing(' -12', 4, 'N'); call ing('1 2', 3, 'Z'); call ing('1 2', 3, 'N')
  call ing('    ', 4, 'N'); call ing('    ', 4, 'Z'); call ing('+5', 2, 'N'); call ing('9223372036854775807', 19, 'N')
  call ing('9223372036854775808', 19, 'N'); call ing('-9223372036854775808', 20, 'N'); call ing('1.5', 3, 'N')
  call ing('12a', 3, 'N'); call ing('-', 1, 'N'); call ing('1 ', 2, 'Z'); call ing('00012', 5, 'N')

  ! radix: text, w, base
  call rad('101', 3, 2); call rad('777', 3, 8); call rad('ff', 2, 16); call rad('FF', 2, 16)
  call rad('FFFFFFFFFFFFFFFF', 16, 16); call rad('12', 2, 2); call rad('-1', 2, 16); call rad('1g', 2, 16)
  call rad('    ', 4, 16); call rad('1 1', 3, 2); call rad('78', 2, 8); call rad('+1', 2, 16)

  ! logicals: text, w
  call lg('T', 1); call lg('.TRUE.', 6); call lg('f', 1); call lg('.false.', 7); call lg('  t', 3)
  call lg('Tx', 2); call lg('x', 1); call lg(' ', 1); call lg('.', 1); call lg('.t', 2); call lg('.x', 2)
  call lg('F T', 3); call lg('TRUE', 4)

  ! exact digits: ties and random values, F and ES output
  do i = 1, 12
    call dig(tie(i))
  end do
  do i = 1, 400
    call dig(randx())
  end do

contains

  function rnd() result(r)
    integer(8) :: r
    seed = mod(seed * 1103515245_8 + 12345_8, 2147483648_8)
    r = seed
  end function rnd

  function tie(i) result(v)
    integer, intent(in) :: i
    real(8) :: v
    real(8), parameter :: t(12) = (/ 0.25d0, 0.35d0, 0.125d0, 2.5d0, 0.5d0, 1.5d0, 0.375d0, 1d22, 0.45d0, 1.005d0, &
                                     9.5d0, 0.0625d0 /)
    v = t(i)
  end function tie

  function randx() result(v)
    real(8) :: v
    integer(8) :: bits, e, m
    e = 1023 + mod(rnd() / 16, 70_8) - 20
    m = rnd() * 2097152_8 + rnd()
    m = iand(m, 4503599627370495_8)
    bits = e * 4503599627370496_8 + m
    v = transfer(bits, 1.0d0)
  end function randx

  function itoa(n) result(t)
    integer, intent(in) :: n
    character(len=16) :: t
    write (t, '(I0)') n
    t = adjustl(t)
  end function itoa

  function hex(v) result(t)
    real(8), intent(in) :: v
    character(len=16) :: t
    write (t, '(Z16.16)') transfer(v, 0_8)
  end function hex

  subroutine fr(text)
    character(len=*), intent(in) :: text
    real(8) :: v
    real(4) :: v4
    integer :: ios
    v = 0; ios = 0
    read (text, *, iostat=ios) v
    if (ios /= 0) then
      write (*, '(A)') 'FREE|' // text // '|ERR'
    else if (v /= v) then
      write (*, '(A)') 'FREE|' // text // '|NAN'
    else
      write (*, '(A)') 'FREE|' // text // '|' // hex(v)
    end if
    v4 = 0; ios = 0
    read (text, *, iostat=ios) v4
    if (ios == 0 .and. v4 == v4) write (*, '(A,Z8.8)') 'FREE4|' // text // '|', transfer(v4, 0_4)
  end subroutine fr

  subroutine fld(text, w, d, k, mode, letter)
    character(len=*), intent(in) :: text
    integer, intent(in) :: w, d, k
    character(len=1), intent(in) :: mode, letter
    character(len=64) :: fmt, t
    real(8) :: v
    integer :: ios
    t = text // repeat(' ', 40)
    fmt = '(B' // mode // ',' // trim(itoa(k)) // 'P,' // letter // trim(itoa(w)) // '.' // trim(itoa(d)) // ')'
    v = 0
    read (t(1:w), fmt, iostat=ios) v
    if (ios /= 0) then
      write (*, '(A)') 'FIELD|' // mode // '|' // trim(itoa(k)) // '|' // trim(itoa(w)) // '|' // trim(itoa(d)) // '|' &
        // t(1:w) // '|ERR'
    else if (v /= v) then
      write (*, '(A)') 'FIELD|' // mode // '|' // trim(itoa(k)) // '|' // trim(itoa(w)) // '|' // trim(itoa(d)) // '|' &
        // t(1:w) // '|NAN'
    else
      write (*, '(A)') 'FIELD|' // mode // '|' // trim(itoa(k)) // '|' // trim(itoa(w)) // '|' // trim(itoa(d)) // '|' &
        // t(1:w) // '|' // hex(v)
    end if
  end subroutine fld

  subroutine ing(text, w, mode)
    character(len=*), intent(in) :: text
    integer, intent(in) :: w
    character(len=1), intent(in) :: mode
    character(len=64) :: fmt, t
    integer(8) :: v
    integer :: ios
    t = text // repeat(' ', 40)
    fmt = '(B' // mode // ',I' // trim(itoa(w)) // ')'
    v = 0
    read (t(1:w), fmt, iostat=ios) v
    if (ios /= 0) then
      write (*, '(A)') 'INT|' // mode // '|' // trim(itoa(w)) // '|' // t(1:w) // '|ERR'
    else
      write (*, '(A,I0)') 'INT|' // mode // '|' // trim(itoa(w)) // '|' // t(1:w) // '|', v
    end if
  end subroutine ing

  subroutine rad(text, w, base)
    character(len=*), intent(in) :: text
    integer, intent(in) :: w, base
    character(len=64) :: fmt, t
    integer(8) :: v
    integer :: ios
    t = text // repeat(' ', 40)
    if (base == 2) fmt = '(B' // trim(itoa(w)) // ')'
    if (base == 8) fmt = '(O' // trim(itoa(w)) // ')'
    if (base == 16) fmt = '(Z' // trim(itoa(w)) // ')'
    v = 0
    read (t(1:w), fmt, iostat=ios) v
    if (ios /= 0) then
      write (*, '(A)') 'RADIX|' // trim(itoa(base)) // '|' // trim(itoa(w)) // '|' // t(1:w) // '|ERR'
    else
      write (*, '(A,Z16.16)') 'RADIX|' // trim(itoa(base)) // '|' // trim(itoa(w)) // '|' // t(1:w) // '|', v
    end if
  end subroutine rad

  subroutine lg(text, w)
    character(len=*), intent(in) :: text
    integer, intent(in) :: w
    character(len=64) :: t
    logical :: v
    integer :: ios
    t = text // repeat(' ', 40)
    read (t(1:w), '(L' // trim(itoa(w)) // ')', iostat=ios) v
    if (ios /= 0) then
      write (*, '(A)') 'LOGICAL|' // trim(itoa(w)) // '|' // t(1:w) // '|ERR'
    else if (v) then
      write (*, '(A)') 'LOGICAL|' // trim(itoa(w)) // '|' // t(1:w) // '|T'
    else
      write (*, '(A)') 'LOGICAL|' // trim(itoa(w)) // '|' // t(1:w) // '|F'
    end if
  end subroutine lg

  subroutine dig(v)
    real(8), intent(in) :: v
    character(len=100) :: o
    integer :: d, n
    d = mod(int(rnd() / 8, 4), 12)
    write (o, '(F80.' // trim(itoa(d)) // ')') v
    write (*, '(A)') 'FIXED|' // hex(v) // '|' // trim(itoa(d)) // '|' // trim(adjustl(o))
    n = 1 + mod(int(rnd() / 8, 4), 17)
    write (o, '(ES60.' // trim(itoa(n - 1)) // 'E4)') v
    write (*, '(A)') 'EXP|' // hex(v) // '|' // trim(itoa(n)) // '|' // trim(adjustl(o))
  end subroutine dig

end program numread
