      * Replays tests/fixtures/values.tsv through the C library from COBOL.
      * RICEMATH_FLUIDNETWORK_ROOT names the repository (default ".").
      * Rows with inf or nan in the arguments are counted and skipped,
      * because COBOL has no literal for them.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURE.
       01 FIXTURE-LINE PIC X(30000).
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMTYPES.
       01 WS-ROOT        PIC X(500) VALUE ".".
       01 WS-PATH        PIC X(600).
       01 WS-TAB         PIC X VALUE X"09".
       01 WS-EOF         PIC X VALUE "N".
       01 F-NAME         PIC X(40).
       01 F-ARGS         PIC X(30000).
       01 F-ERR          PIC X(60).
       01 F-O            PIC X(40).
       01 F-SCALE        PIC X(40).
       01 ARG-TEXT       PIC X(40) OCCURS 40 TIMES.
       01 A              COMP-2 OCCURS 40 TIMES.
       01 NARGS          BINARY-LONG.
       01 I              BINARY-LONG.
       01 ENTRY-INDEX    BINARY-LONG.
       01 WS-RC          BINARY-LONG.
       01 WS-KIND        BINARY-LONG.
       01 WANT-KIND      BINARY-LONG.
       01 OUT2.
          05 OUT2-V      COMP-2 OCCURS 2 TIMES.
       01 OUT3.
          05 OUT3-V      COMP-2 OCCURS 3 TIMES.
       01 POINTS.
          05 POINTS-V    COMP-2 OCCURS 6 TIMES.
       01 CURVE.
          05 CURVE-V     COMP-2 OCCURS 3 TIMES.
       01 FACTORS.
          05 FACTORS-V   COMP-2 OCCURS 40 TIMES.
       01 OUT1           COMP-2.
       01 WS-UNITS       BINARY-LONG.
       01 WS-N           BINARY-DOUBLE UNSIGNED.
       01 GOT            COMP-2.
       01 WANT           COMP-2.
       01 SCALE-V        COMP-2.
       01 DIFF           COMP-2.
       01 TOL-V          COMP-2.
       01 ROWS-OK        BINARY-LONG VALUE 0.
       01 ROWS-ERR       BINARY-LONG VALUE 0.
       01 ROWS-SKIP      BINARY-LONG VALUE 0.
       01 FAULTS         BINARY-LONG VALUE 0.
       01 SKIP-FLAG      BINARY-LONG.
       01 COVERED        BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-ROOT FROM ENVIRONMENT "RICEMATH_FLUIDNETWORK_ROOT"
               ON EXCEPTION MOVE "." TO WS-ROOT
           END-ACCEPT
           STRING FUNCTION TRIM(WS-ROOT) "/tests/fixtures/values.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           OPEN INPUT FIXTURE
           PERFORM UNTIL WS-EOF = "Y"
               READ FIXTURE
                   AT END MOVE "Y" TO WS-EOF
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE FIXTURE
           DISPLAY "rows compared: " ROWS-OK " error rows: " ROWS-ERR
               " skipped: " ROWS-SKIP " faults: " FAULTS
           IF FAULTS > 0 OR ROWS-OK < 100 OR ROWS-ERR < 10
               DISPLAY "REPLAY FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "REPLAY OK"
           END-IF
           STOP RUN.

       ONE-LINE.
           IF FIXTURE-LINE(1:1) = "#" OR FIXTURE-LINE(1:8) = "function"
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-NAME F-ARGS F-ERR F-O F-SCALE
           UNSTRING FIXTURE-LINE DELIMITED BY WS-TAB
               INTO F-NAME F-ARGS F-ERR F-O F-SCALE
           MOVE 0 TO SKIP-FLAG
           INSPECT F-ARGS TALLYING SKIP-FLAG FOR ALL "inf"
           INSPECT F-ARGS TALLYING SKIP-FLAG FOR ALL "nan"
           IF SKIP-FLAG > 0
               ADD 1 TO ROWS-SKIP
               EXIT PARAGRAPH
           END-IF
           PERFORM SPLIT-ARGS
           MOVE 1 TO COVERED
           MOVE 0 TO WS-RC
           MOVE 0 TO OUT1
           MOVE 0 TO OUT2-V(1) OUT2-V(2)
           PERFORM CALL-FUNCTION
           IF COVERED = 0
               EXIT PARAGRAPH
           END-IF
           PERFORM CHECK-RESULT
           .

       SPLIT-ARGS.
           MOVE 0 TO NARGS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 40
               MOVE SPACES TO ARG-TEXT(I)
               MOVE 0 TO A(I)
           END-PERFORM
           UNSTRING F-ARGS DELIMITED BY "," OR SPACE
               INTO ARG-TEXT(1) ARG-TEXT(2) ARG-TEXT(3) ARG-TEXT(4)
                    ARG-TEXT(5) ARG-TEXT(6) ARG-TEXT(7) ARG-TEXT(8)
                    ARG-TEXT(9) ARG-TEXT(10) ARG-TEXT(11) ARG-TEXT(12)
                    ARG-TEXT(13) ARG-TEXT(14) ARG-TEXT(15)
                    ARG-TEXT(16) ARG-TEXT(17) ARG-TEXT(18)
                    ARG-TEXT(19) ARG-TEXT(20)
               TALLYING IN NARGS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NARGS OR I > 20
               COMPUTE A(I) = FUNCTION NUMVAL-F(ARG-TEXT(I))
           END-PERFORM
           .

       CALL-FUNCTION.
           EVALUATE FUNCTION TRIM(F-NAME)
           WHEN "reynolds"
               CALL "rm_fluidnetwork_reynolds" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "darcy_friction_factor"
               CALL "rm_fluidnetwork_darcy_friction_factor" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "hazen_williams_resistance"
               CALL "rm_fluidnetwork_hazen_williams_resistance" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "hazen_williams_loss"
               CALL "rm_fluidnetwork_hazen_williams_loss" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY VALUE A(5)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "darcy_weisbach_loss"
               CALL "rm_fluidnetwork_darcy_weisbach_loss" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "manning_loss"
               CALL "rm_fluidnetwork_manning_loss" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY VALUE A(5)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "minor_loss"
               CALL "rm_fluidnetwork_minor_loss" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "emitter_flow"
               CALL "rm_fluidnetwork_emitter_flow" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "pressure_demand"
               CALL "rm_fluidnetwork_pressure_demand" USING
                   BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
                   BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "pump_curve_one_point"
               CALL "rm_fluidnetwork_pump_curve_one_point" USING
                   BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE OUT3 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               COMPUTE ENTRY-INDEX = A(1) + 1
               MOVE OUT3-V(ENTRY-INDEX) TO GOT
           WHEN "pump_curve_three_points"
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 6
                   MOVE A(I + 1) TO POINTS-V(I)
               END-PERFORM
               CALL "rm_fluidnetwork_pump_curve_three_points" USING
                   BY REFERENCE POINTS BY REFERENCE OUT3
                   BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               COMPUTE ENTRY-INDEX = A(1) + 1
               MOVE OUT3-V(ENTRY-INDEX) TO GOT
           WHEN "pump_gain"
               MOVE A(2) TO CURVE-V(1)
               MOVE A(3) TO CURVE-V(2)
               MOVE A(4) TO CURVE-V(3)
               CALL "rm_fluidnetwork_pump_gain" USING
                   BY REFERENCE CURVE BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE OUT2 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               PERFORM PICK-ENTRY
           WHEN "tank_area"
               PERFORM LOAD-TANK
               CALL "rm_fluidnetwork_tank_area" USING
                   BY REFERENCE RM-TANK
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "tank_volume"
               PERFORM LOAD-TANK
               CALL "rm_fluidnetwork_tank_volume" USING
                   BY REFERENCE RM-TANK BY VALUE A(6)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "tank_step"
               PERFORM LOAD-TANK
               CALL "rm_fluidnetwork_tank_step" USING
                   BY REFERENCE RM-TANK BY VALUE A(6) BY VALUE A(7)
                   BY VALUE A(8)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "pattern_factor"
               COMPUTE WS-N = A(1)
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > WS-N
                   MOVE A(I + 1) TO FACTORS-V(I)
               END-PERFORM
               COMPUTE I = WS-N + 2
               CALL "rm_fluidnetwork_pattern_factor" USING
                   BY REFERENCE FACTORS BY VALUE WS-N
                   BY VALUE A(I) BY VALUE A(I + 1)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "flow_unit_factor"
               COMPUTE WS-UNITS = A(1)
               CALL "rm_fluidnetwork_flow_unit_factor" USING
                   BY VALUE WS-UNITS
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN OTHER
               MOVE 0 TO COVERED
           END-EVALUATE
           .

       PICK-ENTRY.
           COMPUTE ENTRY-INDEX = A(1) + 1
           MOVE OUT2-V(ENTRY-INDEX) TO GOT
           .

       LOAD-TANK.
           MOVE A(1) TO RM-TANK-ELEVATION
           MOVE A(2) TO RM-TANK-INIT-LEVEL
           MOVE A(3) TO RM-TANK-MIN-LEVEL
           MOVE A(4) TO RM-TANK-MAX-LEVEL
           MOVE A(5) TO RM-TANK-DIAMETER
           .

       CHECK-RESULT.
           MOVE FUNCTION MOD(WS-RC, 256) TO WS-KIND
           IF F-ERR(1:1) NOT = "-"
               ADD 1 TO ROWS-ERR
               EVALUATE TRUE
               WHEN F-ERR(1:12) = "InvalidInput"
                   MOVE RM-FLUIDNETWORK-INVALID-INPUT TO WANT-KIND
               WHEN F-ERR(1:8) = "Singular"
                   MOVE RM-FLUIDNETWORK-SINGULAR TO WANT-KIND
               WHEN F-ERR(1:7) = "NoValue"
                   MOVE RM-FLUIDNETWORK-NO-VALUE TO WANT-KIND
               WHEN OTHER
                   MOVE RM-FLUIDNETWORK-PARSE TO WANT-KIND
               END-EVALUATE
               IF WS-KIND NOT = WANT-KIND
                   ADD 1 TO FAULTS
                   DISPLAY "FAULT status " WS-RC " for "
                       FUNCTION TRIM(F-NAME) " " FUNCTION TRIM(F-ERR)
               END-IF
               EXIT PARAGRAPH
           END-IF
           IF WS-RC NOT = 0
               ADD 1 TO FAULTS
               DISPLAY "FAULT status " WS-RC " for "
                   FUNCTION TRIM(F-NAME) " " FUNCTION TRIM(F-ARGS)
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO ROWS-OK
           COMPUTE WANT = FUNCTION NUMVAL-F(F-O)
           COMPUTE SCALE-V = FUNCTION NUMVAL-F(F-SCALE)
           COMPUTE DIFF = GOT - WANT
           IF DIFF < 0
               COMPUTE DIFF = 0 - DIFF
           END-IF
           COMPUTE TOL-V = 0.000000001 * SCALE-V + 0.000000000001
           IF SCALE-V < 0
               COMPUTE TOL-V = 0.000000000001 - 0.000000001 * SCALE-V
           END-IF
           IF DIFF > TOL-V
               ADD 1 TO FAULTS
               DISPLAY "FAULT value " FUNCTION TRIM(F-NAME) " got "
                   GOT " want " WANT
           END-IF
           .
