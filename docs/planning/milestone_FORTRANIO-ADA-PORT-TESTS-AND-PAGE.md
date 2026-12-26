# Milestone FORTRANIO-ADA-PORT-TESTS-AND-PAGE: fortranio: Ada port in ada/ with tests and page

- FORTRANIO-ADA-PORT-TESTS-AND-PAGE-1 | fortranio Ada: crate, gate step, replay program, numbers and FORMAT | a53ecc5fe58b9ad7b2262b2e5a60fe9a7e8e7c2d
  - FORTRANIO-C-LIBRARY | fortranio: C library | adfef8b71e90c23cf70966892afe206c7f13156f
    - FORTRANIO-CAPTURE-AND-REPLAY-RS | fortranio: record the inputs and outputs of an old routine and replay them on the new one | 3da74d059b4ee14c75a5fec813533d981eae882f
      - FORTRANIO-NUMBER-AWARE-COMPARE-RS | fortranio: compare two outputs by their numbers, with tolerances (library and command line) | 266f0ffcb9bbf81fe979a4b3ee377c2b89263432
        - FORTRANIO-FORMATTED-READ-AND-LIST-DIRECTED-RS | fortranio: read a record with a FORMAT, and list-directed read and write (Rust) | 94a2f15b45d99344768930545fef66f00d0c9ff0
          - FORTRANIO-FORMATTED-WRITE-RS | fortranio: write a record with a FORMAT, as gfortran does (Rust) | 42e736230649f2007032f230cea9a50605b32d30
            - FORTRANIO-NUMBERS-AND-FORMAT-PARSER-RS | fortranio: numbers in Fortran text, and the parser for FORMAT (Rust) | b70f5e4aafa6a62b3e3b3dbd5c168d4730ce5241
      - FORTRANIO-UNFORMATTED-FILES-RS | fortranio: read and write unformatted sequential, direct and stream files (Rust) | 6fdbb14b662f528bb698ced2febdd94cda88c8ef
- FORTRANIO-ADA-PORT-TESTS-AND-PAGE-2 | fortranio Ada: list-directed, namelist, unformatted and compare | none (closed without a recorded merge)
  - FORTRANIO-ADA-PORT-TESTS-AND-PAGE-2-1 | fortranio Ada part 2a: list-directed and namelist | 021afa2ee7d2fd195b7ab58a184c53efc846f3d7
  - FORTRANIO-ADA-PORT-TESTS-AND-PAGE-2-2 | fortranio Ada part 2b: unformatted | 56b962059498f75983fdbac8d53b130d1c94a340
  - FORTRANIO-ADA-PORT-TESTS-AND-PAGE-2-3 | fortranio Ada part 2c: compare and page | 2ff2f907412c64418bfdd8b5e0db5a6a6c17402f
- FORTRANIO-ADA-PORT-TESTS-AND-PAGE-3 | fortranio Ada: full replay, coverage test and user page | 55a5cdd7b162c531bf3d2cc621de031857945157
