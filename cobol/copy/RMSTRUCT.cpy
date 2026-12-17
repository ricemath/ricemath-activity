      *> Structs of ricemath_activity.h for double (f64). size_t is
      *> BINARY-DOUBLE UNSIGNED, a pointer is POINTER. Fill a pointer with
      *> SET RM-xxx TO ADDRESS OF table. Pass a struct BY REFERENCE.
      *> For float (f32) change each COMP-2 table you point to into COMP-1.
       01 RM-INTERACTION.
          05 RM-I-N                BINARY-DOUBLE UNSIGNED.
          05 RM-I-A                POINTER.
          05 RM-I-A-LEN            BINARY-DOUBLE UNSIGNED.
          05 RM-I-B                POINTER.
          05 RM-I-B-LEN            BINARY-DOUBLE UNSIGNED.
          05 RM-I-E                POINTER.
          05 RM-I-E-LEN            BINARY-DOUBLE UNSIGNED.
          05 RM-I-F                POINTER.
          05 RM-I-F-LEN            BINARY-DOUBLE UNSIGNED.
       01 RM-NRTL.
          05 RM-NRTL-TAU.
             10 RM-NT-N            BINARY-DOUBLE UNSIGNED.
             10 RM-NT-A            POINTER.
             10 RM-NT-A-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-NT-B            POINTER.
             10 RM-NT-B-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-NT-E            POINTER.
             10 RM-NT-E-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-NT-F            POINTER.
             10 RM-NT-F-LEN        BINARY-DOUBLE UNSIGNED.
          05 RM-NRTL-ALPHA         POINTER.
          05 RM-NRTL-ALPHA-LEN     BINARY-DOUBLE UNSIGNED.
       01 RM-UNIQUAC.
          05 RM-UQ-TAU.
             10 RM-UT-N            BINARY-DOUBLE UNSIGNED.
             10 RM-UT-A            POINTER.
             10 RM-UT-A-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UT-B            POINTER.
             10 RM-UT-B-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UT-E            POINTER.
             10 RM-UT-E-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UT-F            POINTER.
             10 RM-UT-F-LEN        BINARY-DOUBLE UNSIGNED.
          05 RM-UQ-R               POINTER.
          05 RM-UQ-R-LEN           BINARY-DOUBLE UNSIGNED.
          05 RM-UQ-Q               POINTER.
          05 RM-UQ-Q-LEN           BINARY-DOUBLE UNSIGNED.
       01 RM-REGULAR.
          05 RM-RG-V               POINTER.
          05 RM-RG-V-LEN           BINARY-DOUBLE UNSIGNED.
          05 RM-RG-DELTA           POINTER.
          05 RM-RG-DELTA-LEN       BINARY-DOUBLE UNSIGNED.
       01 RM-UNIFAC.
          05 RM-UF-GROUPS.
             10 RM-UG-N            BINARY-DOUBLE UNSIGNED.
             10 RM-UG-M            BINARY-DOUBLE UNSIGNED.
             10 RM-UG-R            POINTER.
             10 RM-UG-R-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UG-Q            POINTER.
             10 RM-UG-Q-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UG-MAIN         POINTER.
             10 RM-UG-MAIN-LEN     BINARY-DOUBLE UNSIGNED.
             10 RM-UG-NU           POINTER.
             10 RM-UG-NU-LEN       BINARY-DOUBLE UNSIGNED.
          05 RM-UF-PSI.
             10 RM-UP-N            BINARY-DOUBLE UNSIGNED.
             10 RM-UP-A            POINTER.
             10 RM-UP-A-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UP-B            POINTER.
             10 RM-UP-B-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UP-E            POINTER.
             10 RM-UP-E-LEN        BINARY-DOUBLE UNSIGNED.
             10 RM-UP-F            POINTER.
             10 RM-UP-F-LEN        BINARY-DOUBLE UNSIGNED.
