*> Replays the fixtures of tests/data/ through the C library from COBOL.
*> Environment: RMFIO_FORMAT_CASES, RMFIO_UNFORMATTED_CASES, RMFIO_TABLE_A,
*> RMFIO_TABLE_B name the input files (made by cobol/tests/gen_cases.sh).
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.

ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT CASES ASSIGN TO DYNAMIC WS-FILE-NAME
        ORGANIZATION IS LINE SEQUENTIAL.

DATA DIVISION.
FILE SECTION.
FD  CASES.
01  CASE-LINE                    PIC X(2000).

WORKING-STORAGE SECTION.
COPY RMFIOCON.
COPY RMFIODET.
COPY RMFIOVAL.
COPY RMFIOOPT.

01  WS-FILE-NAME                 PIC X(512).
01  WS-EOF                       PIC X VALUE "N".
01  RC                           BINARY-LONG.
01  FAILS                        BINARY-LONG VALUE 0.
01  CHECKS                       BINARY-LONG VALUE 0.
01  WHAT                         PIC X(60).

*> text and sizes
01  FMT-TEXT                     PIC X(40).
01  FMT-LEN                      BINARY-DOUBLE UNSIGNED.
01  FMT-HANDLE                   USAGE POINTER.
01  REC-TEXT                     PIC X(200).
01  REC-LEN                      BINARY-DOUBLE UNSIGNED.
01  OUT-TEXT                     PIC X(600).
01  OUT-CAP                      BINARY-DOUBLE UNSIGNED VALUE 600.
01  NEEDED                       BINARY-DOUBLE UNSIGNED.
01  ONE                          BINARY-DOUBLE UNSIGNED VALUE 1.
01  GOT                          PIC X(80).
01  ONE-LINE                     PIC X(80).

*> a format case line
01  CASE-FMT.
    05  CF-FORMAT                PIC X(24).
    05  CF-KIND                  PIC X(2).
    05  CF-FLAG                  PIC X.
    05  CF-VALUE                 PIC X(20).
    05  CF-EXPECT                PIC X(80).
01  VAL-INT                      BINARY-DOUBLE.
01  FORMAT-CASES-DONE            BINARY-LONG VALUE 0.
01  READ-BACK-DONE               BINARY-LONG VALUE 0.

*> hex helpers
01  HEX-IN                       PIC X(2000).
01  HEX-LEN                      BINARY-LONG.
01  RAW-BYTES                        PIC X(1000).
01  BYTE-LEN                     BINARY-DOUBLE UNSIGNED.
01  HEX-OUT                      PIC X(2000).
01  HX                           BINARY-LONG.
01  HEX-I                        BINARY-LONG.
01  HEX-N                        BINARY-LONG.
01  HEX-CH                       PIC X.
01  HEX-V                        BINARY-LONG.
01  HEX-DIGITS                   PIC X(16) VALUE "0123456789ABCDEF".
01  BYTE-ORD                     BINARY-LONG.
01  HI                           BINARY-LONG.
01  LO                           BINARY-LONG.

*> unformatted
01  UN-HANDLE                    USAGE POINTER.
01  UN-MARKER                    BINARY-LONG.
01  UN-ENDIAN                    BINARY-LONG.
01  HAS-RECORD                   BINARY-LONG.
01  REC-BUF                      PIC X(1000).
01  REC-NEEDED                   BINARY-DOUBLE UNSIGNED.
01  REC-CAP                      BINARY-DOUBLE UNSIGNED VALUE 1000.
01  EXPECT-TABLE.
    05  EXPECT-HEX OCCURS 20     PIC X(2000).
01  EXPECT-N                     BINARY-LONG VALUE 0.
01  EXPECT-I                     BINARY-LONG.
01  GROUP-OPEN                   PIC X VALUE "N".
01  VARIANTS-DONE                BINARY-LONG VALUE 0.
01  RECORDS-DONE                 BINARY-LONG VALUE 0.

