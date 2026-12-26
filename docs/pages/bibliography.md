# Bibliography

98 of 106 public functions have a complete source and method. The others are in `docs/missing-citations.txt`.

## fortran_standard

no author named, The Fortran standard text (a paid standard; edition not recorded) (standard).

Checked: no.


Used by:
- `Format::parse`: missing; not read; role: see-also

## gfortran_fmtwrite

ricemath-fortranio repository (2026), Output of tests/oracle/fmtwrite.f90 compiled with gfortran 15.2 (tests/data/fmtwrite.out): records written with a FORMAT (dataset).

Checked: tests/format_write_oracle.rs compares the crate with this file in the gate, 2026-12-25.

- url: tests/data/fmtwrite.out

Used by:
- `write_formatted`: tests/data/fmtwrite.out; read directly; role: algorithm

## gfortran_manual

GNU Fortran developers, GNU Fortran manual, option -fmax-subrecord-length (web).

Checked: no.


Used by:
- no function

## gfortran_numread

ricemath-fortranio repository (2026), Output of tests/oracle/numread.f90 compiled with gfortran 15.2 (tests/data/numread.out): number text read and digits written (dataset).

Checked: tests/numbers_oracle.rs compares the crate with this file in the gate, 2026-12-25.

- url: tests/data/numread.out

Used by:
- `parse_int_field`: tests/data/numread.out, lines of kind INT; read directly; role: algorithm
- `parse_logical_field`: tests/data/numread.out, lines of kind LOGICAL; read directly; role: algorithm
- `parse_radix_field`: tests/data/numread.out, lines of kind RADIX; read directly; role: algorithm
- `parse_real_field`: tests/data/numread.out, lines of kind FIELD; read directly; role: algorithm
- `parse_real_free`: tests/data/numread.out, lines of kind FREE; read directly; role: algorithm

## gfortran_unfmt

ricemath-fortranio repository (2026), Output of tests/oracle/unfmt.f90 compiled with gfortran 15.2 for 4 layouts (tests/data/unfmt_*.out): unformatted record bytes (dataset).

Checked: tests/unformatted_oracle.rs compares the crate with these files in the gate, 2026-12-25.

- url: tests/data/unfmt_m4le.out

Used by:
- `RecordEncoder::put`: tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm
- `RecordReader::get`: tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm
- `RecordWriter::write_record`: tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm
- `detect_layout`: tests/data/unfmt_m4le.out, m4be, m8le, m8be; read directly; role: algorithm

## Functions with a gap

- `Format::parse`: only a paid standard; closed by the owner's decision of 2026-12-25
- `expand_tabs`: no entry yet; the part of the register for this module is not written
- `fixed_columns`: no entry yet; the part of the register for this module is not written
- `read_formatted`: no entry yet; the part of the register for this module is not written
- `read_formatted_with`: no entry yet; the part of the register for this module is not written
- `read_list`: no entry yet; the part of the register for this module is not written
- `read_list_with`: no entry yet; the part of the register for this module is not written
- `write_list`: no entry yet; the part of the register for this module is not written
