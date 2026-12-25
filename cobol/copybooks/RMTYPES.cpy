      * Structs of capi/include/ricemath_fluidnetwork.h, double precision.
      * size_t is BINARY-DOUBLE UNSIGNED (8 bytes), int32_t is
      * BINARY-LONG, uint32_t is BINARY-LONG UNSIGNED, double is COMP-2.
      * Each 01 is one struct. Padding is written as FILLER.
      * RmFluidnetworkErrorDetail
       01 RM-DETAIL.
          05 RM-DETAIL-CODE            BINARY-LONG.
          05 RM-DETAIL-SET             BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED        BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND           BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX           BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE  COMP-2.
          05 RM-DETAIL-FOUND-VALUE     COMP-2.
          05 RM-DETAIL-FIELD           PIC X(32).
          05 RM-DETAIL-REASON          PIC X(128).
      * RmJunction
       01 RM-JUNCTION.
          05 RM-JUNCTION-ELEVATION     COMP-2.
          05 RM-JUNCTION-DEMAND        COMP-2.
      * RmFixedHead
       01 RM-FIXED-HEAD.
          05 RM-FIXED-HEAD-HEAD        COMP-2.
      * RmTank
       01 RM-TANK.
          05 RM-TANK-ELEVATION         COMP-2.
          05 RM-TANK-INIT-LEVEL        COMP-2.
          05 RM-TANK-MIN-LEVEL         COMP-2.
          05 RM-TANK-MAX-LEVEL         COMP-2.
          05 RM-TANK-DIAMETER          COMP-2.
      * RmPipe
       01 RM-PIPE.
          05 RM-PIPE-START             BINARY-DOUBLE UNSIGNED.
          05 RM-PIPE-END               BINARY-DOUBLE UNSIGNED.
          05 RM-PIPE-LENGTH            COMP-2.
          05 RM-PIPE-DIAMETER          COMP-2.
          05 RM-PIPE-ROUGHNESS         COMP-2.
          05 RM-PIPE-MINOR-LOSS        COMP-2.
          05 RM-PIPE-OPEN              BINARY-LONG.
          05 FILLER                    PIC X(4).
      * RmOptions
       01 RM-OPTIONS.
          05 RM-OPTIONS-TOLERANCE      COMP-2.
          05 RM-OPTIONS-MAX-ITERATIONS BINARY-DOUBLE UNSIGNED.
      * RmStats
       01 RM-STATS.
          05 RM-STATS-ITERATIONS       BINARY-DOUBLE UNSIGNED.
          05 RM-STATS-CHANGE           COMP-2.
      * RmInpCounts
       01 RM-INP-COUNTS.
          05 RM-INP-COUNTS-JUNCTIONS   BINARY-DOUBLE UNSIGNED.
          05 RM-INP-COUNTS-RESERVOIRS  BINARY-DOUBLE UNSIGNED.
          05 RM-INP-COUNTS-TANKS       BINARY-DOUBLE UNSIGNED.
          05 RM-INP-COUNTS-PIPES       BINARY-DOUBLE UNSIGNED.
      * RmInpOptions
       01 RM-INP-OPTIONS.
          05 RM-INP-OPTIONS-UNITS      BINARY-LONG.
          05 RM-INP-OPTIONS-HEADLOSS   BINARY-LONG.
      * RmLaw
       01 RM-LAW.
          05 RM-LAW-KIND               BINARY-LONG.
          05 FILLER                    PIC X(4).
          05 RM-LAW-VISCOSITY          COMP-2.
      * RmText
       01 RM-TEXT.
          05 RM-TEXT-DATA              BINARY-DOUBLE UNSIGNED.
          05 RM-TEXT-LEN               BINARY-DOUBLE UNSIGNED.
      * RmInpPump
       01 RM-INP-PUMP.
          05 RM-INP-PUMP-FOUND         BINARY-LONG.
          05 FILLER                    PIC X(4).
          05 RM-INP-PUMP-ID-DATA       BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-ID-LEN        BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-NODE1-DATA    BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-NODE1-LEN     BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-NODE2-DATA    BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-NODE2-LEN     BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-CURVE-DATA    BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-CURVE-LEN     BINARY-DOUBLE UNSIGNED.
          05 RM-INP-PUMP-HAS-POWER     BINARY-LONG.
          05 FILLER                    PIC X(4).
          05 RM-INP-PUMP-POWER         COMP-2.
          05 RM-INP-PUMP-SPEED         COMP-2.
      * RmInpValve
       01 RM-INP-VALVE.
          05 RM-INP-VALVE-FOUND        BINARY-LONG.
          05 FILLER                    PIC X(4).
          05 RM-INP-VALVE-ID-DATA      BINARY-DOUBLE UNSIGNED.
          05 RM-INP-VALVE-ID-LEN       BINARY-DOUBLE UNSIGNED.
          05 RM-INP-VALVE-NODE1-DATA   BINARY-DOUBLE UNSIGNED.
          05 RM-INP-VALVE-NODE1-LEN    BINARY-DOUBLE UNSIGNED.
          05 RM-INP-VALVE-NODE2-DATA   BINARY-DOUBLE UNSIGNED.
          05 RM-INP-VALVE-NODE2-LEN    BINARY-DOUBLE UNSIGNED.
          05 RM-INP-VALVE-DIAMETER     COMP-2.
          05 RM-INP-VALVE-KIND         BINARY-LONG.
          05 FILLER                    PIC X(4).
          05 RM-INP-VALVE-SETTING      COMP-2.
          05 RM-INP-VALVE-MINOR-LOSS   COMP-2.