*> compare
01  TEXT-A                       PIC X(4000).
01  TEXT-A-LEN                   BINARY-DOUBLE UNSIGNED.
01  TEXT-B                       PIC X(4000).
01  TEXT-B-LEN                   BINARY-DOUBLE UNSIGNED.
01  TEXT-TMP                     PIC X(4000).
01  TMP-LEN                      BINARY-DOUBLE UNSIGNED.
01  LINE-LEN                     BINARY-LONG.
01  REPORT-BUF                   PIC X(2000).
01  REPORT-CAP                   BINARY-DOUBLE UNSIGNED VALUE 2000.
01  IS-EQUAL                     BINARY-LONG.
01  ARR-A.
    05  ARR-A-ITEM OCCURS 3      COMP-2.
01  ARR-B.
    05  ARR-B-ITEM OCCURS 3      COMP-2.
01  ARR-N                        BINARY-DOUBLE UNSIGNED VALUE 3.
01  ARR-SHAPE.
    05  ARR-SHAPE-ITEM OCCURS 1  BINARY-DOUBLE UNSIGNED.
01  ARR-NDIM                     BINARY-DOUBLE UNSIGNED VALUE 1.
01  NULL-PTR                     USAGE POINTER.

PROCEDURE DIVISION.
MAIN.
    SET NULL-PTR TO NULL
    PERFORM TEST-FORMAT
    PERFORM TEST-UNFORMATTED
    PERFORM TEST-COMPARE
    PERFORM TEST-ERRORS
    DISPLAY "format cases: " FORMAT-CASES-DONE
        ", read-backs: " READ-BACK-DONE
    DISPLAY "unformatted variants: " VARIANTS-DONE
        ", records: " RECORDS-DONE
    DISPLAY "checks: " CHECKS ", failures: " FAILS
    IF FAILS > 0
        DISPLAY "COBOL TESTS FAILED"
        MOVE 1 TO RETURN-CODE
    ELSE
        MOVE 0 TO RETURN-CODE
        DISPLAY "COBOL TESTS PASSED"
    END-IF
    STOP RUN.

CHECK-RC.
    *> Expect RC = 0. WHAT names the check.
    ADD 1 TO CHECKS
    IF RC NOT = 0
        ADD 1 TO FAILS
        DISPLAY "FAIL " FUNCTION TRIM(WHAT) " status " RC " "
            FUNCTION TRIM(RMD-REASON)
    END-IF.

*> ---------------------------------------------------------------
*> FORMAT write and read
*> ---------------------------------------------------------------
TEST-FORMAT.
    MOVE "N" TO WS-EOF
    ACCEPT WS-FILE-NAME FROM ENVIRONMENT "RMFIO_FORMAT_CASES"
    OPEN INPUT CASES
    PERFORM UNTIL WS-EOF = "Y"
        READ CASES
            AT END MOVE "Y" TO WS-EOF
            NOT AT END
                MOVE CASE-LINE TO CASE-FMT
                PERFORM ONE-FORMAT-CASE
        END-READ
    END-PERFORM
    CLOSE CASES.

