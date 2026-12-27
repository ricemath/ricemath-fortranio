# Replace your old Fortran step by step

This page shows how to replace an old Fortran routine with new code, one step at a time.
You keep the old results. You check that the new code gives the same numbers.

The library helps with the files and the numbers. It does not change your Fortran for you.

The complete example is in `examples/replace-old-fortran/`. The test `tests/replace_old_fortran.rs` runs it.

## Step 1. Read the old input files

Old programs read text files with FORMAT and NAMELIST statements.

1. Copy each FORMAT string into your code.
2. Read a number from text with `parse_real_free` for free-format input.
3. Read a fixed-width record with `Format::parse` and `read_formatted`.
4. Compare the first records of your new reader with the old program's output.

## Step 2. Read the old binary files

Some old programs write unformatted binary files.

1. Find the byte order and the record markers of the file with `detect_layout`.
2. Open the file with `DirectFile` or `RecordReader`.
3. Check the first record by its numbers. Do not trust the record size alone.

## Step 3. Record the inputs and outputs of an old routine

Recording copies the values that go into and come out of one call of the old routine.
The module `fortran-capture/rm_capture.f90` does this. It does not change any value of your program.

1. Copy `fortran-capture/rm_capture.f90` next to your old code.
2. In each routine that records, add `use rm_capture`.
3. Call `rmc_open` once at the start. Call `rmc_close` once at the end.
4. Around each call, write `rmc_begin`, then `rmc_in` for each input, then the call, then `rmc_out` for each output, then `rmc_end`.
5. Compile your program with `-DCAPTURE` and check that it prints the same as without it.

The example does this in `driver.F90`. Here is the old routine:

```fortran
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
```

Here is the driver that records three calls:

```fortran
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
```

Run the recording and the plain program, then compare their printouts:

```sh
gfortran -cpp -DCAPTURE rm_capture.f90 old_mean.f90 driver.F90 -o recorder
./recorder > recorder.out
gfortran -cpp old_mean.f90 driver.F90 -o plain
./plain > plain.out
cmp plain.out recorder.out
```

The file `cases.rmcase` now holds the three calls. The printout is in `examples/replace-old-fortran/program.out`.

## Step 4. Write the new routine

Write the new routine so that it adds in the same order as the old one.
Same order gives the same bits. A different order can give a different last digit.

```rust
//! The new routine of the example. It adds in the same order as OLD_MEAN, so the results have the same bits.

/// Returns the total and the average of `x`.
pub fn new_mean(x: &[f64]) -> (f64, f64) {
    let mut total = 0.0;
    for v in x {
        total += *v;
    }
    let avg = total / x.len() as f64;
    (total, avg)
}
```

## Step 5. Replay the recorded calls

The replay reads each recorded call, gives the inputs to your new routine, and compares its outputs with the recorded outputs.

1. Open the cases with `CaseReader::new`.
2. Call `replay` with `Tolerances::default()`. In the closure, read the inputs with `before_data`, run the new routine, and return the outputs by name.
3. Check that `report.equal()` is true.

The test in `tests/replace_old_fortran.rs` does these steps for the example. It also checks that a change of one bit is found.

## Step 6. Compare the outputs by their numbers

The report gives, for each argument, the largest difference, the call number and the subscript.
Read it before you set any tolerance.

1. Look at `report.to_text()`.
2. If the differences are rounding only, set a tolerance for that argument with a reason in your code.
3. Keep the tolerance small. Never set a tolerance to hide a difference that you do not understand.
4. Use `compare_text` for numbers in printed text, and `compare_arrays` for arrays.

## Step 7. Run the test

Run the test of the example with this command:

```sh
cargo test --offline --locked --test replace_old_fortran
```

The test fails when the replay of the new routine differs from the recording.

## DATCOM input and output files

The library reads and writes the text of DATCOM decks and output tables, with the `datcom` feature.

1. Read the input deck with `DatcomDeck`. Check it against your old deck.
2. Read the output tables with `DatcomOutput`. Compare the numbers with `compare_arrays`.
3. Follow steps 3 to 6 for the old DATCOM routine, if you have recorded calls of it.

The library does not run DATCOM. It reads the files that DATCOM writes, and writes files that DATCOM can read.

## What the library does not do

- The library does not translate Fortran. You write the new code yourself.
- The library does no DATCOM calculation. It reads and writes the files only.
- The library does not read every Fortran file. It reads the forms that are listed in the reference pages.
- The recording module does not change your program. It does not run it for you either.
