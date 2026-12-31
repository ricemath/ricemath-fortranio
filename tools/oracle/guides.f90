! Generate guide output with the text reference compiler; no runtime source is read.
program guides
  implicit none
  real(kind=8) :: x, y, dt
  integer :: unit
  character(len=32) :: arg
  character(len=16) :: records(2)
  namelist /sim/ dt
  call get_command_argument(1, arg)
  open(newunit=unit, file=trim(arg)//'/read-fortran-numbers.out', status='replace')
  records(1) = '1.5-3'
  read(records(1), *) x
  write(unit, '(F6.4)') x
  close(unit)
  open(newunit=unit, file=trim(arg)//'/write-formatted-records.out', status='replace')
  write(unit, '(I3,F7.2)') 5, 0.5_8
  close(unit)
  open(newunit=unit, file=trim(arg)//'/read-fixed-width-records.out', status='replace')
  records(1) = '1234'
  records(2) = '12+3'
  read(records, '(F6.2/F5.0)') x, y
  write(unit, '(F5.2)') x
  write(unit, '(I0)') int(y)
  close(unit)
  open(newunit=unit, file=trim(arg)//'/read-namelist-settings.out', status='replace')
  records(1) = '&sim dt=1.5-3 /'
  read(records(1), nml=sim)
  write(unit, '(F6.4)') dt
  close(unit)
end program guides
