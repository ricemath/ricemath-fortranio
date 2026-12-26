*> struct rm_fortranio_compare_options (40 bytes). Pass BY REFERENCE,
*> or BY VALUE NULL for exact numbers.
01  RMFIO-COMPARE-OPTIONS.
    05  RMO-ABS-TOL              COMP-2.
    05  RMO-REL-TOL              COMP-2.
    05  RMO-PRINTED-DIGITS       BINARY-LONG.
    05  RMO-NAN-EQUAL            BINARY-LONG.
    05  RMO-EXACT-BLANKS         BINARY-LONG.
    05  FILLER                   BINARY-LONG.
