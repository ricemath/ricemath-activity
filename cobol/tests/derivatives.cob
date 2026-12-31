      *> Given generated UNIFAC cases, when COBOL calls the derivatives,
      *> then each result agrees with its independent reference bound.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DERIVATIVES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES-FILE ASSIGN TO "tests/fixtures/cases.tsv"
               ORGANIZATION LINE SEQUENTIAL.
           SELECT VALUES-FILE ASSIGN TO "tests/data/unifac_derivatives.tsv"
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
       01 T                        COMP-2.
       01 X                        COMP-2 OCCURS 160.
       01 WORK                     COMP-2 OCCURS 160.
       01 OUT                      COMP-2 OCCURS 160.
       01 TBL-NU                   COMP-2 OCCURS 160.
       01 TBL-MAIN                 BINARY-DOUBLE UNSIGNED OCCURS 160.
       01 G                        BINARY-DOUBLE UNSIGNED.
       01 EXPECT-LEN               BINARY-DOUBLE UNSIGNED.
       01 NAME-PTR                 POINTER.
       01 C-RESULT                 PIC X(8192).
       01 EXPECTED                 COMP-2 OCCURS 160.
       01 EXPECT-N                 BINARY-LONG.
       01 K                        BINARY-LONG.
       01 SEEN-COUNTS.
          05 SEEN                  BINARY-LONG OCCURS 6 VALUE 0.
       01 FN                       BINARY-LONG.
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
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 6
              IF SEEN(K) = 0 ADD 1 TO N-BAD END-IF
           END-PERFORM
           DISPLAY "UNIFAC derivative rows: " N-ROWS " bad: " N-BAD
           IF N-BAD > 0 OR N-ROWS = 0
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "DERIVATIVES PASSED"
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
           UNSTRING VALUES-LINE DELIMITED BY X"09"
              INTO C-FUNCTION C-CASE C-T C-X C-RESULT C-SCALE C-K
           END-UNSTRING
           ADD 1 TO N-ROWS
           MOVE "Y" TO ROW-OK
           COMPUTE WANT-CASE = FUNCTION NUMVAL(C-CASE)
           MOVE C-T TO TOKEN
           PERFORM PARSE-DECIMAL
           MOVE NUM TO T
           MOVE C-X TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           MOVE PARSED-N TO X-LEN
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > PARSED-N
              MOVE PARSED-VAL(K) TO X(K)
           END-PERFORM
           MOVE C-RESULT TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           MOVE PARSED-N TO EXPECT-N OUT-LEN
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > PARSED-N
              MOVE PARSED-VAL(K) TO EXPECTED(K)
              MOVE 0 TO OUT(K)
           END-PERFORM
           PERFORM SETUP-GROUPS
           MOVE 0 TO FN
           EVALUATE FUNCTION TRIM(C-FUNCTION)
              WHEN "unifac_ln_gamma_dt"
                 MOVE 1 TO FN
                 PERFORM RM-CALL-UNIFAC-DT-WORK-LEN
                 COMPUTE EXPECT-LEN = 7 * G
                 PERFORM CHECK-LENGTH
                 PERFORM RM-CALL-UNIFAC-LN-GAMMA-DT
              WHEN "unifac_excess_enthalpy"
                 MOVE 2 TO FN
                 PERFORM RM-CALL-UNIFAC-DT-WORK-LEN
                 COMPUTE EXPECT-LEN = 7 * G
                 PERFORM CHECK-LENGTH
                 PERFORM RM-CALL-UNIFAC-EXCESS-ENTHALPY
              WHEN "unifac_ln_gamma_dn"
                 MOVE 3 TO FN
                 PERFORM RM-CALL-UNIFAC-DN-WORK-LEN
                 COMPUTE EXPECT-LEN = 6 * G
                 PERFORM CHECK-LENGTH
                 PERFORM RM-CALL-UNIFAC-LN-GAMMA-DN
              WHEN "unifac_dortmund_ln_gamma_dt"
                 MOVE 4 TO FN
                 PERFORM RM-CALL-UNIFAC-DT-WORK-LEN
                 COMPUTE EXPECT-LEN = 7 * G
                 PERFORM CHECK-LENGTH
                 PERFORM RM-CALL-UNIFAC-DORTMUND-LN-GAMMA-DT
              WHEN "unifac_dortmund_excess_enthalpy"
                 MOVE 5 TO FN
                 PERFORM RM-CALL-UNIFAC-DT-WORK-LEN
                 COMPUTE EXPECT-LEN = 7 * G
                 PERFORM CHECK-LENGTH
                 PERFORM RM-CALL-UNIFAC-DORTMUND-EXCESS-ENTHALPY
              WHEN "unifac_dortmund_ln_gamma_dn"
                 MOVE 6 TO FN
                 PERFORM RM-CALL-UNIFAC-DN-WORK-LEN
                 COMPUTE EXPECT-LEN = 6 * G
                 PERFORM CHECK-LENGTH
                 PERFORM RM-CALL-UNIFAC-DORTMUND-LN-GAMMA-DN
              WHEN OTHER
                 MOVE "N" TO ROW-OK
           END-EVALUATE
           IF FN > 0 ADD 1 TO SEEN(FN) END-IF
           IF RC NOT = 0 MOVE "N" TO ROW-OK END-IF
           MOVE C-SCALE TO TOKEN
           PERFORM PARSE-DECIMAL
           MOVE NUM TO SCALE-V
           COMPUTE K-V = FUNCTION NUMVAL(C-K)
           COMPUTE BOUND = K-V * EPS * SCALE-V
           IF RC = 0
              PERFORM VARYING K FROM 1 BY 1 UNTIL K > EXPECT-N
                 MOVE OUT(K) TO GOT
                 IF GOT-BITS = X"0000000000000080"
                    MOVE X"0000000000000000" TO GOT-BITS
                 END-IF
                 COMPUTE DIFF = FUNCTION ABS(GOT - EXPECTED(K))
                 IF DIFF > BOUND
                    MOVE "N" TO ROW-OK
                    DISPLAY "entry " K " got " OUT(K)
                            " want " EXPECTED(K) " bound " BOUND
                 END-IF
              END-PERFORM
           END-IF
           IF ROW-OK NOT = "Y"
              ADD 1 TO N-BAD
              DISPLAY "MISMATCH " FUNCTION TRIM(C-FUNCTION)
                      " case " FUNCTION TRIM(C-CASE) " rc " RC
           END-IF.

       CHECK-LENGTH.
           IF RC NOT = 0 OR WORK-LEN NOT = EXPECT-LEN
              MOVE "N" TO ROW-OK
           END-IF.

       SETUP-GROUPS.
           INITIALIZE RM-UNIFAC
           MOVE "n" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT = 0
              MOVE "N" TO ROW-OK
              EXIT PARAGRAPH
           END-IF
           MOVE FLD-VAL(FOUND-AT, 1) TO RM-UG-N
           MOVE "m" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT = 0
              MOVE "N" TO ROW-OK
              EXIT PARAGRAPH
           END-IF
           MOVE FLD-VAL(FOUND-AT, 1) TO RM-UG-M RM-UP-N
           MOVE "R" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-R(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UG-R-LEN
              SET RM-UG-R TO ADDRESS OF TBL-R(1)
           END-IF
           MOVE "Q" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-Q(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UG-Q-LEN
              SET RM-UG-Q TO ADDRESS OF TBL-Q(1)
           END-IF
           MOVE "nu" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-NU(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UG-NU-LEN
              SET RM-UG-NU TO ADDRESS OF TBL-NU(1)
           END-IF
           MOVE "main" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-MAIN(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UG-MAIN-LEN
              SET RM-UG-MAIN TO ADDRESS OF TBL-MAIN(1)
           END-IF
           MOVE "a" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-A(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UP-A-LEN
              SET RM-UP-A TO ADDRESS OF TBL-A(1)
           END-IF
           MOVE "b" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-B(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UP-B-LEN
              SET RM-UP-B TO ADDRESS OF TBL-B(1)
           END-IF
           MOVE "e" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-E(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UP-E-LEN
              SET RM-UP-E TO ADDRESS OF TBL-E(1)
           END-IF
           MOVE "f" TO WANT-NAME
           PERFORM FIND-FIELD
           IF FOUND-AT > 0
              PERFORM VARYING K FROM 1 BY 1
                 UNTIL K > FLD-COUNT(FOUND-AT)
                 MOVE FLD-VAL(FOUND-AT, K) TO TBL-F(K)
              END-PERFORM
              MOVE FLD-COUNT(FOUND-AT) TO RM-UP-F-LEN
              SET RM-UP-F TO ADDRESS OF TBL-F(1)
           END-IF
           MOVE RM-UG-R-LEN TO G.

       COPY RMDCALL.