ONE-FORMAT-CASE.
    ADD 1 TO FORMAT-CASES-DONE
    MOVE SPACES TO FMT-TEXT
    STRING "(" FUNCTION TRIM(CF-FORMAT) ")" DELIMITED BY SIZE
        INTO FMT-TEXT
    COMPUTE FMT-LEN = FUNCTION LENGTH(FUNCTION TRIM(FMT-TEXT))
    MOVE "format_parse" TO WHAT
    CALL "rm_fortranio_format_parse" USING
        BY REFERENCE FMT-TEXT
        BY VALUE FMT-LEN
        BY REFERENCE FMT-HANDLE
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    PERFORM CHECK-RC
    IF RC NOT = 0
        EXIT PARAGRAPH
    END-IF

    *> Write the value, compare with the gfortran text.
    MOVE LOW-VALUES TO RMFIO-VALUE
    IF CF-KIND = "I4"
        MOVE RMFIO-KIND-INT4 TO RMV-KIND
        MOVE FUNCTION NUMVAL(CF-VALUE) TO RMV-I
    ELSE
        MOVE RMFIO-KIND-REAL8 TO RMV-KIND
        MOVE CF-VALUE TO HEX-IN
        MOVE 16 TO HEX-LEN
        PERFORM HEX-TO-BYTES
        MOVE RAW-BYTES(1:8) TO RMV-RE-BYTES
    END-IF
    MOVE "format_write" TO WHAT
    CALL "rm_fortranio_format_write" USING
        BY VALUE FMT-HANDLE
        BY REFERENCE RMFIO-VALUE
        BY VALUE ONE
        BY REFERENCE OUT-TEXT
        BY VALUE OUT-CAP
        BY REFERENCE NEEDED
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    PERFORM CHECK-RC
    IF RC = 0
        MOVE SPACES TO GOT
        UNSTRING OUT-TEXT DELIMITED BY X"0A" INTO GOT
        ADD 1 TO CHECKS
        IF GOT NOT = CF-EXPECT
            ADD 1 TO FAILS
            DISPLAY "FAIL write " FUNCTION TRIM(CF-FORMAT) " "
                FUNCTION TRIM(CF-VALUE) ": got [" FUNCTION TRIM(GOT)
                "] want [" FUNCTION TRIM(CF-EXPECT) "]"
        END-IF
    END-IF

    *> Read the gfortran text back; for the plain I and F forms the value
    *> must write again to the same text.
    IF CF-FLAG = "Y"
        ADD 1 TO READ-BACK-DONE
        MOVE SPACES TO REC-TEXT
        MOVE CF-EXPECT TO REC-TEXT
        COMPUTE REC-LEN =
            FUNCTION LENGTH(FUNCTION TRIM(CF-EXPECT TRAILING)) + 1
        MOVE X"0A" TO REC-TEXT(REC-LEN:1)
        MOVE LOW-VALUES TO RMFIO-VALUE
        IF CF-KIND = "I4"
            MOVE RMFIO-KIND-INT4 TO RMV-KIND
        ELSE
            MOVE RMFIO-KIND-REAL8 TO RMV-KIND
        END-IF
        MOVE "format_read" TO WHAT
        CALL "rm_fortranio_format_read" USING
            BY VALUE FMT-HANDLE
            BY REFERENCE REC-TEXT
            BY VALUE REC-LEN
            BY REFERENCE RMFIO-VALUE
            BY VALUE ONE
            BY REFERENCE RMFIO-DETAIL
            RETURNING RC
        PERFORM CHECK-RC
        IF RC = 0
            IF CF-KIND = "I4"
                MOVE FUNCTION NUMVAL(CF-VALUE) TO VAL-INT
                ADD 1 TO CHECKS
                IF RMV-I NOT = VAL-INT
                    ADD 1 TO FAILS
                    DISPLAY "FAIL read " FUNCTION TRIM(CF-FORMAT)
                        " [" FUNCTION TRIM(CF-EXPECT) "]"
                END-IF
            ELSE
                CALL "rm_fortranio_format_write" USING
                    BY VALUE FMT-HANDLE
                    BY REFERENCE RMFIO-VALUE
                    BY VALUE ONE
                    BY REFERENCE OUT-TEXT
                    BY VALUE OUT-CAP
                    BY REFERENCE NEEDED
                    BY REFERENCE RMFIO-DETAIL
                    RETURNING RC
                MOVE "format_write after read" TO WHAT
                PERFORM CHECK-RC
                MOVE SPACES TO GOT
                UNSTRING OUT-TEXT DELIMITED BY X"0A" INTO GOT
                ADD 1 TO CHECKS
                IF GOT NOT = CF-EXPECT
                    ADD 1 TO FAILS
                    DISPLAY "FAIL read-back " FUNCTION TRIM(CF-FORMAT)
                        " got [" FUNCTION TRIM(GOT) "] want ["
                        FUNCTION TRIM(CF-EXPECT) "]"
                END-IF
            END-IF
        END-IF
    END-IF
    CALL "rm_fortranio_format_free" USING BY VALUE FMT-HANDLE.

