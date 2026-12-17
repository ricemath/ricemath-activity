      *> Replays the fixture file tests/fixtures/values.tsv (float64 rows)
      *> through the C library. Run from the repository root.
      *> Functions replayed: margules, van_laar, wilson, nrtl, uniquac,
      *> regular and regular_flory_huggins (ln_gamma and gibbs_excess).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES-FILE ASSIGN TO "tests/fixtures/cases.tsv"
               ORGANIZATION LINE SEQUENTIAL.
           SELECT VALUES-FILE ASSIGN TO "tests/fixtures/values.tsv"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES-FILE.
       01 CASES-LINE               PIC X(8192).
       FD VALUES-FILE.
       01 VALUES-LINE              PIC X(8192).
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMDETAIL.
       COPY RMSTRUCT.
       01 EOF-FLAG                 PIC X VALUE "N".
       01 N-FIELDS                 BINARY-LONG VALUE 0.
       01 FIELD-TABLE.
          05 FLD OCCURS 700.
             10 FLD-CASE           BINARY-LONG.
             10 FLD-NAME           PIC X(8).
             10 FLD-COUNT          BINARY-LONG.
             10 FLD-VAL            COMP-2 OCCURS 160.
       01 P-CASE                   PIC X(12).
       01 P-NAME                   PIC X(12).
       01 P-TEXT                   PIC X(8192).
       01 C-FUNCTION               PIC X(48).
       01 C-CASE                   PIC X(12).
       01 C-T                      PIC X(40).
       01 C-X                      PIC X(8192).
       01 C-I                      PIC X(12).
       01 C-ERROR                  PIC X(48).
       01 C-O                      PIC X(40).
       01 C-SCALE                  PIC X(40).
       01 C-K                      PIC X(12).
       01 PARSED.
          05 PARSED-N              BINARY-LONG.
          05 PARSED-VAL            COMP-2 OCCURS 160.
       01 TOKEN                    PIC X(60).
       01 POS                      BINARY-LONG.
       01 LIM                      BINARY-LONG.
       01 NUM                      COMP-2.
       01 MANT-TXT                 PIC X(60).
       01 EXP-TXT                  PIC X(60).
       01 EXP-N                    BINARY-LONG.
       01 POW10                    COMP-2.
       01 NAN-BITS                 PIC X(8) VALUE X"000000000000F87F".
       01 NAN-VAL REDEFINES NAN-BITS COMP-2.
       01 INF-BITS                 PIC X(8) VALUE X"000000000000F07F".
       01 INF-VAL REDEFINES INF-BITS COMP-2.
       01 NEG-INF-BITS             PIC X(8) VALUE X"000000000000F0FF".
       01 NEG-INF-VAL REDEFINES NEG-INF-BITS COMP-2.
      *> Tables that the structs point to (float64).
       01 TBL-A                    COMP-2 OCCURS 160.
       01 TBL-B                    COMP-2 OCCURS 160.
       01 TBL-E                    COMP-2 OCCURS 160.
       01 TBL-F                    COMP-2 OCCURS 160.
       01 TBL-ALPHA                COMP-2 OCCURS 160.
       01 TBL-R                    COMP-2 OCCURS 160.
       01 TBL-Q                    COMP-2 OCCURS 160.
       01 TBL-V                    COMP-2 OCCURS 160.
       01 TBL-DELTA                COMP-2 OCCURS 160.
       01 TBL-X                    COMP-2 OCCURS 160.
       01 TBL-WORK                 COMP-2 OCCURS 160.
       01 TBL-OUT                  COMP-2 OCCURS 160.
       01 X-N                      BINARY-LONG.
       01 CASE-N                   BINARY-DOUBLE UNSIGNED.
       01 WORK-LEN                 BINARY-DOUBLE UNSIGNED.
       01 OUT-LEN                  BINARY-DOUBLE UNSIGNED.
       01 X-LEN                    BINARY-DOUBLE UNSIGNED.
       01 A12                      COMP-2.
       01 A21                      COMP-2.
       01 T-K                      COMP-2.
       01 X1                       COMP-2.
       01 RC                       BINARY-LONG.
       01 KIND                     BINARY-LONG.
       01 WANT-KIND                BINARY-LONG.
       01 ROW-I                    BINARY-LONG.
       01 EXPECT                   COMP-2.
       01 EXPECT-BITS REDEFINES EXPECT PIC X(8).
       01 SCALE-V                  COMP-2.
       01 K-V                      COMP-2.
       01 EPS                      COMP-2 VALUE 2.220446049250313E-16.
       01 DIFF                     COMP-2.
       01 GOT                      COMP-2.
       01 GOT-BITS REDEFINES GOT   PIC X(8).
       01 BOUND                    COMP-2.
       01 WANT-CASE                BINARY-LONG.
       01 WANT-NAME                PIC X(8).
       01 FOUND-AT                 BINARY-LONG.
       01 J                        BINARY-LONG.
       01 N-ROWS                   BINARY-LONG VALUE 0.
       01 N-OK                     BINARY-LONG VALUE 0.
       01 N-BAD                    BINARY-LONG VALUE 0.
       01 N-OTHER                  BINARY-LONG VALUE 0.
       01 ROW-OK                   PIC X.
       PROCEDURE DIVISION.
       MAIN-PARA.
           PERFORM LOAD-CASES
           OPEN INPUT VALUES-FILE
           MOVE "N" TO EOF-FLAG
           PERFORM UNTIL EOF-FLAG = "Y"
              READ VALUES-FILE
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END PERFORM ROW
              END-READ
           END-PERFORM
           CLOSE VALUES-FILE
           DISPLAY "replay rows checked: " N-ROWS " ok: " N-OK
                   " bad: " N-BAD " (other functions: " N-OTHER ")"
           IF N-BAD > 0 OR N-OK = 0
              DISPLAY "REPLAY FAILED"
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "REPLAY PASSED"
           END-IF
           STOP RUN.

       LOAD-CASES.
           OPEN INPUT CASES-FILE
           MOVE "N" TO EOF-FLAG
           PERFORM UNTIL EOF-FLAG = "Y"
              READ CASES-FILE
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END
                    IF CASES-LINE(1:1) NOT = "#" AND
                       CASES-LINE(1:4) NOT = "case"
                       PERFORM STORE-CASE-LINE
                    END-IF
              END-READ
           END-PERFORM
           CLOSE CASES-FILE.

       STORE-CASE-LINE.
           MOVE SPACES TO P-CASE P-NAME P-TEXT
           UNSTRING CASES-LINE DELIMITED BY X"09"
              INTO P-CASE P-NAME P-TEXT
           ADD 1 TO N-FIELDS
           COMPUTE FLD-CASE(N-FIELDS) = FUNCTION NUMVAL(P-CASE)
           MOVE P-NAME TO FLD-NAME(N-FIELDS)
           PERFORM PARSE-LIST-TEXT
           MOVE PARSED-N TO FLD-COUNT(N-FIELDS)
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > PARSED-N
              MOVE PARSED-VAL(J) TO FLD-VAL(N-FIELDS, J)
           END-PERFORM.

      *> P-TEXT holds a comma list; "-" means empty.
       PARSE-LIST-TEXT.
           MOVE 0 TO PARSED-N
           MOVE FUNCTION LENGTH(FUNCTION TRIM(P-TEXT TRAILING)) TO LIM
           IF P-TEXT(1:1) = SPACE OR (P-TEXT(1:1) = "-" AND LIM = 1)
              EXIT PARAGRAPH
           END-IF
           MOVE 1 TO POS
           PERFORM UNTIL POS > LIM
              MOVE SPACES TO TOKEN
              UNSTRING P-TEXT(1:LIM) DELIMITED BY ","
                 INTO TOKEN WITH POINTER POS
              PERFORM PARSE-TOKEN
              ADD 1 TO PARSED-N
              MOVE NUM TO PARSED-VAL(PARSED-N)
           END-PERFORM.

       PARSE-TOKEN.
           EVALUATE FUNCTION TRIM(TOKEN)
              WHEN "nan"  MOVE NAN-VAL TO NUM
              WHEN "inf"  MOVE INF-VAL TO NUM
              WHEN "-inf" MOVE NEG-INF-VAL TO NUM
              WHEN OTHER
                 PERFORM PARSE-DECIMAL
           END-EVALUATE.

      *> A decimal with an optional exponent, exact to one rounding.
       PARSE-DECIMAL.
           MOVE SPACES TO MANT-TXT EXP-TXT
           INSPECT TOKEN CONVERTING "e" TO "E"
           UNSTRING TOKEN DELIMITED BY "E" INTO MANT-TXT EXP-TXT
           COMPUTE NUM = FUNCTION NUMVAL-F(MANT-TXT)
           IF EXP-TXT NOT = SPACES
              COMPUTE EXP-N = FUNCTION NUMVAL(EXP-TXT)
              MOVE 1 TO POW10
              IF EXP-N < 0 COMPUTE EXP-N = 0 - EXP-N END-IF
              PERFORM EXP-N TIMES
                 COMPUTE POW10 = POW10 * 10
              END-PERFORM
              IF FUNCTION NUMVAL(EXP-TXT) < 0
                 COMPUTE NUM = NUM / POW10
              ELSE
                 COMPUTE NUM = NUM * POW10
              END-IF
           END-IF.

      *> Finds field WANT-NAME of case WANT-CASE; FOUND-AT is 0 if none.
       FIND-FIELD.
           MOVE 0 TO FOUND-AT
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > N-FIELDS
              IF FLD-CASE(J) = WANT-CASE AND FLD-NAME(J) = WANT-NAME
                 MOVE J TO FOUND-AT
                 EXIT PERFORM
              END-IF
           END-PERFORM.

       ROW.
           IF VALUES-LINE(1:1) = "#" OR VALUES-LINE(1:8) = "function"
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO C-FUNCTION C-CASE C-T C-X C-I C-ERROR C-O
                          C-SCALE C-K
           UNSTRING VALUES-LINE DELIMITED BY X"09"
              INTO C-FUNCTION C-CASE C-T C-X C-I C-ERROR C-O C-SCALE C-K
           IF NOT (C-FUNCTION(1:8) = "margules" OR
                   C-FUNCTION(1:8) = "van_laar" OR
                   C-FUNCTION(1:6) = "wilson" OR
                   C-FUNCTION(1:4) = "nrtl" OR
                   C-FUNCTION(1:7) = "uniquac" OR
                   C-FUNCTION(1:7) = "regular")
              ADD 1 TO N-OTHER
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO N-ROWS
           MOVE "Y" TO ROW-OK
           PERFORM SETUP-CALL
           PERFORM CALL-FUNCTION
           IF C-ERROR(1:1) = "-"
              PERFORM CHECK-VALUE
           ELSE
              PERFORM CHECK-ERROR
           END-IF
           IF ROW-OK = "Y"
              ADD 1 TO N-OK
           ELSE
              ADD 1 TO N-BAD
              DISPLAY "MISMATCH " FUNCTION TRIM(C-FUNCTION) " case "
                      FUNCTION TRIM(C-CASE) " i " FUNCTION TRIM(C-I)
                      " rc " RC
           END-IF.

      *> Copy the case fields into the tables and fill the structs.
       SETUP-CALL.
           COMPUTE WANT-CASE = FUNCTION NUMVAL(C-CASE)
           MOVE C-X TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           MOVE PARSED-N TO X-N
           MOVE PARSED-N TO X-LEN
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 160
              MOVE 0 TO TBL-WORK(J) TBL-OUT(J) TBL-X(J)
           END-PERFORM
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > PARSED-N
              MOVE PARSED-VAL(J) TO TBL-X(J)
           END-PERFORM
           MOVE 0 TO X1
           IF PARSED-N > 0 MOVE TBL-X(1) TO X1 END-IF
           MOVE 0 TO T-K
           IF C-T(1:1) NOT = "-"
              MOVE C-T TO TOKEN
              PERFORM PARSE-DECIMAL
              MOVE NUM TO T-K
           END-IF
           MOVE "n" TO WANT-NAME
           PERFORM FIND-FIELD
           MOVE 0 TO CASE-N
           IF FOUND-AT > 0 MOVE FLD-VAL(FOUND-AT, 1) TO CASE-N END-IF
           MOVE "a12" TO WANT-NAME
           PERFORM FIND-FIELD
           MOVE 0 TO A12
           IF FOUND-AT > 0 MOVE FLD-VAL(FOUND-AT, 1) TO A12 END-IF
           MOVE "a21" TO WANT-NAME
           PERFORM FIND-FIELD
           MOVE 0 TO A21
           IF FOUND-AT > 0 MOVE FLD-VAL(FOUND-AT, 1) TO A21 END-IF
           MOVE CASE-N TO RM-I-N RM-NT-N RM-UT-N
           PERFORM LOAD-TABLES
           MOVE CASE-N TO OUT-LEN
           IF C-FUNCTION(1:7) = "regular" MOVE X-LEN TO OUT-LEN END-IF
           IF C-FUNCTION(1:4) = "nrtl"
              COMPUTE WORK-LEN = RM-NRTL-WORK * CASE-N
           ELSE
              COMPUTE WORK-LEN = RM-WILSON-WORK * CASE-N
           END-IF
           MOVE "work" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0 MOVE FLD-VAL(FOUND-AT, 1) TO WORK-LEN END-IF
           MOVE "out" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0 MOVE FLD-VAL(FOUND-AT, 1) TO OUT-LEN END-IF.

      *> One table per field; a missing field keeps a null pointer, length 0.
       LOAD-TABLES.
           SET RM-I-A RM-I-B RM-I-E RM-I-F TO NULL
           SET RM-NT-A RM-NT-B RM-NT-E RM-NT-F RM-NRTL-ALPHA TO NULL
           SET RM-UT-A RM-UT-B RM-UT-E RM-UT-F RM-UQ-R RM-UQ-Q TO NULL
           SET RM-RG-V RM-RG-DELTA TO NULL
           MOVE 0 TO RM-I-A-LEN RM-I-B-LEN RM-I-E-LEN RM-I-F-LEN
                     RM-NT-A-LEN RM-NT-B-LEN RM-NT-E-LEN RM-NT-F-LEN
                     RM-NRTL-ALPHA-LEN RM-UT-A-LEN RM-UT-B-LEN
                     RM-UT-E-LEN RM-UT-F-LEN RM-UQ-R-LEN RM-UQ-Q-LEN
                     RM-RG-V-LEN RM-RG-DELTA-LEN
           MOVE "a" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-A(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-I-A-LEN RM-NT-A-LEN
                                          RM-UT-A-LEN
              SET RM-I-A RM-NT-A RM-UT-A TO ADDRESS OF TBL-A(1)
           END-IF
           MOVE "b" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-B(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-I-B-LEN RM-NT-B-LEN
                                          RM-UT-B-LEN
              SET RM-I-B RM-NT-B RM-UT-B TO ADDRESS OF TBL-B(1)
           END-IF
           MOVE "e" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-E(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-I-E-LEN RM-NT-E-LEN
                                          RM-UT-E-LEN
              SET RM-I-E RM-NT-E RM-UT-E TO ADDRESS OF TBL-E(1)
           END-IF
           MOVE "f" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-F(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-I-F-LEN RM-NT-F-LEN
                                          RM-UT-F-LEN
              SET RM-I-F RM-NT-F RM-UT-F TO ADDRESS OF TBL-F(1)
           END-IF
           MOVE "alpha" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-ALPHA(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-NRTL-ALPHA-LEN
              SET RM-NRTL-ALPHA TO ADDRESS OF TBL-ALPHA(1)
           END-IF
           MOVE "r" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-R(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UQ-R-LEN
              SET RM-UQ-R TO ADDRESS OF TBL-R(1)
           END-IF
           MOVE "q" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-Q(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UQ-Q-LEN
              SET RM-UQ-Q TO ADDRESS OF TBL-Q(1)
           END-IF
           MOVE "v" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-V(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-RG-V-LEN
              SET RM-RG-V TO ADDRESS OF TBL-V(1)
           END-IF
           MOVE "delta" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING J FROM 1 BY 1 UNTIL J > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, J) TO TBL-DELTA(J)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-RG-DELTA-LEN
              SET RM-RG-DELTA TO ADDRESS OF TBL-DELTA(1)
           END-IF.

       CALL-FUNCTION.
           MOVE -1 TO RC
           EVALUATE FUNCTION TRIM(C-FUNCTION)
              WHEN "margules_ln_gamma"
                 CALL "rm_activity_margules_ln_gamma" USING
                    BY VALUE A12 BY VALUE A21 BY VALUE X1
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "margules_gibbs_excess"
                 CALL "rm_activity_margules_gibbs_excess" USING
                    BY VALUE A12 BY VALUE A21 BY VALUE X1
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "van_laar_ln_gamma"
                 CALL "rm_activity_van_laar_ln_gamma" USING
                    BY VALUE A12 BY VALUE A21 BY VALUE X1
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "van_laar_gibbs_excess"
                 CALL "rm_activity_van_laar_gibbs_excess" USING
                    BY VALUE A12 BY VALUE A21 BY VALUE X1
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "wilson_ln_gamma"
                 CALL "rm_activity_wilson_ln_gamma" USING
                    BY REFERENCE RM-INTERACTION BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-WORK(1) BY VALUE WORK-LEN
                    BY REFERENCE TBL-OUT(1) BY VALUE OUT-LEN
                    BY REFERENCE RM-DETAIL RETURNING RC
              WHEN "wilson_gibbs_excess"
                 CALL "rm_activity_wilson_gibbs_excess" USING
                    BY REFERENCE RM-INTERACTION BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "nrtl_ln_gamma"
                 CALL "rm_activity_nrtl_ln_gamma" USING
                    BY REFERENCE RM-NRTL BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-WORK(1) BY VALUE WORK-LEN
                    BY REFERENCE TBL-OUT(1) BY VALUE OUT-LEN
                    BY REFERENCE RM-DETAIL RETURNING RC
              WHEN "nrtl_gibbs_excess"
                 CALL "rm_activity_nrtl_gibbs_excess" USING
                    BY REFERENCE RM-NRTL BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "uniquac_ln_gamma"
                 CALL "rm_activity_uniquac_ln_gamma" USING
                    BY REFERENCE RM-UNIQUAC BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-WORK(1) BY VALUE WORK-LEN
                    BY REFERENCE TBL-OUT(1) BY VALUE OUT-LEN
                    BY REFERENCE RM-DETAIL RETURNING RC
              WHEN "uniquac_gibbs_excess"
                 CALL "rm_activity_uniquac_gibbs_excess" USING
                    BY REFERENCE RM-UNIQUAC BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "regular_ln_gamma"
                 CALL "rm_activity_regular_ln_gamma" USING
                    BY REFERENCE RM-REGULAR BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY VALUE OUT-LEN
                    BY REFERENCE RM-DETAIL RETURNING RC
              WHEN "regular_gibbs_excess"
                 CALL "rm_activity_regular_gibbs_excess" USING
                    BY REFERENCE RM-REGULAR BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN "regular_flory_huggins_ln_gamma"
                 CALL "rm_activity_regular_flory_huggins_ln_gamma"
                    USING BY REFERENCE RM-REGULAR BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY VALUE OUT-LEN
                    BY REFERENCE RM-DETAIL RETURNING RC
              WHEN "regular_flory_huggins_gibbs_excess"
                 CALL "rm_activity_regular_flory_huggins_gibbs_excess"
                    USING BY REFERENCE RM-REGULAR BY VALUE T-K
                    BY REFERENCE TBL-X(1) BY VALUE X-LEN
                    BY REFERENCE TBL-OUT(1) BY REFERENCE RM-DETAIL
                    RETURNING RC
              WHEN OTHER
                 DISPLAY "unknown function " FUNCTION TRIM(C-FUNCTION)
                 MOVE "N" TO ROW-OK
           END-EVALUATE.

       CHECK-VALUE.
           IF RC NOT = 0
              MOVE "N" TO ROW-OK
              EXIT PARAGRAPH
           END-IF
           COMPUTE ROW-I = FUNCTION NUMVAL(C-I) + 1
           MOVE C-O TO TOKEN
           PERFORM PARSE-DECIMAL
           MOVE NUM TO EXPECT
           MOVE C-SCALE TO TOKEN
           PERFORM PARSE-DECIMAL
           MOVE NUM TO SCALE-V
           COMPUTE K-V = FUNCTION NUMVAL(C-K)
           MOVE TBL-OUT(ROW-I) TO GOT
      *> Normalise a negative zero before the decimal arithmetic.
           IF GOT-BITS = X"0000000000000080"
              MOVE X"0000000000000000" TO GOT-BITS
           END-IF
           IF EXPECT-BITS = X"0000000000000080"
              MOVE X"0000000000000000" TO EXPECT-BITS
           END-IF
           COMPUTE DIFF = FUNCTION ABS(GOT - EXPECT)
           COMPUTE BOUND = K-V * EPS * SCALE-V
           IF DIFF > BOUND
              DISPLAY "got " GOT " want " EXPECT " diff "
                      DIFF " bound " BOUND " x " X1
              MOVE "N" TO ROW-OK
           END-IF.

       CHECK-ERROR.
           CALL "rm_activity_error_kind" USING BY VALUE RC
              RETURNING KIND
           EVALUATE TRUE
              WHEN C-ERROR(1:12) = "InvalidInput" MOVE 1 TO WANT-KIND
              WHEN C-ERROR(1:7) = "NoValue" MOVE 2 TO WANT-KIND
              WHEN OTHER MOVE -2 TO WANT-KIND
           END-EVALUATE
           IF KIND NOT = WANT-KIND
              MOVE "N" TO ROW-OK
           END-IF.
