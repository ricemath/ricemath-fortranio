*> struct rm_fortranio_value (48 bytes). Pass BY REFERENCE.
*> RMV-RE-BYTES gives the 8 bytes of the double (little-endian host).
01  RMFIO-VALUE.
    05  RMV-KIND                 BINARY-LONG.
    05  FILLER                   BINARY-LONG.
    05  RMV-I                    BINARY-DOUBLE.
    05  RMV-RE                   COMP-2.
    05  RMV-RE-BYTES REDEFINES RMV-RE PIC X(8).
    05  RMV-IM                   COMP-2.
    05  RMV-TEXT                 USAGE POINTER.
    05  RMV-TEXT-LEN             BINARY-DOUBLE UNSIGNED.