*> ---------------------------------------------------------------
*> Unformatted records
*> ---------------------------------------------------------------
TEST-UNFORMATTED.
    MOVE "N" TO WS-EOF
    ACCEPT WS-FILE-NAME FROM ENVIRONMENT "RMFIO_UNFORMATTED_CASES"
    OPEN INPUT CASES
    PERFORM UNTIL WS-EOF = "Y"
        READ CASES
            AT END MOVE "Y" TO WS-EOF
            NOT AT END
                IF CASE-LINE(1:1) = "F"
                    PERFORM CHECK-GROUP
                    PERFORM START-GROUP
                ELSE
                    ADD 1 TO EXPECT-N
                    MOVE CASE-LINE(2:) TO EXPECT-HEX(EXPECT-N)
                END-IF
        END-READ
    END-PERFORM
    PERFORM CHECK-GROUP
    CLOSE CASES.

START-GROUP.
    MOVE 0 TO EXPECT-N
    MOVE "Y" TO GROUP-OPEN
    MOVE FUNCTION NUMVAL(CASE-LINE(2:1)) TO UN-MARKER
    MOVE FUNCTION NUMVAL(CASE-LINE(3:1)) TO UN-ENDIAN
    MOVE CASE-LINE(4:) TO HEX-IN
    COMPUTE HEX-LEN = FUNCTION LENGTH(FUNCTION TRIM(HEX-IN))
    PERFORM HEX-TO-BYTES.

CHECK-GROUP.
    IF GROUP-OPEN NOT = "Y"
        EXIT PARAGRAPH
    END-IF
    MOVE "N" TO GROUP-OPEN
    ADD 1 TO VARIANTS-DONE
    MOVE "records_new" TO WHAT
    CALL "rm_fortranio_records_new" USING
        BY REFERENCE RAW-BYTES
        BY VALUE BYTE-LEN
        BY VALUE UN-MARKER
        BY VALUE UN-ENDIAN
        BY REFERENCE UN-HANDLE
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    PERFORM CHECK-RC
    IF RC NOT = 0
        EXIT PARAGRAPH
    END-IF
    PERFORM VARYING EXPECT-I FROM 1 BY 1 UNTIL EXPECT-I > EXPECT-N
        MOVE "records_next" TO WHAT
        CALL "rm_fortranio_records_next" USING
            BY VALUE UN-HANDLE
            BY REFERENCE REC-BUF
            BY VALUE REC-CAP
            BY REFERENCE REC-NEEDED
            BY REFERENCE HAS-RECORD
            BY REFERENCE RMFIO-DETAIL
            RETURNING RC
        PERFORM CHECK-RC
        ADD 1 TO CHECKS
        IF RC = 0 AND HAS-RECORD = 1
            ADD 1 TO RECORDS-DONE
            MOVE REC-BUF TO RAW-BYTES
            MOVE REC-NEEDED TO BYTE-LEN
            PERFORM BYTES-TO-HEX
            IF HEX-OUT NOT = EXPECT-HEX(EXPECT-I)
                ADD 1 TO FAILS
                DISPLAY "FAIL record " EXPECT-I " marker "
                    UN-MARKER " endian " UN-ENDIAN
            END-IF
        ELSE
            ADD 1 TO FAILS
            DISPLAY "FAIL no record " EXPECT-I
        END-IF
    END-PERFORM
    *> After the last record the reader reports the end of the data.
    CALL "rm_fortranio_records_next" USING
        BY VALUE UN-HANDLE
        BY REFERENCE REC-BUF
        BY VALUE REC-CAP
        BY REFERENCE REC-NEEDED
        BY REFERENCE HAS-RECORD
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    MOVE "records_next at end" TO WHAT
    PERFORM CHECK-RC
    ADD 1 TO CHECKS
    IF HAS-RECORD NOT = 0
        ADD 1 TO FAILS
        DISPLAY "FAIL extra record"
    END-IF
    CALL "rm_fortranio_records_free" USING BY VALUE UN-HANDLE.

