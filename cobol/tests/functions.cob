      *> Calls the functions that the fixture replay does not cover and
      *> checks them against the C library itself:
      *>  - every float (f32) function agrees with its double function,
      *>  - gE/(R t) equals sum x(i) ln gamma(i) for each model,
      *>  - the derivative, ionic and unifac functions return status 0,
      *>  - bad input gives a status and the process goes on.
      *> Not called: bubble_pressure and dew_pressure (and _f32). See
      *> cobol/README.md.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMDETAIL.
       COPY RMSTRUCT.
       01 TA64                     COMP-2 OCCURS 4.
       01 TB64                     COMP-2 OCCURS 4.
       01 TAL64                    COMP-2 OCCURS 4.
       01 TR64                     COMP-2 OCCURS 4.
       01 TQ64                     COMP-2 OCCURS 4.
       01 TV64                     COMP-2 OCCURS 2.
       01 TD64                     COMP-2 OCCURS 2.
       01 X64                      COMP-2 OCCURS 2.
       01 W64                      COMP-2 OCCURS 16.
       01 O64                      COMP-2 OCCURS 4.
       01 TA32                     COMP-1 OCCURS 4.
       01 TB32                     COMP-1 OCCURS 4.
       01 TAL32                    COMP-1 OCCURS 4.
       01 TR32                     COMP-1 OCCURS 4.
       01 TQ32                     COMP-1 OCCURS 4.
       01 TV32                     COMP-1 OCCURS 2.
       01 TD32                     COMP-1 OCCURS 2.
       01 X32                      COMP-1 OCCURS 2.
       01 O32                      COMP-1 OCCURS 4.
       01 MAIN-IDX                 BINARY-DOUBLE UNSIGNED OCCURS 2.
       01 NU64                     COMP-2 OCCURS 4.
       01 NU32                     COMP-1 OCCURS 4.
       01 PSI64                    COMP-2 OCCURS 1.
       01 PSI32                    COMP-1 OCCURS 1.
       01 RC                       BINARY-LONG.
       01 RC32                     BINARY-LONG.
       01 T64                      COMP-2 VALUE 300.
       01 T32                      COMP-1 VALUE 300.
       01 N-LEN                    BINARY-DOUBLE UNSIGNED VALUE 2.
       01 W-LEN                    BINARY-DOUBLE UNSIGNED VALUE 16.
       01 O-LEN                    BINARY-DOUBLE UNSIGNED VALUE 2.
       01 A12                      COMP-2 VALUE 0.5.
       01 A21                      COMP-2 VALUE 0.25.
       01 X1                       COMP-2 VALUE 0.3.
       01 B12                      COMP-1 VALUE 0.5.
       01 B21                      COMP-1 VALUE 0.25.
       01 Y1                       COMP-1 VALUE 0.3.
       01 V1                       COMP-2 VALUE 1.0.
       01 V2                       COMP-2 VALUE 2.0.
       01 V3                       COMP-2 VALUE 0.4.
       01 V4                       COMP-2 VALUE 0.2.
       01 V5                       COMP-2 VALUE 0.5.
       01 V6                       COMP-2 VALUE 0.1.
       01 U1                       COMP-1 VALUE 1.0.
       01 U2                       COMP-1 VALUE 2.0.
       01 U3                       COMP-1 VALUE 0.4.
       01 U4                       COMP-1 VALUE 0.2.
       01 U5                       COMP-1 VALUE 0.5.
       01 U6                       COMP-1 VALUE 0.1.
       01 G-WORK-LEN               BINARY-DOUBLE UNSIGNED.
       01 G-N                      BINARY-DOUBLE UNSIGNED VALUE 2.
       01 G-G                      BINARY-DOUBLE UNSIGNED VALUE 2.
       01 SUM-X                    COMP-2.
       01 DIFF                     COMP-2.
       01 REF-V                    COMP-2.
       01 GOT-V                    COMP-2.
       01 TOL                      COMP-2.
       01 LABEL-TXT                PIC X(40).
       01 N-RUN                    BINARY-LONG VALUE 0.
       01 N-BAD                    BINARY-LONG VALUE 0.
       01 KIND                     BINARY-LONG.
       01 NAME-PTR                 POINTER.
       01 NULL-DETAIL              POINTER.
       01 NULL-OUT                 POINTER.
       PROCEDURE DIVISION.
       MAIN-PARA.
           PERFORM SETUP-DATA
           PERFORM TEST-BINARY
           PERFORM TEST-MODELS
           PERFORM TEST-IONIC
           PERFORM TEST-DERIVATIVES
           PERFORM TEST-ERRORS
           DISPLAY "function checks: " N-RUN " bad: " N-BAD
           IF N-BAD > 0
              DISPLAY "FUNCTIONS FAILED"
              MOVE 1 TO RETURN-CODE
           ELSE
              DISPLAY "FUNCTIONS PASSED"
           END-IF
           STOP RUN.

       SETUP-DATA.
           MOVE 0.3 TO X64(1) MOVE 0.7 TO X64(2)
           MOVE 0.3 TO X32(1) MOVE 0.7 TO X32(2)
           MOVE 0 TO TA64(1) TA64(4) TA32(1) TA32(4)
           MOVE -0.3 TO TA64(2) TA32(2)
           MOVE 0.2 TO TA64(3) TA32(3)
           MOVE 0 TO TB64(1) TB64(4) TB32(1) TB32(4)
           MOVE -150 TO TB64(2) TB32(2)
           MOVE -420 TO TB64(3) TB32(3)
           MOVE 0 TO TAL64(1) TAL64(4) TAL32(1) TAL32(4)
           MOVE 0.3 TO TAL64(2) TAL64(3) TAL32(2) TAL32(3)
           MOVE 2.1 TO TR64(1) TR32(1)
           MOVE 0.9 TO TR64(2) TR32(2)
           MOVE 1.9 TO TQ64(1) TQ32(1)
           MOVE 1.4 TO TQ64(2) TQ32(2)
           MOVE 0.0001 TO TV64(1) TV32(1)
           MOVE 0.0002 TO TV64(2) TV32(2)
           MOVE 17000 TO TD64(1) TD32(1)
           MOVE 19000 TO TD64(2) TD32(2)
      *> UNIFAC: 2 components, 2 subgroups of one main group, psi 1x1.
           MOVE 0 TO MAIN-IDX(1) MAIN-IDX(2)
           MOVE 1 TO NU64(1) NU64(4) NU32(1) NU32(4)
           MOVE 0 TO NU64(2) NU64(3) NU32(2) NU32(3)
           MOVE 0 TO PSI64(1) PSI32(1).

      *> Compare GOT-V with REF-V; TOL is the relative bound.
       CHECK-CLOSE.
           ADD 1 TO N-RUN
           COMPUTE DIFF = FUNCTION ABS(GOT-V - REF-V)
           IF DIFF > TOL * (1 + FUNCTION ABS(REF-V))
              ADD 1 TO N-BAD
              DISPLAY "MISMATCH " FUNCTION TRIM(LABEL-TXT) " got "
                      GOT-V " want " REF-V
           END-IF.

       CHECK-STATUS.
           ADD 1 TO N-RUN
           IF RC NOT = 0 OR RC32 NOT = 0
              ADD 1 TO N-BAD
              DISPLAY "STATUS " FUNCTION TRIM(LABEL-TXT) " " RC " "
                      RC32
           END-IF.

       TEST-BINARY.
           MOVE 0.00001 TO TOL
           MOVE "margules_ln_gamma" TO LABEL-TXT
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_margules_ln_gamma_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "margules_gibbs_excess" TO LABEL-TXT
           CALL "rm_activity_margules_gibbs_excess" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(2) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_margules_gibbs_excess_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(2) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(2) TO REF-V MOVE O32(2) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "margules gE = sum x ln gamma" TO LABEL-TXT
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC
           COMPUTE GOT-V = X64(1) * O64(3) + X64(2) * O64(4)
           MOVE O64(2) TO REF-V
           MOVE 0.000000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE "van_laar_ln_gamma" TO LABEL-TXT
           CALL "rm_activity_van_laar_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_van_laar_ln_gamma_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "van_laar_gibbs_excess" TO LABEL-TXT
           CALL "rm_activity_van_laar_gibbs_excess" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(2) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_van_laar_gibbs_excess_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(2) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(2) TO REF-V MOVE O32(2) TO GOT-V
           PERFORM CHECK-CLOSE.

      *> Wilson, NRTL, UNIQUAC, regular, Flory-Huggins, UNIFAC.
       TEST-MODELS.
           PERFORM SET-STRUCTS-64
           MOVE 0.00001 TO TOL
           MOVE "wilson_ln_gamma" TO LABEL-TXT
           CALL "rm_activity_wilson_ln_gamma" USING
              BY REFERENCE RM-INTERACTION BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           MOVE O64(1) TO REF-V MOVE O64(2) TO SUM-X
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_wilson_ln_gamma_f32" USING
              BY REFERENCE RM-INTERACTION BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           PERFORM SET-STRUCTS-64
           MOVE "wilson gE = sum x ln gamma" TO LABEL-TXT
           CALL "rm_activity_wilson_gibbs_excess" USING
              BY REFERENCE RM-INTERACTION BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_wilson_ln_gamma" USING
              BY REFERENCE RM-INTERACTION BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           PERFORM MODEL-NRTL
           PERFORM MODEL-UNIQUAC
           PERFORM MODEL-REGULAR
           PERFORM MODEL-UNIFAC.

       MODEL-NRTL.
           MOVE "nrtl" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           CALL "rm_activity_nrtl_ln_gamma" USING
              BY REFERENCE RM-NRTL BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_nrtl_gibbs_excess" USING
              BY REFERENCE RM-NRTL BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE O64(1) TO REF-V
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_nrtl_ln_gamma_f32" USING
              BY REFERENCE RM-NRTL BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           CALL "rm_activity_nrtl_gibbs_excess_f32" USING
              BY REFERENCE RM-NRTL BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(3) BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE O64(3) TO REF-V MOVE O32(3) TO GOT-V
           PERFORM CHECK-CLOSE.

       MODEL-UNIQUAC.
           MOVE "uniquac" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           CALL "rm_activity_uniquac_ln_gamma" USING
              BY REFERENCE RM-UNIQUAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_uniquac_gibbs_excess" USING
              BY REFERENCE RM-UNIQUAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE O64(1) TO REF-V
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_uniquac_ln_gamma_f32" USING
              BY REFERENCE RM-UNIQUAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           CALL "rm_activity_uniquac_gibbs_excess_f32" USING
              BY REFERENCE RM-UNIQUAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(3) BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE O64(3) TO REF-V MOVE O32(3) TO GOT-V
           PERFORM CHECK-CLOSE.

       MODEL-REGULAR.
           MOVE "regular" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           CALL "rm_activity_regular_ln_gamma" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_regular_gibbs_excess" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE "regular_flory_huggins" TO LABEL-TXT
           CALL "rm_activity_regular_flory_huggins_ln_gamma" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_regular_flory_huggins_gibbs_excess" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE O64(1) TO REF-V
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_regular_flory_huggins_ln_gamma_f32" USING
              BY REFERENCE RM-REGULAR BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           CALL "rm_activity_regular_flory_huggins_gibbs_excess_f32"
              USING BY REFERENCE RM-REGULAR BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(3) BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           CALL "rm_activity_regular_ln_gamma_f32" USING
              BY REFERENCE RM-REGULAR BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_regular_gibbs_excess_f32" USING
              BY REFERENCE RM-REGULAR BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS.

       MODEL-UNIFAC.
           MOVE "unifac" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           CALL "rm_activity_unifac_work_len" USING
              BY VALUE G-N BY VALUE G-G BY REFERENCE G-WORK-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           MOVE 0 TO RC32
           PERFORM CHECK-STATUS
           CALL "rm_activity_unifac_ln_gamma" USING
              BY REFERENCE RM-UNIFAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_unifac_gibbs_excess" USING
              BY REFERENCE RM-UNIFAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE "unifac_dortmund" TO LABEL-TXT
           CALL "rm_activity_unifac_dortmund_ln_gamma" USING
              BY REFERENCE RM-UNIFAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_unifac_dortmund_gibbs_excess" USING
              BY REFERENCE RM-UNIFAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O64(3) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(3) TO REF-V
           COMPUTE GOT-V = X64(1) * O64(1) + X64(2) * O64(2)
           MOVE 0.000000000001 TO TOL
           PERFORM CHECK-CLOSE
           MOVE 0.00001 TO TOL
           MOVE O64(1) TO REF-V
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_unifac_ln_gamma_f32" USING
              BY REFERENCE RM-UNIFAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           CALL "rm_activity_unifac_gibbs_excess_f32" USING
              BY REFERENCE RM-UNIFAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O32(3) BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL "rm_activity_unifac_dortmund_ln_gamma_f32" USING
              BY REFERENCE RM-UNIFAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           CALL "rm_activity_unifac_dortmund_gibbs_excess_f32" USING
              BY REFERENCE RM-UNIFAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE G-WORK-LEN
              BY REFERENCE O32(3) BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM CHECK-STATUS.

       TEST-IONIC.
           MOVE 0.00001 TO TOL
           MOVE "dhll" TO LABEL-TXT
           CALL "rm_activity_dhll_ln_gamma" USING
              BY VALUE V1 BY VALUE V1 BY VALUE V1 BY VALUE V6
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_dhll_ln_gamma_f32" USING
              BY VALUE U1 BY VALUE U1 BY VALUE U1 BY VALUE U6
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "edh" TO LABEL-TXT
           CALL "rm_activity_edh_ln_gamma" USING
              BY VALUE V1 BY VALUE V2 BY VALUE V1 BY VALUE V1
              BY VALUE V6 BY REFERENCE O64(1) BY REFERENCE RM-DETAIL
              RETURNING RC
           CALL "rm_activity_edh_ln_gamma_f32" USING
              BY VALUE U1 BY VALUE U2 BY VALUE U1 BY VALUE U1
              BY VALUE U6 BY REFERENCE O32(1) BY REFERENCE RM-DETAIL
              RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "davies" TO LABEL-TXT
           CALL "rm_activity_davies_ln_gamma" USING
              BY VALUE V1 BY VALUE V1 BY VALUE V1 BY VALUE V6
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_davies_ln_gamma_f32" USING
              BY VALUE U1 BY VALUE U1 BY VALUE U1 BY VALUE U6
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "pitzer_ln_gamma" TO LABEL-TXT
           CALL "rm_activity_pitzer_ln_gamma" USING
              BY VALUE V4 BY VALUE V6 BY VALUE V4 BY VALUE V6
              BY VALUE V2 BY VALUE V1 BY VALUE V1 BY VALUE V1
              BY VALUE V1 BY VALUE V5
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_pitzer_ln_gamma_f32" USING
              BY VALUE U4 BY VALUE U6 BY VALUE U4 BY VALUE U6
              BY VALUE U2 BY VALUE U1 BY VALUE U1 BY VALUE U1
              BY VALUE U1 BY VALUE U5
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "pitzer_osmotic_coefficient" TO LABEL-TXT
           CALL "rm_activity_pitzer_osmotic_coefficient" USING
              BY VALUE V4 BY VALUE V6 BY VALUE V4 BY VALUE V6
              BY VALUE V2 BY VALUE V1 BY VALUE V1 BY VALUE V1
              BY VALUE V1 BY VALUE V5
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_pitzer_osmotic_coefficient_f32" USING
              BY VALUE U4 BY VALUE U6 BY VALUE U4 BY VALUE U6
              BY VALUE U2 BY VALUE U1 BY VALUE U1 BY VALUE U1
              BY VALUE U1 BY VALUE U5
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE.

      *> Derivative and stability functions: compare f32 with f64.
       TEST-DERIVATIVES.
           MOVE 0.00001 TO TOL
           MOVE "margules_ln_gamma_dx" TO LABEL-TXT
           CALL "rm_activity_margules_ln_gamma_dx" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_margules_ln_gamma_dx_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "margules_stability" TO LABEL-TXT
           CALL "rm_activity_margules_stability" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_margules_stability_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "van_laar_ln_gamma_dx" TO LABEL-TXT
           CALL "rm_activity_van_laar_ln_gamma_dx" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_van_laar_ln_gamma_dx_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "van_laar_stability" TO LABEL-TXT
           CALL "rm_activity_van_laar_stability" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_van_laar_stability_f32" USING
              BY VALUE B12 BY VALUE B21 BY VALUE Y1
              BY REFERENCE O32(1) BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "nrtl_ln_gamma_dn" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           MOVE 4 TO O-LEN
           CALL "rm_activity_nrtl_ln_gamma_dn" USING
              BY REFERENCE RM-NRTL BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_nrtl_ln_gamma_dn_f32" USING
              BY REFERENCE RM-NRTL BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "uniquac_ln_gamma_dn" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           CALL "rm_activity_uniquac_ln_gamma_dn" USING
              BY REFERENCE RM-UNIQUAC BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_uniquac_ln_gamma_dn_f32" USING
              BY REFERENCE RM-UNIQUAC BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE W64(1) BY VALUE W-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           MOVE O64(1) TO REF-V MOVE O32(1) TO GOT-V
           PERFORM CHECK-CLOSE
           MOVE "regular_ln_gamma_dn" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           CALL "rm_activity_regular_ln_gamma_dn" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_regular_flory_huggins_ln_gamma_dn" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS
           PERFORM SET-STRUCTS-32
           CALL "rm_activity_regular_ln_gamma_dn_f32" USING
              BY REFERENCE RM-REGULAR BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_regular_flory_huggins_ln_gamma_dn_f32"
              USING BY REFERENCE RM-REGULAR BY VALUE T32
              BY REFERENCE X32(1) BY VALUE N-LEN
              BY REFERENCE O32(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC32
           PERFORM CHECK-STATUS.

      *> Bad input: the call returns a status and the process goes on.
       TEST-ERRORS.
           MOVE "bad x1 (NaN-free range check)" TO LABEL-TXT
           MOVE 2.0 TO X1
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_error_kind" USING BY VALUE RC
              RETURNING KIND
           ADD 1 TO N-RUN
           IF RC = 0 OR KIND NOT = RM-INVALID-INPUT
              ADD 1 TO N-BAD
              DISPLAY "no status for x1 = 2: " RC
           END-IF
           MOVE "null out pointer" TO LABEL-TXT
           SET NULL-OUT TO NULL
           MOVE 0.3 TO X1
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY VALUE NULL-OUT BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_error_kind" USING BY VALUE RC
              RETURNING KIND
           ADD 1 TO N-RUN
           IF KIND NOT = RM-NULL-POINTER
              ADD 1 TO N-BAD
              DISPLAY "no null-pointer status: " RC
           END-IF
           MOVE "null detail is allowed" TO LABEL-TXT
           SET NULL-DETAIL TO NULL
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE O64(1) BY VALUE NULL-DETAIL RETURNING RC
           MOVE 0 TO RC32
           PERFORM CHECK-STATUS
           MOVE "version and kind name" TO LABEL-TXT
           CALL "rm_activity_version" RETURNING NAME-PTR
           CALL "rm_activity_error_kind_name" USING
              BY VALUE RM-NO-VALUE RETURNING NAME-PTR
           ADD 1 TO N-RUN
           IF NAME-PTR = NULL
              ADD 1 TO N-BAD
              DISPLAY "no kind name"
           END-IF
           MOVE "short out slice" TO LABEL-TXT
           PERFORM SET-STRUCTS-64
           MOVE 1 TO O-LEN
           CALL "rm_activity_regular_ln_gamma" USING
              BY REFERENCE RM-REGULAR BY VALUE T64
              BY REFERENCE X64(1) BY VALUE N-LEN
              BY REFERENCE O64(1) BY VALUE O-LEN
              BY REFERENCE RM-DETAIL RETURNING RC
           CALL "rm_activity_error_kind" USING BY VALUE RC
              RETURNING KIND
           ADD 1 TO N-RUN
           IF KIND NOT = RM-INVALID-INPUT
              ADD 1 TO N-BAD
              DISPLAY "short out gave: " RC
           END-IF
           MOVE 2 TO O-LEN.

       SET-STRUCTS-64.
           MOVE 2 TO RM-I-N RM-NT-N RM-UT-N
           MOVE 4 TO RM-I-A-LEN RM-I-B-LEN RM-NT-A-LEN RM-NT-B-LEN
                     RM-NRTL-ALPHA-LEN RM-UT-A-LEN RM-UT-B-LEN
           MOVE 0 TO RM-I-E-LEN RM-I-F-LEN RM-NT-E-LEN RM-NT-F-LEN
                     RM-UT-E-LEN RM-UT-F-LEN
           MOVE 2 TO RM-UQ-R-LEN RM-UQ-Q-LEN RM-RG-V-LEN
                     RM-RG-DELTA-LEN
           SET RM-I-A RM-NT-A RM-UT-A TO ADDRESS OF TA64(1)
           SET RM-I-B RM-NT-B RM-UT-B TO ADDRESS OF TB64(1)
           SET RM-I-E RM-I-F RM-NT-E RM-NT-F RM-UT-E RM-UT-F TO NULL
           SET RM-NRTL-ALPHA TO ADDRESS OF TAL64(1)
           SET RM-UQ-R TO ADDRESS OF TR64(1)
           SET RM-UQ-Q TO ADDRESS OF TQ64(1)
           SET RM-RG-V TO ADDRESS OF TV64(1)
           SET RM-RG-DELTA TO ADDRESS OF TD64(1)
           PERFORM SET-UNIFAC-64.

       SET-STRUCTS-32.
           PERFORM SET-STRUCTS-64
           SET RM-I-A RM-NT-A RM-UT-A TO ADDRESS OF TA32(1)
           SET RM-I-B RM-NT-B RM-UT-B TO ADDRESS OF TB32(1)
           SET RM-NRTL-ALPHA TO ADDRESS OF TAL32(1)
           SET RM-UQ-R TO ADDRESS OF TR32(1)
           SET RM-UQ-Q TO ADDRESS OF TQ32(1)
           SET RM-RG-V TO ADDRESS OF TV32(1)
           SET RM-RG-DELTA TO ADDRESS OF TD32(1)
           SET RM-UG-R TO ADDRESS OF TR32(1)
           SET RM-UG-Q TO ADDRESS OF TQ32(1)
           SET RM-UG-NU TO ADDRESS OF NU32(1)
           SET RM-UP-A TO ADDRESS OF PSI32(1).

       SET-UNIFAC-64.
           MOVE 2 TO RM-UG-N RM-UG-R-LEN RM-UG-Q-LEN RM-UG-MAIN-LEN
           MOVE 1 TO RM-UG-M RM-UP-N RM-UP-A-LEN
           MOVE 4 TO RM-UG-NU-LEN
           MOVE 0 TO RM-UP-B-LEN RM-UP-E-LEN RM-UP-F-LEN
           SET RM-UG-R TO ADDRESS OF TR64(1)
           SET RM-UG-Q TO ADDRESS OF TQ64(1)
           SET RM-UG-MAIN TO ADDRESS OF MAIN-IDX(1)
           SET RM-UG-NU TO ADDRESS OF NU64(1)
           SET RM-UP-A TO ADDRESS OF PSI64(1)
           SET RM-UP-B RM-UP-E RM-UP-F TO NULL.
