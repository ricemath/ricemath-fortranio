! Oracle for ricemath-fortranio: writes values with FORMAT and prints the records.
! Output lines are  FORMAT|VALUES|INDEX|RECORD  or  FORMAT|VALUES|ERR  ; tests/format_write_oracle.rs reads them.
! VALUES: items split by ';' : R8:<hex bits>, R4:<hex bits>, I4:<dec>, I8:<dec>, L:<T|F>, A:<text>,
! C8:<hex>:<hex>, C4:<hex>:<hex>. The format text has no outer parentheses.
program fmtwrite
  implicit none
  integer, parameter :: nv = 36
  real(8) :: v(nv)
  integer(4) :: i4v(10)
  integer(8) :: i8v(10)
  integer :: i, j, k, m, iw, id, ie, ik, ir
  integer :: ws(12) = (/ 0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 16 /)
  integer :: ds(6) = (/ 0, 1, 2, 3, 5, 8 /)
  character(len=2) :: modes(5) = (/ 'RU', 'RD', 'RZ', 'RN', 'RC' /)
  character(len=64) :: f
  integer(4) :: za(8)
  real(8) :: zero, big, nan8, inf8
  real(4) :: nan4, inf4, sub4
  integer :: bw(8) = (/ 0, 4, 8, 12, 24, 33, 34, 66 /), lw(6) = (/ 0, 1, 2, 5, 8, 12 /)
  character(len=1) :: bz(3) = (/ 'B', 'O', 'Z' /)

  zero = 0d0
  sub4 = nearest(0e0, 1e0)
  inf8 = 1d0 / zero
  nan8 = zero / zero
  inf4 = real(inf8, 4)
  nan4 = real(nan8, 4)
  v = (/ 0d0, -zero, 0.5d0, -0.5d0, 0.05d0, 1.234d0, 9.9995d0, 99.995d0, 0.0005d0, 1d10, 1.5d0, 2.5d0, 0.125d0, &
         -2.25d-101, 1d-5, 123456.789d0, 1d100, 1d300, tiny(1d0), 5d-324, huge(1d0), inf8, -inf8, nan8, &
         0.99999d0, 999.5d0, 1d0, 0.1d0, -123.456d0, 1d-300, 0.375d0, 3.5d0, 9.5d0, 0.995d0, -9.99d-5, 12345.6789d0 /)
  v(2) = -1d0 * 0d0
  v(2) = sign(0d0, -1d0)
  i4v = (/ 0, 1, -1, 12, -123, 99999, -99999, huge(1_4), -huge(1_4) - 1_4, 255 /)
  i8v = (/ 0_8, 1_8, -1_8, 12_8, -123_8, 99999_8, -99999_8, huge(1_8), -huge(1_8) - 1_8, 4294967296_8 /)

  ! F
  do iw = 1, 12
    do id = 1, 6
      write (f, '(A,I0,A,I0)') 'F', ws(iw), '.', ds(id)
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      if (ws(iw) == 0 .or. ws(iw) == 3 .or. ws(iw) == 5 .or. ws(iw) == 8 .or. ws(iw) == 12) then
        do i = 1, nv
          if (finite4(v(i))) call e4(trim(f), real(v(i), 4))
        end do
        call e4(trim(f), inf4); call e4(trim(f), -inf4); call e4(trim(f), nan4)
        call e4(trim(f), sub4); call e4(trim(f), huge(1e0)); call e4(trim(f), 0.1e0)
      end if
    end do
  end do
  ! rounding modes
  do ir = 1, 5
    do id = 1, 3
      write (f, '(A,A,I0)') modes(ir) // ',F8.', '', ds(id)
      do i = 1, nv
        call e8(trim(f), v(i))
        call e8('S,' // trim(f), -v(i))
      end do
      do i = 1, nv
        write (f, '(A,A,I0)') modes(ir) // ',E12.', '', ds(id)
        call e8(trim(f), v(i))
      end do
    end do
  end do
  ! F with scale factor
  do ik = -2, 3
    if (ik == 0) cycle
    do iw = 1, 2
      do id = 1, 2
        write (f, '(I0,A,I0,A,I0)') ik, 'PF', 6 + 6 * iw, '.', 3 * id - 3 + 2 * (id - 1)
        do i = 1, nv
          call e8(trim(f), v(i))
        end do
      end do
    end do
  end do
  ! directed rounding of tiny values: 10**(-n)
  do i = 1, 45
    call e8('RU,F10.0', 10d0**(-i)); call e8('RU,F10.2', 10d0**(-i)); call e8('RU,F22.20', 10d0**(-i))
    call e8('RD,F10.0', -(10d0**(-i))); call e8('RD,F10.2', -(10d0**(-i))); call e8('RD,F22.20', -(10d0**(-i)))
  end do
  ! E, D
  do iw = 1, 12
    do id = 1, 5
      write (f, '(A,I0,A,I0)') 'E', ws(iw), '.', ds(id)
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      if (ws(iw) == 0 .or. ws(iw) == 8 .or. ws(iw) == 12) then
        do i = 1, nv
          if (finite4(v(i))) call e4(trim(f), real(v(i), 4))
        end do
        call e4(trim(f), sub4); call e4(trim(f), huge(1e0)); call e4(trim(f), inf4); call e4(trim(f), nan4)
      end if
      write (f, '(A,I0,A,I0)') 'D', ws(iw), '.', ds(id)
      if (ws(iw) >= 7) then
        do i = 1, nv
          call e8(trim(f), v(i))
        end do
      end if
    end do
  end do
  do ie = 1, 4
    do id = 2, 4, 2
      write (f, '(A,I0,A,I0,A,I0)') 'E', 14, '.', id, 'E', ie
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      write (f, '(A,I0,A,I0,A,I0)') 'E', 0, '.', id, 'E', ie
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
    end do
  end do
  ! E with scale factor
  do ik = -3, 5
    if (ik == 0) cycle
    do id = 1, 3
      write (f, '(I0,A,I0,A,I0)') ik, 'PE', 16, '.', 4
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      write (f, '(I0,A,I0,A,I0)') ik, 'PD', 14, '.', 4
      call e8(trim(f), v(id + 4))
      write (f, '(I0,A,I0,A,I0)') ik, 'PE', 13, '.', 4
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      exit
    end do
  end do
  do ik = -7, 9, 4
    write (f, '(I0,A)') ik, 'PE20.8'
    do i = 1, nv
      call e8(trim(f), v(i))
    end do
  end do
  ! EN, ES
  do iw = 1, 12
    if (ws(iw) /= 0 .and. ws(iw) < 6) cycle
    do id = 1, 4
      write (f, '(A,I0,A,I0)') 'EN', ws(iw), '.', ds(id)
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      write (f, '(A,I0,A,I0)') 'ES', ws(iw), '.', ds(id)
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
    end do
  end do
  do i = 1, nv
    call e8('2PEN14.3', v(i)); call e8('2PES14.3', v(i)); call e8('-1PES14.3', v(i))
    call e8('EN14.3E1', v(i)); call e8('ES14.3E4', v(i)); call e8('EN0.3', v(i))
  end do
  ! G
  do iw = 3, 12, 3
    do id = 1, 6
      write (f, '(A,I0,A,I0)') 'G', 4 * ws(iw) / 3 + 4, '.', ds(id)
      do i = 1, nv
        call e8(trim(f), v(i))
      end do
      call e8('1P' // trim(f), v(15)); call e8('1P' // trim(f), v(6)); call e8('2P' // trim(f), v(11))
      call e8('-1P' // trim(f), v(11)); call e8('RZ,' // trim(f), v(7)); call e8('RU,' // trim(f), v(6))
      do i = 1, nv
        if (finite4(v(i))) call e4(trim(f), real(v(i), 4))
      end do
    end do
  end do
  do i = 1, nv
    call e8('G16.3E2', v(i)); call e8('G0', v(i)); call e8('G0.5', v(i))
    call e8('G0.3', v(i)); call e8('G20.0', v(i)); call e8('G12.0', v(i))
  end do
  ! integers
  do iw = 1, 6
    do id = 0, 5
      select case (iw)
      case (1); k = 0
      case (2); k = 1
      case (3); k = 3
      case (4); k = 5
      case (5); k = 8
      case default; k = 12
      end select
      do m = 1, 3
        if (m == 1) write (f, '(A,I0)') 'I', k
        if (m == 2) write (f, '(A,I0)') 'SP,I', k
        if (m == 3) write (f, '(A,I0)') 'SS,I', k
        if (id > 0) write (f, '(A,A,I0)') trim(f), '.', id - 1
        do i = 1, 10
          call ei4(trim(f), i4v(i)); call ei8(trim(f), i8v(i))
        end do
      end do
    end do
  end do
  do iw = 1, 8
    do id = 0, 3
      do m = 1, 3
        k = bw(iw)
        write (f, '(A,I0)') bz(m), k
        if (id > 0) write (f, '(A,A,I0)') trim(f), '.', 4 * id - 3
        do i = 1, 10
          call ei4(trim(f), i4v(i)); call ei8(trim(f), i8v(i))
        end do
        call e8(trim(f), v(11)); call e4(trim(f), real(v(11), 4))
      end do
    end do
  end do
  ! L, A, G for other types
  do iw = 1, 6
    write (f, '(A,I0)') 'L', lw(iw)
    if (iw > 1) then
      call el(trim(f), .true.); call el(trim(f), .false.)
    end if
    write (f, '(A,I0)') 'G', lw(iw)
    call el(trim(f), .true.); call el(trim(f), .false.)
    write (f, '(A,I0,A)') 'G', lw(iw), '.3'
    call el(trim(f), .true.); call ei4(trim(f), -42); call ei8(trim(f), 123456_8)
    write (f, '(A,I0)') 'G', lw(iw)
    call ei4(trim(f), -42); call ei8(trim(f), 123456_8); call ea(trim(f), 'abcdef')
    write (f, '(A,I0)') 'A', lw(iw)
    if (iw > 1) then
      call ea(trim(f), 'abcdef'); call ea(trim(f), 'x')
    end if
  end do
  call ea('A', 'hello'); call ea('A,A', 'hello')
  ! mismatches
  call ei4('F8.2', 3); call e8('I5', 3d0); call el('I5', .true.); call ea('I5', 'x'); call ei4('L5', 3)
  call e8('L5', 3d0); call ei4('L5', 0); call e8('L5', 0d0); call ei8('L5', 5_8); call e4('L5', 0.5e0); call ea('F8.2', 'x'); call el('F8.2', .true.); call ei4('E10.3', 3); call ea('L2', 'x')
  call ei8('F8.2', 3_8); call e4('I5', 3e0); call ea('E10.3', 'x')
  ! control: T, TL, TR, X, /, :, strings, DC, S
  call emix('I3,2X,F6.2,T2,A', 7, 3.25d0, 'abc')
  call emix('I3,X,F6.2,TL4,A', 7, 3.25d0, 'abcd')
  call emix('I3,TR3,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('T5,I3,T1,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('I3,5X', 7, 3.25d0, 'abcd')
  call emix('I3,T10', 7, 3.25d0, 'abcd')
  call emix('I3,/,F6.2,/,A', 7, 3.25d0, 'abcd')
  call emix('I3,//,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('I3,/', 7, 3.25d0, 'abcd')
  call emix('/,I3', 7, 3.25d0, 'abcd')
  call emix('I3,:,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('I3,'':'',F6.2,A', 7, 3.25d0, 'abcd')
  call emix('"x=",I3,'' y='',F6.2,''#''', 7, 3.25d0, 'abcd')
  call emix('DC,I3,F8.3,A', 7, 3.25d0, 'abcd')
  call emix('DC,I3,E12.3,A', 7, 3.25d0, 'abcd')
  call emix('DC,DP,I3,F8.3,A', 7, -3.25d0, 'abcd')
  call emix('SP,I3,F8.3,SS,I3', 7, 3.25d0, 'abcd')
  call emix('SP,I3,S,F8.3,A', 7, 3.25d0, 'abcd')
  call emix('I3,5HABCDE,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('I3,F6.2', 7, 3.25d0, 'abcd')
  call emix('I3,F6.2,A,I3', 7, 3.25d0, 'abcd')
  call emix('I3,F6.2,A,I3,:,''z''', 7, 3.25d0, 'abcd')
  call emix('I3,F6.2,A,''end'',I3,''tail''', 7, 3.25d0, 'abcd')
  call emix('''start'',I3,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('1PF6.2,I3,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('I3,F6.2,A', 7, 3.25d0, 'abcd')
  call emix('I3,F6.2,T1,A,TR1,A3', 7, 3.25d0, 'abcd')
  ! more values than descriptors
  do i = 0, 7
    za = (/ (j * 11 - 20, j = 1, 8) /)
    call eints('I4', za, i); call eints('I4,I4', za, i); call eints('2I4', za, i); call eints('3I4,/', za, i)
    call eints('I4,/', za, i); call eints('(I4)', za, i); call eints('2(I4)', za, i); call eints('2(I4),I3', za, i)
    call eints('I2,(I3,1X)', za, i); call eints('I2,2(I3,1X)', za, i); call eints('I2,(I3,1X),I1', za, i)
    call eints('(I2,I3),I4', za, i); call eints('I4,(I2,I3)', za, i); call eints('2(2(I3,1X),/)', za, i)
    call eints('''a'',I4', za, i); call eints('I4,''a''', za, i); call eints('I4,:,''a''', za, i)
    call eints('*(I4,1X)', za, i); call eints('I2,*(I3)', za, i); call eints('2I3,*(/,I2)', za, i)
    call eints('I3,2(/,I3)', za, i); call eints('2(I3,/)', za, i); call eints('I3,(I3,:,'',''),I1', za, i)
    call eints('3(I2,:,'';''),''.''', za, i); call eints('2(I3,2X),T3,I2', za, i)
    call eints('"a"', za, i); call eints('/', za, i); call eints('', za, i); call eints('X', za, i); call eints('I4,2X', za, i)
  end do
contains
  logical function finite4(x)
    real(8), intent(in) :: x
    finite4 = (x == x) .and. abs(x) < 3d38 .and. (x == 0d0 .or. abs(x) > 1.5d-45)
  end function finite4

  subroutine begin()
    close (10)
    open (10, status='scratch', form='formatted')
  end subroutine begin

  subroutine hex8(x, s)
    real(8), intent(in) :: x
    character(len=*), intent(out) :: s
    write (s, '(A,Z16.16)') 'R8:', transfer(x, 0_8)
  end subroutine hex8

  subroutine finish(f, spec, ios)
    character(len=*), intent(in) :: f, spec
    integer, intent(in) :: ios
    character(len=512) :: buf
    integer :: n, ios2, idx
    if (ios /= 0) then
      write (*, '(A)') f // '|' // spec // '|ERR'
      return
    end if
    rewind (10)
    idx = 0
    do
      n = 0
      read (10, '(A)', advance='no', size=n, iostat=ios2) buf
      if (is_iostat_end(ios2)) exit
      idx = idx + 1
      write (*, '(A,I0,A)') f // '|' // spec // '|', idx, '|' // buf(1:n)
      if (ios2 > 0) exit
    end do
  end subroutine finish

  subroutine e8(f, x)
    character(len=*), intent(in) :: f
    real(8), intent(in) :: x
    character(len=64) :: spec
    integer :: ios
    call begin()
    call hex8(x, spec)
    write (10, '(' // f // ')', iostat=ios) x
    call finish(f, trim(spec), ios)
  end subroutine e8

  subroutine e4(f, x)
    character(len=*), intent(in) :: f
    real(4), intent(in) :: x
    character(len=64) :: spec
    integer :: ios
    call begin()
    write (spec, '(A,Z8.8)') 'R4:', transfer(x, 0_4)
    write (10, '(' // f // ')', iostat=ios) x
    call finish(f, trim(spec), ios)
  end subroutine e4

  subroutine ei4(f, x)
    character(len=*), intent(in) :: f
    integer(4), intent(in) :: x
    character(len=64) :: spec
    integer :: ios
    call begin()
    write (spec, '(A,I0)') 'I4:', x
    write (10, '(' // f // ')', iostat=ios) x
    call finish(f, trim(spec), ios)
  end subroutine ei4

  subroutine ei8(f, x)
    character(len=*), intent(in) :: f
    integer(8), intent(in) :: x
    character(len=64) :: spec
    integer :: ios
    call begin()
    write (spec, '(A,I0)') 'I8:', x
    write (10, '(' // f // ')', iostat=ios) x
    call finish(f, trim(spec), ios)
  end subroutine ei8

  subroutine el(f, x)
    character(len=*), intent(in) :: f
    logical, intent(in) :: x
    integer :: ios
    call begin()
    write (10, '(' // f // ')', iostat=ios) x
    if (x) then
      call finish(f, 'L:T', ios)
    else
      call finish(f, 'L:F', ios)
    end if
  end subroutine el

  subroutine ea(f, x)
    character(len=*), intent(in) :: f
    character(len=*), intent(in) :: x
    integer :: ios
    call begin()
    write (10, '(' // f // ')', iostat=ios) x
    call finish(f, 'A:' // x, ios)
  end subroutine ea

  subroutine emix(f, i, x, s)
    character(len=*), intent(in) :: f, s
    integer(4), intent(in) :: i
    real(8), intent(in) :: x
    character(len=96) :: spec
    integer :: ios
    call begin()
    write (spec, '(A,I0,A,Z16.16,A)') 'I4:', i, ';R8:', transfer(x, 0_8), ';A:' // s
    write (10, '(' // f // ')', iostat=ios) i, x, s
    call finish(f, trim(spec), ios)
  end subroutine emix

  subroutine eints(f, a, n)
    character(len=*), intent(in) :: f
    integer(4), intent(in) :: a(8)
    integer, intent(in) :: n
    character(len=200) :: spec
    integer :: ios, q
    call begin()
    spec = ''
    do q = 1, n
      if (q > 1) spec = trim(spec) // ';'
      write (spec(len_trim(spec) + 1:), '(A,I0)') 'I4:', a(q)
    end do
    if (n == 0) spec = 'NONE'
    write (10, '(' // f // ')', iostat=ios) a(1:n)
    call finish(f, trim(spec), ios)
  end subroutine eints
end program fmtwrite