*> ---------------------------------------------------------------
*> Compare
*> ---------------------------------------------------------------
TEST-COMPARE.
    ACCEPT WS-FILE-NAME FROM ENVIRONMENT "RMFIO_TABLE_A"
    PERFORM LOAD-TEXT
    MOVE TEXT-TMP TO TEXT-A
    MOVE TMP-LEN TO TEXT-A-LEN
    ACCEPT WS-FILE-NAME FROM ENVIRONMENT "RMFIO_TABLE_B"
    PERFORM LOAD-TEXT
    MOVE TEXT-TMP TO TEXT-B
    MOVE TMP-LEN TO TEXT-B-LEN

    *> A table equals itself; the two tables differ (their date line).
    MOVE "compare_text same" TO WHAT
    PERFORM CALL-COMPARE-TEXT-AA
    PERFORM CHECK-RC
    ADD 1 TO CHECKS
    IF IS-EQUAL NOT = 1
        ADD 1 TO FAILS
        DISPLAY "FAIL same text is not equal"
    END-IF
    MOVE "compare_text differ" TO WHAT
    CALL "rm_fortranio_compare_text" USING
        BY REFERENCE TEXT-A
        BY VALUE TEXT-A-LEN
        BY REFERENCE TEXT-B
        BY VALUE TEXT-B-LEN
        BY VALUE NULL-PTR
        BY REFERENCE REPORT-BUF
        BY VALUE REPORT-CAP
        BY REFERENCE NEEDED
        BY REFERENCE IS-EQUAL
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    PERFORM CHECK-RC
    ADD 1 TO CHECKS
    IF IS-EQUAL NOT = 0
        ADD 1 TO FAILS
        DISPLAY "FAIL different texts are equal"
    END-IF

    *> Arrays of doubles: three values from the format fixtures.
    MOVE 3 TO ARR-SHAPE-ITEM(1)
    MOVE 1.5 TO ARR-A-ITEM(1)
    COMPUTE ARR-A-ITEM(2) = ARR-A-ITEM(1) * 3
    COMPUTE ARR-A-ITEM(3) = ARR-A-ITEM(2) / 7
    MOVE ARR-A TO ARR-B
    MOVE "compare_arrays same" TO WHAT
    PERFORM CALL-COMPARE-ARRAYS
    PERFORM CHECK-RC
    ADD 1 TO CHECKS
    IF IS-EQUAL NOT = 1
        ADD 1 TO FAILS
        DISPLAY "FAIL same arrays are not equal"
    END-IF
    COMPUTE ARR-B-ITEM(2) = ARR-A-ITEM(2) + 1
    MOVE "compare_arrays differ" TO WHAT
    PERFORM CALL-COMPARE-ARRAYS
    PERFORM CHECK-RC
    ADD 1 TO CHECKS
    IF IS-EQUAL NOT = 0
        ADD 1 TO FAILS
        DISPLAY "FAIL different arrays are equal"
    END-IF
    *> With an absolute tolerance of 2 they agree.
    MOVE 2.0 TO RMO-ABS-TOL
    MOVE 0.0 TO RMO-REL-TOL
    MOVE 0 TO RMO-PRINTED-DIGITS RMO-NAN-EQUAL RMO-EXACT-BLANKS
    MOVE "compare_arrays tolerance" TO WHAT
    CALL "rm_fortranio_compare_arrays" USING
        BY REFERENCE ARR-A
        BY REFERENCE ARR-B
        BY VALUE ARR-N
        BY REFERENCE ARR-SHAPE
        BY VALUE ARR-NDIM
        BY REFERENCE RMFIO-COMPARE-OPTIONS
        BY REFERENCE REPORT-BUF
        BY VALUE REPORT-CAP
        BY REFERENCE NEEDED
        BY REFERENCE IS-EQUAL
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    PERFORM CHECK-RC
    ADD 1 TO CHECKS
    IF IS-EQUAL NOT = 1
        ADD 1 TO FAILS
        DISPLAY "FAIL tolerance not applied"
    END-IF.

