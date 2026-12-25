# Port a routine: record, replay, compare

You have an old Fortran routine and a new Rust one. These steps show that the new one gives the same results.
The complete example is in `examples/replay/` (the old routine `tinterp.f`, the cases `cases.rmcase`, the port `port.rs`,
the report `report.txt`). The gate runs it.

1. **Record.** Copy `fortran-capture/rm_capture.f90` into the old program and compile it with the program. In each
   routine that records, add `use rm_capture`. Around the call of the old routine write
   `call rmc_begin('NAME')`, then `call rmc_in('X', x)` for each input (a COMMON variable too, with a name such as
   `'/BLK/X'`), the call itself, `call rmc_out('Y', y)` for each output, and `call rmc_end()`. Call `rmc_open('cases.rmcase')` once
   at the start and `rmc_close()` at the end. For a long run use `rmc_open('cases.rmcase', 100, 500)`: each 100th call, at most 500.
   An array with a lower bound other than 1 takes it as a third argument: `call rmc_in('X', x, (/ 0 /))`.
   The module does not change any value of the program; check it: the program must print the same with and without it.
2. **Replay.** Read the cases with `CaseReader::new` and call `replay(&mut reader, &tolerances, |call| ...)`.
   The closure reads the inputs of the call with `arg.before_data()`, runs the new routine and returns the outputs
   as `(name, Data)`.
3. **Look at the largest difference.** `report.to_text()` says, for each argument, the largest absolute and relative
   difference, the call number and the subscript (with the lower bounds of the old program), and whether all bits were equal.
4. **Set a tolerance, with a reason.** Start with none (`Tolerances::default()`). If the differences are only rounding, set
   `rel` (or `abs`) for the argument a little above the largest difference, and write the reason beside it in your code:
   for example "the old code fuses multiply and add". Never set a tolerance to hide a difference you do not understand.
5. **Keep the cases as a test.** Use `reduce(&report, n)` and `extract(...)` to keep the `n` worst calls and the calls
   with the smallest and the largest value of each input, save the small file, and replay it in a normal test.

Limits: the reader reads byte order `little` only. The C header `rm_capture.h` is not written yet.
