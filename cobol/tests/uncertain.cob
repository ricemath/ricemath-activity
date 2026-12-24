      *> Replays tests/data/uncertain_reference.tsv through the _propagate calls of the
      *> copybook RMUNCERT. Fails when a function in scope has no row, or when a call
      *> cannot be made. Also tests the note: near_limit gives status 0 and a note.
      *> Run from the repository root.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF-FILE ASSIGN TO "tests/data/uncertain_reference.tsv"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REF-FILE.
       01 REF-LINE                 PIC X(8192).
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMDETAIL.
       COPY RMUNCERT.
       01 EOF-FLAG                 PIC X VALUE "N".
       01 C-FUNCTION               PIC X(48).
       01 C-OUTPUT                 PIC X(12).
       01 C-INTS                   PIC X(8192).
       01 C-POINT                  PIC X(8192).
       01 C-VALUE                  PIC X(8192).
       01 C-GRAD                   PIC X(8192).
       01 P-TEXT                   PIC X(8192).
       01 PARSED.
          05 PARSED-N              BINARY-LONG.
          05 PARSED-VAL            COMP-2 OCCURS 16.
       01 TOKEN                    PIC X(120).
       01 POS                      BINARY-LONG.
       01 LIM                      BINARY-LONG.
       01 NUM                      COMP-2.
       01 MANT-TXT                 PIC X(120).
       01 EXP-TXT                  PIC X(60).
       01 EXP-N                    BINARY-LONG.
       01 POW10                    COMP-2.
       01 RU-NAME                  PIC X(48).
       01 RU-IDX                   BINARY-LONG.
       01 RU-N-OUT                 BINARY-LONG.
       01 RU-N-IN                  BINARY-LONG.
       01 RU-K                     BINARY-LONG.
       01 RU-RC                    BINARY-LONG.
       01 RU-SD                    COMP-2.
       01 RU-REAL                  COMP-2 OCCURS 10.
       01 RU-INT                   COMP-2 OCCURS 4.
       01 RU-OV                    COMP-2 OCCURS 2.
       01 RU-OS                    COMP-2 OCCURS 2.
       01 RU-ON                    BINARY-LONG OCCURS 2.
       01 RU-G                     COMP-2 OCCURS 20.
       01 REF-OUT                  BINARY-LONG.
       01 REF-V                    COMP-2.
       01 REF-G                    COMP-2 OCCURS 10.
       01 REF-G-N                  BINARY-LONG.
       01 DIFF                     COMP-2.
       01 LIMIT-V                  COMP-2.
       01 N-ROWS                   BINARY-LONG VALUE 0.
       01 N-OK                     BINARY-LONG VALUE 0.
       01 N-BAD                    BINARY-LONG VALUE 0.
       01 ROW-OK                   PIC X.
       01 SEEN                     BINARY-LONG OCCURS 13 VALUE 0.
       01 NOTE-PTR                 USAGE POINTER.
       PROCEDURE DIVISION.
       MAIN-PARA.
           OPEN INPUT REF-FILE
           PERFORM UNTIL EOF-FLAG = "Y"
              READ REF-FILE
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END PERFORM ROW
              END-READ
           END-PERFORM
           CLOSE REF-FILE
           DISPLAY "uncertain rows checked: " N-ROWS " ok: " N-OK
                   " bad: " N-BAD
           PERFORM VARYING RU-K FROM 1 BY 1 UNTIL RU-K > RMU-N-FUNCTIONS
              IF SEEN(RU-K) = 0
                 DISPLAY "NO UNCERTAIN FORM CALLED FOR "
                         FUNCTION TRIM(RMU-NAME(RU-K))
                 ADD 1 TO N-BAD
              END-IF
           END-PERFORM
           PERFORM NOTE-TEST
           IF N-BAD > 0 OR N-OK = 0
              DISPLAY "UNCERTAIN FAILED"
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "UNCERTAIN PASSED"
           END-IF
           STOP RUN.

       ROW.
           IF REF-LINE(1:1) = "#" OR REF-LINE(1:1) = SPACE
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO C-FUNCTION C-OUTPUT C-INTS C-POINT C-VALUE C-GRAD
           UNSTRING REF-LINE DELIMITED BY X"09"
              INTO C-FUNCTION C-OUTPUT C-INTS C-POINT C-VALUE C-GRAD
           ADD 1 TO N-ROWS
           MOVE "Y" TO ROW-OK
           MOVE C-POINT TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           PERFORM VARYING RU-K FROM 1 BY 1 UNTIL RU-K > PARSED-N
              MOVE PARSED-VAL(RU-K) TO RU-REAL(RU-K)
           END-PERFORM
           MOVE C-INTS TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           PERFORM VARYING RU-K FROM 1 BY 1 UNTIL RU-K > PARSED-N
              MOVE PARSED-VAL(RU-K) TO RU-INT(RU-K)
           END-PERFORM
           MOVE C-VALUE TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           MOVE PARSED-VAL(1) TO REF-V
           MOVE C-GRAD TO P-TEXT
           PERFORM PARSE-LIST-TEXT
           MOVE PARSED-N TO REF-G-N
           PERFORM VARYING RU-K FROM 1 BY 1 UNTIL RU-K > PARSED-N
              MOVE PARSED-VAL(RU-K) TO REF-G(RU-K)
           END-PERFORM
           COMPUTE REF-OUT = FUNCTION NUMVAL(C-OUTPUT)
           MOVE C-FUNCTION TO RU-NAME
           MOVE 0.01 TO RU-SD
           PERFORM RUN-U
           IF RU-IDX = 0
              MOVE "N" TO ROW-OK
           ELSE
              ADD 1 TO SEEN(RU-IDX)
              PERFORM CHECK-ROW
           END-IF
           IF ROW-OK = "Y"
              ADD 1 TO N-OK
           ELSE
              ADD 1 TO N-BAD
              DISPLAY "MISMATCH " FUNCTION TRIM(C-FUNCTION) " output "
                      REF-OUT " rc " RU-RC
           END-IF.

       CHECK-ROW.
           IF RU-RC NOT = 0
              MOVE "N" TO ROW-OK
              EXIT PARAGRAPH
           END-IF
           COMPUTE DIFF = FUNCTION ABS(RU-OV(REF-OUT + 1) - REF-V)
           COMPUTE LIMIT-V = 0.000000001 * FUNCTION ABS(REF-V) + 0.000000000001
           IF DIFF > LIMIT-V
              MOVE "N" TO ROW-OK
           END-IF
           IF RU-OS(REF-OUT + 1) < 0
              MOVE "N" TO ROW-OK
           END-IF
           PERFORM VARYING RU-K FROM 1 BY 1 UNTIL RU-K > REF-G-N
              COMPUTE DIFF = FUNCTION ABS(
                 RU-G(REF-OUT * RU-N-IN + RU-K) - REF-G(RU-K))
              COMPUTE LIMIT-V = 0.000000001 * FUNCTION ABS(REF-G(RU-K)) + 0.000000000001
              IF DIFF > LIMIT-V
                 MOVE "N" TO ROW-OK
              END-IF
           END-PERFORM.

      *> near_limit: x1 = 0.995 with std_dev 0.01 is within 2 std_dev of its limit 1.
      *> The call gives status 0, the full result and a note for input 3.
       NOTE-TEST.
           MOVE "margules_ln_gamma" TO RU-NAME
           MOVE 1.3 TO RU-REAL(1)
           MOVE 0.7 TO RU-REAL(2)
           MOVE 0.995 TO RU-REAL(3)
           MOVE 0.01 TO RU-SD
           PERFORM RUN-U
           IF RU-RC NOT = 0 OR RU-ON(1) NOT = 769
              DISPLAY "NOTE TEST FAILED rc " RU-RC " note " RU-ON(1)
              ADD 1 TO N-BAD
           END-IF
           CALL "rm_activity_note_text" USING BY VALUE RU-ON(1)
              RETURNING NOTE-PTR
           IF NOTE-PTR = NULL
              DISPLAY "NOTE TEXT FAILED"
              ADD 1 TO N-BAD
           END-IF
           MOVE -1 TO RU-SD
           PERFORM RUN-U
           IF FUNCTION MOD(RU-RC, 256) NOT = RMU-BAD-STD-DEV
              DISPLAY "BAD STD_DEV TEST FAILED rc " RU-RC
              ADD 1 TO N-BAD
           END-IF.

       COPY RMUNCALL.

       PARSE-LIST-TEXT.
           MOVE 0 TO PARSED-N
           MOVE FUNCTION LENGTH(FUNCTION TRIM(P-TEXT TRAILING)) TO LIM
           IF P-TEXT(1:1) = SPACE
              EXIT PARAGRAPH
           END-IF
           MOVE 1 TO POS
           PERFORM UNTIL POS > LIM
              MOVE SPACES TO TOKEN
              UNSTRING P-TEXT(1:LIM) DELIMITED BY ","
                 INTO TOKEN WITH POINTER POS
              PERFORM PARSE-DECIMAL
              ADD 1 TO PARSED-N
              MOVE NUM TO PARSED-VAL(PARSED-N)
           END-PERFORM.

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