CALL-COMPARE-TEXT-AA.
    CALL "rm_fortranio_compare_text" USING
        BY REFERENCE TEXT-A
        BY VALUE TEXT-A-LEN
        BY REFERENCE TEXT-A
        BY VALUE TEXT-A-LEN
        BY VALUE NULL-PTR
        BY REFERENCE REPORT-BUF
        BY VALUE REPORT-CAP
        BY REFERENCE NEEDED
        BY REFERENCE IS-EQUAL
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC.

CALL-COMPARE-ARRAYS.
    CALL "rm_fortranio_compare_arrays" USING
        BY REFERENCE ARR-A
        BY REFERENCE ARR-B
        BY VALUE ARR-N
        BY REFERENCE ARR-SHAPE
        BY VALUE ARR-NDIM
        BY VALUE NULL-PTR
        BY REFERENCE REPORT-BUF
        BY VALUE REPORT-CAP
        BY REFERENCE NEEDED
        BY REFERENCE IS-EQUAL
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC.

LOAD-TEXT.
    *> Reads the file named in WS-FILE-NAME; each line ends with LF.
    MOVE SPACES TO TEXT-TMP
    MOVE 0 TO TMP-LEN
    MOVE "N" TO WS-EOF
    OPEN INPUT CASES
    PERFORM UNTIL WS-EOF = "Y"
        READ CASES
            AT END MOVE "Y" TO WS-EOF
            NOT AT END
                COMPUTE LINE-LEN =
                    FUNCTION LENGTH(FUNCTION TRIM(CASE-LINE TRAILING))
                IF FUNCTION TRIM(CASE-LINE) = SPACES
                    MOVE 0 TO LINE-LEN
                END-IF
                IF LINE-LEN > 0
                    MOVE CASE-LINE(1:LINE-LEN)
                        TO TEXT-TMP(TMP-LEN + 1:LINE-LEN)
                END-IF
                ADD LINE-LEN TO TMP-LEN
                ADD 1 TO TMP-LEN
                MOVE X"0A" TO TEXT-TMP(TMP-LEN:1)
        END-READ
    END-PERFORM
    CLOSE CASES.

*> ---------------------------------------------------------------
*> Input that the library rejects: the caller gets a status.
*> ---------------------------------------------------------------
TEST-ERRORS.
    MOVE "(I" TO FMT-TEXT
    MOVE 2 TO FMT-LEN
    CALL "rm_fortranio_format_parse" USING
        BY REFERENCE FMT-TEXT
        BY VALUE FMT-LEN
        BY REFERENCE FMT-HANDLE
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    ADD 1 TO CHECKS
    IF RC NOT = RMFIO-INVALID-INPUT
        ADD 1 TO FAILS
        DISPLAY "FAIL bad FORMAT status " RC
    END-IF
    ADD 1 TO CHECKS
    IF RMD-REASON = SPACES OR LOW-VALUES
        ADD 1 TO FAILS
        DISPLAY "FAIL no reason in detail"
    END-IF

    *> A null text pointer.
    CALL "rm_fortranio_format_parse" USING
        BY VALUE NULL-PTR
        BY VALUE FMT-LEN
        BY REFERENCE FMT-HANDLE
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    ADD 1 TO CHECKS
    IF RC NOT = RMFIO-NULL-POINTER
        ADD 1 TO FAILS
        DISPLAY "FAIL null pointer status " RC
    END-IF

    *> A record marker of 3 bytes does not exist.
    MOVE 3 TO UN-MARKER
    MOVE 0 TO UN-ENDIAN
    MOVE 0 TO BYTE-LEN
    CALL "rm_fortranio_records_new" USING
        BY REFERENCE RAW-BYTES
        BY VALUE BYTE-LEN
        BY VALUE UN-MARKER
        BY VALUE UN-ENDIAN
        BY REFERENCE UN-HANDLE
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    ADD 1 TO CHECKS
    IF RC = 0
        ADD 1 TO FAILS
        DISPLAY "FAIL marker 3 accepted"
    END-IF

    *> A buffer that is too small: status LENGTH and the needed size.
    MOVE "(F8.2)" TO FMT-TEXT
    MOVE 6 TO FMT-LEN
    CALL "rm_fortranio_format_parse" USING
        BY REFERENCE FMT-TEXT
        BY VALUE FMT-LEN
        BY REFERENCE FMT-HANDLE
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    MOVE "format_parse (F8.2)" TO WHAT
    PERFORM CHECK-RC
    MOVE LOW-VALUES TO RMFIO-VALUE
    MOVE RMFIO-KIND-REAL8 TO RMV-KIND
    MOVE 2.5 TO RMV-RE
    MOVE 2 TO REC-CAP
    CALL "rm_fortranio_format_write" USING
        BY VALUE FMT-HANDLE
        BY REFERENCE RMFIO-VALUE
        BY VALUE ONE
        BY REFERENCE OUT-TEXT
        BY VALUE REC-CAP
        BY REFERENCE NEEDED
        BY REFERENCE RMFIO-DETAIL
        RETURNING RC
    ADD 1 TO CHECKS
    IF RC NOT = RMFIO-LENGTH OR NEEDED < 3
        ADD 1 TO FAILS
        DISPLAY "FAIL small buffer: status " RC " needed " NEEDED
    END-IF
    CALL "rm_fortranio_format_free" USING BY VALUE FMT-HANDLE.

*> ---------------------------------------------------------------
*> Hex helpers
*> ---------------------------------------------------------------
HEX-TO-BYTES.
    *> HEX-IN (HEX-LEN digits) to RAW-BYTES (BYTE-LEN bytes).
    MOVE LOW-VALUES TO RAW-BYTES
    COMPUTE BYTE-LEN = HEX-LEN / 2
    PERFORM VARYING HEX-I FROM 1 BY 1 UNTIL HEX-I > BYTE-LEN
        COMPUTE HX = HEX-I * 2 - 1
        MOVE HEX-IN(HX:1) TO HEX-CH
        PERFORM HEX-DIGIT
        MOVE HEX-V TO HI
        MOVE HEX-IN(HX + 1:1) TO HEX-CH
        PERFORM HEX-DIGIT
        MOVE HEX-V TO LO
        COMPUTE BYTE-ORD = HI * 16 + LO
        MOVE FUNCTION CHAR(BYTE-ORD + 1) TO RAW-BYTES(HEX-I:1)
    END-PERFORM.

HEX-DIGIT.
    MOVE 0 TO HEX-V
    PERFORM VARYING HEX-N FROM 1 BY 1 UNTIL HEX-N > 16
        IF HEX-DIGITS(HEX-N:1) = HEX-CH
            COMPUTE HEX-V = HEX-N - 1
        END-IF
    END-PERFORM.

BYTES-TO-HEX.
    *> RAW-BYTES (BYTE-LEN bytes) to HEX-OUT.
    MOVE SPACES TO HEX-OUT
    PERFORM VARYING HEX-I FROM 1 BY 1 UNTIL HEX-I > BYTE-LEN
        COMPUTE BYTE-ORD = FUNCTION ORD(RAW-BYTES(HEX-I:1)) - 1
        COMPUTE HI = BYTE-ORD / 16
        COMPUTE LO = BYTE-ORD - HI * 16
        COMPUTE HX = HEX-I * 2 - 1
        MOVE HEX-DIGITS(HI + 1:1) TO HEX-OUT(HX:1)
        MOVE HEX-DIGITS(LO + 1:1) TO HEX-OUT(HX + 1:1)
    END-PERFORM.
