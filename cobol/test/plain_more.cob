      * Calls the plain C functions that replay.cob does not cover.
      * Part 1 replays tests/data/tank_curve.tsv and tests/data/tank_time.tsv.
      * Part 2 checks each other function against a value that the
      * program computes itself from the inputs, and gives one invalid
      * input to each. RICEMATH_FLUIDNETWORK_ROOT names the repository.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLAINMORE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURE.
       01 FIXTURE-LINE PIC X(3000).
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMTYPES.
       01 WS-ROOT        PIC X(500) VALUE ".".
       01 WS-PATH        PIC X(600).
       01 WS-TAB         PIC X VALUE X"09".
       01 WS-EOF         PIC X VALUE "N".
       01 WS-FILE-NO     BINARY-LONG.
       01 F-NAME         PIC X(40).
       01 F-ARGS         PIC X(1000).
       01 F-ERR          PIC X(60).
       01 F-O            PIC X(40).
       01 F-SCALE        PIC X(40).
       01 ARG-TEXT       PIC X(40) OCCURS 30 TIMES.
       01 A              COMP-2 OCCURS 30 TIMES.
       01 NARGS          BINARY-LONG.
       01 I              BINARY-LONG.
       01 WS-RC          BINARY-LONG.
       01 WS-KIND        BINARY-LONG.
       01 WANT-KIND      BINARY-LONG.
       01 CURVE2.
          05 CURVE2-V    COMP-2 OCCURS 20 TIMES.
       01 TANK-OUT2.
          05 TANK-OUT2-V COMP-2 OCCURS 2 TIMES.
       01 OUT1           COMP-2.
       01 LC             COMP-2 OCCURS 8 TIMES.
       01 NC             BINARY-DOUBLE UNSIGNED OCCURS 8 TIMES.
       01 WS-N           BINARY-DOUBLE UNSIGNED.
       01 NEXT-I        BINARY-LONG.
       01 GOT            COMP-2.
       01 WANT           COMP-2.
       01 SCALE-V        COMP-2.
       01 DIFF           COMP-2.
       01 TOL-V          COMP-2.
       01 SKIP-FLAG      BINARY-LONG.
       01 COVERED        BINARY-LONG.
       01 ROWS-OK        BINARY-LONG VALUE 0.
       01 ROWS-ERR       BINARY-LONG VALUE 0.
       01 FAULTS         BINARY-LONG VALUE 0.
       01 CHECKS         BINARY-LONG VALUE 0.
       01 LBL            PIC X(40).
       01 TXT            PIC X(400).
       01 TXT-LEN        BINARY-DOUBLE UNSIGNED.
       01 ID-TEXT        PIC X(10).
       01 ID-LEN         BINARY-DOUBLE UNSIGNED.
       01 CNT            BINARY-DOUBLE UNSIGNED.
       01 UNITS-V        BINARY-LONG.
       01 VEC-A.
          05 VEC-A-V     COMP-2 OCCURS 3 TIMES.
       01 VEC-B.
          05 VEC-B-V     COMP-2 OCCURS 3 TIMES.
       01 PAT.
          05 PAT-V       COMP-2 OCCURS 8 TIMES.
       01 CT-ELEV.
          05 CT-ELEV-V   COMP-2 OCCURS 2 TIMES.
       01 CT-FIXED.
          05 CT-FIXED-V  COMP-2 OCCURS 1 TIMES.
       01 CT-SIMPLE.
          05 CT-SIMPLE-V COMP-2 OCCURS 7 TIMES.
       01 CT-RULES.
          05 CT-RULES-V  COMP-2 OCCURS 1 TIMES.
       01 CT-HEADS.
          05 CT-HEADS-V  COMP-2 OCCURS 2 TIMES.
       01 CT-LINKS.
          05 CT-LINKS-V  COMP-2 OCCURS 2 TIMES.
       01 CT-NEXT.
          05 CT-NEXT-V   COMP-2 OCCURS 2 TIMES.
       01 CT-SCRATCH     PIC X(8192).
       01 CT-SCRATCH-LEN BINARY-DOUBLE UNSIGNED VALUE 8192.
       01 CT-CHANGED     BINARY-DOUBLE UNSIGNED.
       01 CT-PREVIOUS    COMP-2.
       01 CT-TIME        COMP-2.
       01 CT-HAS-PREV    BINARY-LONG.
       01 CT-N1          BINARY-DOUBLE UNSIGNED VALUE 1.
       01 CT-N2          BINARY-DOUBLE UNSIGNED VALUE 2.
       01 CT-N7          BINARY-DOUBLE UNSIGNED VALUE 7.
       01 CT-N0          BINARY-DOUBLE UNSIGNED VALUE 0.
       01 TIMES-OUT.
          05 TIMES-DURATION   COMP-2.
          05 TIMES-HYDRAULIC  COMP-2.
          05 TIMES-PATTERN    COMP-2.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-ROOT FROM ENVIRONMENT "RICEMATH_FLUIDNETWORK_ROOT"
               ON EXCEPTION MOVE "." TO WS-ROOT
           END-ACCEPT
           PERFORM VARYING WS-FILE-NO FROM 1 BY 1 UNTIL WS-FILE-NO > 2
               MOVE "N" TO WS-EOF
               MOVE SPACES TO WS-PATH
               IF WS-FILE-NO = 1
                   STRING FUNCTION TRIM(WS-ROOT)
                       "/tests/data/tank_curve.tsv"
                       DELIMITED BY SIZE INTO WS-PATH
               ELSE
                   STRING FUNCTION TRIM(WS-ROOT)
                       "/tests/data/tank_time.tsv"
                       DELIMITED BY SIZE INTO WS-PATH
               END-IF
               OPEN INPUT FIXTURE
               PERFORM UNTIL WS-EOF = "Y"
                   READ FIXTURE
                       AT END MOVE "Y" TO WS-EOF
                       NOT AT END PERFORM ONE-LINE
                   END-READ
               END-PERFORM
               CLOSE FIXTURE
           END-PERFORM
           DISPLAY "rows compared: " ROWS-OK " error rows: " ROWS-ERR
           IF ROWS-OK < 30 OR ROWS-ERR < 5
               ADD 1 TO FAULTS
           END-IF
           PERFORM DIRECT-CHECKS
           PERFORM CONTROLS-CHECKS
           PERFORM PUMP-VALVE-CHECKS
           PERFORM MISC-CHECKS
           DISPLAY "checks: " CHECKS " faults: " FAULTS
           IF FAULTS > 0
               DISPLAY "PLAINMORE FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "PLAINMORE OK"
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
               EXIT PARAGRAPH
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 30
               MOVE SPACES TO ARG-TEXT(I)
               MOVE 0 TO A(I)
           END-PERFORM
           MOVE 0 TO NARGS
           UNSTRING F-ARGS DELIMITED BY ","
               INTO ARG-TEXT(1) ARG-TEXT(2) ARG-TEXT(3) ARG-TEXT(4)
                    ARG-TEXT(5) ARG-TEXT(6) ARG-TEXT(7) ARG-TEXT(8)
                    ARG-TEXT(9) ARG-TEXT(10) ARG-TEXT(11) ARG-TEXT(12)
                    ARG-TEXT(13) ARG-TEXT(14) ARG-TEXT(15)
               TALLYING IN NARGS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NARGS
               COMPUTE A(I) = FUNCTION NUMVAL-F(ARG-TEXT(I))
           END-PERFORM
           MOVE 1 TO COVERED
           MOVE 0 TO WS-RC
           PERFORM CALL-FUNCTION
           IF COVERED = 1
               PERFORM CHECK-RESULT
           END-IF
           .

      * Curve rows: n, n pairs, then the query. A tank row: five tank
      * values, then the query.
       CALL-FUNCTION.
           COMPUTE WS-N = A(1)
           EVALUATE FUNCTION TRIM(F-NAME)
           WHEN "curve_tank_volume"
               PERFORM LOAD-CURVE
               CALL "rm_fluidnetwork_curve_tank_volume" USING
                   BY REFERENCE CURVE2 BY VALUE WS-N BY VALUE A(NEXT-I)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "curve_tank_level"
               PERFORM LOAD-CURVE
               CALL "rm_fluidnetwork_curve_tank_level" USING
                   BY REFERENCE CURVE2 BY VALUE WS-N BY VALUE A(NEXT-I)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "curve_tank_fill_time"
               PERFORM LOAD-CURVE
               CALL "rm_fluidnetwork_curve_tank_fill_time" USING
                   BY REFERENCE CURVE2 BY VALUE WS-N BY VALUE A(NEXT-I)
                   BY VALUE A(NEXT-I + 1)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "curve_tank_step"
               PERFORM LOAD-CURVE
               CALL "rm_fluidnetwork_curve_tank_step" USING
                   BY REFERENCE CURVE2 BY VALUE WS-N BY VALUE A(NEXT-I)
                   BY VALUE A(NEXT-I + 1) BY VALUE A(NEXT-I + 2)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN "tank_fill_time"
               PERFORM LOAD-TANK
               CALL "rm_fluidnetwork_tank_fill_time" USING
                   BY REFERENCE RM-TANK BY VALUE A(6) BY VALUE A(7)
                   BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
                   RETURNING WS-RC
               MOVE OUT1 TO GOT
           WHEN OTHER
               MOVE 0 TO COVERED
           END-EVALUATE
           .

       LOAD-CURVE.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 * WS-N OR I > 20
               MOVE A(I + 1) TO CURVE2-V(I)
           END-PERFORM
           COMPUTE NEXT-I = 2 * WS-N + 2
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
               WHEN F-ERR(1:7) = "NoValue"
                   MOVE RM-FLUIDNETWORK-NO-VALUE TO WANT-KIND
               WHEN F-ERR(1:8) = "Singular"
                   MOVE RM-FLUIDNETWORK-SINGULAR TO WANT-KIND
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
           MOVE FUNCTION TRIM(F-NAME) TO LBL
           PERFORM COMPARE-VALUES
           .

      * Compare GOT with WANT at a relative tolerance of 1E-9.
       COMPARE-VALUES.
           COMPUTE DIFF = GOT - WANT
           IF DIFF < 0
               COMPUTE DIFF = 0 - DIFF
           END-IF
           MOVE WANT TO SCALE-V
           IF SCALE-V < 0
               COMPUTE SCALE-V = 0 - SCALE-V
           END-IF
           COMPUTE TOL-V = 0.000000001 * SCALE-V + 0.000000000001
           ADD 1 TO CHECKS
           IF DIFF > TOL-V
               ADD 1 TO FAULTS
               DISPLAY "FAULT value " FUNCTION TRIM(LBL) " got "
                   GOT " want " WANT
           END-IF
           .

       EXPECT-OK.
           ADD 1 TO CHECKS
           IF WS-RC NOT = 0
               ADD 1 TO FAULTS
               DISPLAY "FAULT status " WS-RC " for " FUNCTION TRIM(LBL)
           END-IF
           .

       EXPECT-INVALID.
           ADD 1 TO CHECKS
           MOVE FUNCTION MOD(WS-RC, 256) TO WS-KIND
           IF WS-KIND NOT = RM-FLUIDNETWORK-INVALID-INPUT
               ADD 1 TO FAULTS
               DISPLAY "FAULT no invalid-input for "
                   FUNCTION TRIM(LBL) " status " WS-RC
           END-IF
           .

       DIRECT-CHECKS.
      * event_step: an event inside the step shortens it; none keeps it.
           MOVE "event_step" TO LBL
           MOVE 10.0 TO LC(1)
           MOVE 4.0 TO LC(2)
           CALL "rm_fluidnetwork_event_step" USING
               BY VALUE LC(1) BY VALUE LC(2) BY VALUE 1
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE 4.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 10.0 TO LC(1)
           MOVE 4.0 TO LC(2)
           CALL "rm_fluidnetwork_event_step" USING
               BY VALUE LC(1) BY VALUE LC(2) BY VALUE 0
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE 10.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE -1.0 TO LC(1)
           MOVE 4.0 TO LC(2)
           CALL "rm_fluidnetwork_event_step" USING
               BY VALUE LC(1) BY VALUE LC(2) BY VALUE 1
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * node_mix: sum(flow * conc) / sum(flow).
           MOVE "node_mix" TO LBL
           MOVE 2.0 TO VEC-A-V(1)
           MOVE 3.0 TO VEC-A-V(2)
           MOVE 5.0 TO VEC-A-V(3)
           MOVE 0.5 TO VEC-B-V(1)
           MOVE 1.5 TO VEC-B-V(2)
           MOVE 0.1 TO VEC-B-V(3)
           MOVE 3 TO NC(1)
           CALL "rm_fluidnetwork_node_mix" USING
               BY REFERENCE VEC-A BY REFERENCE VEC-B BY VALUE NC(1)
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           COMPUTE WANT = (VEC-A-V(1) * VEC-B-V(1)
               + VEC-A-V(2) * VEC-B-V(2) + VEC-A-V(3) * VEC-B-V(3))
               / (VEC-A-V(1) + VEC-A-V(2) + VEC-A-V(3))
           PERFORM COMPARE-VALUES
           MOVE 0 TO NC(1)
           CALL "rm_fluidnetwork_node_mix" USING
               BY REFERENCE VEC-A BY REFERENCE VEC-B BY VALUE NC(1)
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * tank_fifo_outflow: the oldest layer leaves first (layer 1).
           MOVE "tank_fifo_outflow" TO LBL
           MOVE 3 TO NC(1)
           MOVE 1.5 TO LC(2)
           CALL "rm_fluidnetwork_tank_fifo_outflow" USING
               BY REFERENCE VEC-A BY REFERENCE VEC-B BY VALUE NC(1)
               BY VALUE LC(2)
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE VEC-B-V(1) TO WANT
           PERFORM COMPARE-VALUES
           MOVE 3 TO NC(1)
           MOVE -1.0 TO LC(2)
           CALL "rm_fluidnetwork_tank_fifo_outflow" USING
               BY REFERENCE VEC-A BY REFERENCE VEC-B BY VALUE NC(1)
               BY VALUE LC(2)
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * tank_lifo_outflow: the newest layer leaves first (layer 3).
           MOVE "tank_lifo_outflow" TO LBL
           MOVE 3 TO NC(1)
           MOVE 1.5 TO LC(2)
           CALL "rm_fluidnetwork_tank_lifo_outflow" USING
               BY REFERENCE VEC-A BY REFERENCE VEC-B BY VALUE NC(1)
               BY VALUE LC(2)
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE VEC-B-V(3) TO WANT
           PERFORM COMPARE-VALUES
           MOVE 3 TO NC(1)
           MOVE -1.0 TO LC(2)
           CALL "rm_fluidnetwork_tank_lifo_outflow" USING
               BY REFERENCE VEC-A BY REFERENCE VEC-B BY VALUE NC(1)
               BY VALUE LC(2)
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * tank_event_time_lin: time = area * (target - level) / inflow.
           MOVE "tank_event_time_lin" TO LBL
           MOVE 0.0 TO RM-TANK-ELEVATION
           MOVE 2.0 TO RM-TANK-INIT-LEVEL
           MOVE 0.5 TO RM-TANK-MIN-LEVEL
           MOVE 4.0 TO RM-TANK-MAX-LEVEL
           MOVE 2.0 TO RM-TANK-DIAMETER
           MOVE 2.0 TO LC(1)
           MOVE 3.0 TO LC(2)
           MOVE 0.5 TO LC(3)
           CALL "rm_fluidnetwork_tank_event_time_lin" USING
               BY REFERENCE RM-TANK BY VALUE LC(1) BY VALUE LC(2)
               BY VALUE LC(3)
               BY REFERENCE TANK-OUT2 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE TANK-OUT2-V(1) TO GOT
           COMPUTE WANT = FUNCTION PI * 2.0 * 2.0 / 4.0
               * (3.0 - 2.0) / 0.5
           PERFORM COMPARE-VALUES
           MOVE 2.0 TO LC(1)
           MOVE 9.0 TO LC(2)
           MOVE 0.5 TO LC(3)
           CALL "rm_fluidnetwork_tank_event_time_lin" USING
               BY REFERENCE RM-TANK BY VALUE LC(1) BY VALUE LC(2)
               BY VALUE LC(3)
               BY REFERENCE TANK-OUT2 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * curve_tank_event_time_lin: a straight curve, volume = 2 * level.
           MOVE "curve_tank_event_time_lin" TO LBL
           MOVE 1.0 TO CURVE2-V(1)
           MOVE 2.0 TO CURVE2-V(2)
           MOVE 3.0 TO CURVE2-V(3)
           MOVE 6.0 TO CURVE2-V(4)
           MOVE 2 TO NC(1)
           MOVE 1.5 TO LC(2)
           MOVE 2.5 TO LC(3)
           MOVE 0.5 TO LC(4)
           CALL "rm_fluidnetwork_curve_tank_event_time_lin" USING
               BY REFERENCE CURVE2 BY VALUE NC(1) BY VALUE LC(2)
               BY VALUE LC(3) BY VALUE LC(4)
               BY REFERENCE TANK-OUT2 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE TANK-OUT2-V(1) TO GOT
           COMPUTE WANT = 2.0 * (2.5 - 1.5) / 0.5
           PERFORM COMPARE-VALUES
           MOVE 1 TO NC(1)
           MOVE 1.5 TO LC(2)
           MOVE 2.5 TO LC(3)
           MOVE 0.5 TO LC(4)
           CALL "rm_fluidnetwork_curve_tank_event_time_lin" USING
               BY REFERENCE CURVE2 BY VALUE NC(1) BY VALUE LC(2)
               BY VALUE LC(3) BY VALUE LC(4)
               BY REFERENCE TANK-OUT2 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * inp_length_factor and inp_diameter_factor: SI units (flow unit
      * code 5, CMS) keep a length factor of 1.
           MOVE "inp_length_factor" TO LBL
           MOVE 5 TO UNITS-V
           CALL "rm_fluidnetwork_inp_length_factor" USING
               BY VALUE UNITS-V
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE 1.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 0 TO UNITS-V
           CALL "rm_fluidnetwork_inp_length_factor" USING
               BY VALUE UNITS-V
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE 0.3048 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 99 TO UNITS-V
           CALL "rm_fluidnetwork_inp_length_factor" USING
               BY VALUE UNITS-V
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
           MOVE "inp_diameter_factor" TO LBL
           MOVE 5 TO UNITS-V
           CALL "rm_fluidnetwork_inp_diameter_factor" USING
               BY VALUE UNITS-V
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE OUT1 TO GOT
           MOVE 0.001 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 99 TO UNITS-V
           CALL "rm_fluidnetwork_inp_diameter_factor" USING
               BY VALUE UNITS-V
               BY REFERENCE OUT1 BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * inp_pattern_read: the text is data; the id picks the section.
           MOVE "inp_pattern_read" TO LBL
           PERFORM LOAD-INP-TEXT
           MOVE "P1" TO ID-TEXT
           MOVE 2 TO ID-LEN
           MOVE 8 TO NC(1)
           CALL "rm_fluidnetwork_inp_pattern_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE ID-TEXT BY VALUE ID-LEN
               BY REFERENCE PAT BY VALUE NC(1) BY REFERENCE CNT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE CNT TO GOT
           MOVE 3 TO WANT
           PERFORM COMPARE-VALUES
           MOVE PAT-V(2) TO GOT
           MOVE 1.5 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 2 TO NC(1)
           CALL "rm_fluidnetwork_inp_pattern_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE ID-TEXT BY VALUE ID-LEN
               BY REFERENCE PAT BY VALUE NC(1) BY REFERENCE CNT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * inp_curve_read: pairs of x and y.
           MOVE "inp_curve_read" TO LBL
           MOVE "C1" TO ID-TEXT
           MOVE 2 TO NC(1)
           CALL "rm_fluidnetwork_inp_curve_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE ID-TEXT BY VALUE ID-LEN
               BY REFERENCE CURVE2 BY VALUE NC(1) BY REFERENCE CNT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE CNT TO GOT
           MOVE 2 TO WANT
           PERFORM COMPARE-VALUES
           MOVE CURVE2-V(4) TO GOT
           MOVE 8.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 1 TO NC(1)
           CALL "rm_fluidnetwork_inp_curve_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE ID-TEXT BY VALUE ID-LEN
               BY REFERENCE CURVE2 BY VALUE NC(1) BY REFERENCE CNT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * inp_times_read: durations in seconds.
           MOVE "inp_times_read" TO LBL
           CALL "rm_fluidnetwork_inp_times_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE TIMES-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE TIMES-DURATION TO GOT
           MOVE 7200.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE TIMES-HYDRAULIC TO GOT
           MOVE 3600.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE SPACES TO TXT
           STRING "[TIMES]" X"0A" "Duration abc" X"0A"
               DELIMITED BY SIZE INTO TXT
           MOVE 20 TO TXT-LEN
           CALL "rm_fluidnetwork_inp_times_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE TIMES-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           ADD 1 TO CHECKS
           IF FUNCTION MOD(WS-RC, 256) NOT = RM-FLUIDNETWORK-PARSE
               ADD 1 TO FAULTS
               DISPLAY "FAULT no parse error for inp_times_read"
           END-IF
           .

      * Controls: one link (open 1, setting 1.0), two junctions at 10 m,
      * one fixed head, one simple control and an empty rules stream.
       CONTROLS-SETUP.
           MOVE 10.0 TO CT-ELEV-V(1)
           MOVE 10.0 TO CT-ELEV-V(2)
           MOVE 50.0 TO CT-FIXED-V(1)
           MOVE 0 TO CT-RULES-V(1)
           MOVE 1 TO CT-LINKS-V(1)
           MOVE 1.0 TO CT-LINKS-V(2)
           MOVE 1 TO CT-NEXT-V(1)
           MOVE 1.0 TO CT-NEXT-V(2)
           MOVE 15.0 TO CT-HEADS-V(1)
           MOVE 15.0 TO CT-HEADS-V(2)
           MOVE 0 TO CT-SIMPLE-V(1)
           MOVE 1 TO CT-SIMPLE-V(2)
           MOVE 0 TO CT-SIMPLE-V(3)
           .

       CONTROLS-CHECKS.
      * Close link 0 at time 100 (trigger 2).
           PERFORM CONTROLS-SETUP
           MOVE 2 TO CT-SIMPLE-V(4)
           MOVE 0 TO CT-SIMPLE-V(5)
           MOVE 0 TO CT-SIMPLE-V(6)
           MOVE 100.0 TO CT-SIMPLE-V(7)
           MOVE "controls_apply_time" TO LBL
           MOVE 0 TO CT-PREVIOUS
           MOVE 0 TO CT-HAS-PREV
           MOVE 100.0 TO CT-TIME
           CALL "rm_fluidnetwork_controls_apply_time" USING
               BY REFERENCE CT-ELEV BY VALUE CT-N2
               BY REFERENCE CT-FIXED BY VALUE CT-N1
               BY REFERENCE CT-SIMPLE BY VALUE CT-N7
               BY REFERENCE CT-RULES BY VALUE CT-N1
               BY VALUE CT-PREVIOUS BY VALUE CT-HAS-PREV
               BY VALUE CT-TIME
               BY REFERENCE CT-LINKS BY VALUE CT-N1
               BY REFERENCE CT-SCRATCH BY VALUE CT-SCRATCH-LEN
               BY REFERENCE CT-CHANGED BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE CT-CHANGED TO GOT
           MOVE 1 TO WANT
           PERFORM COMPARE-VALUES
           MOVE CT-LINKS-V(1) TO GOT
           MOVE 0 TO WANT
           PERFORM COMPARE-VALUES
      * An invalid input: no link states.
           PERFORM CONTROLS-SETUP
           MOVE 2 TO CT-SIMPLE-V(4)
           MOVE 100.0 TO CT-SIMPLE-V(7)
           CALL "rm_fluidnetwork_controls_apply_time" USING
               BY REFERENCE CT-ELEV BY VALUE CT-N2
               BY REFERENCE CT-FIXED BY VALUE CT-N1
               BY REFERENCE CT-SIMPLE BY VALUE CT-N7
               BY REFERENCE CT-RULES BY VALUE CT-N1
               BY VALUE CT-PREVIOUS BY VALUE CT-HAS-PREV
               BY VALUE CT-TIME
               BY REFERENCE CT-LINKS BY VALUE CT-N0
               BY REFERENCE CT-SCRATCH BY VALUE CT-SCRATCH-LEN
               BY REFERENCE CT-CHANGED BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * Close link 0 when the pressure at node 0 is below 30 m.
           PERFORM CONTROLS-SETUP
           MOVE 0 TO CT-SIMPLE-V(4)
           MOVE 0 TO CT-SIMPLE-V(5)
           MOVE 1 TO CT-SIMPLE-V(6)
           MOVE 30.0 TO CT-SIMPLE-V(7)
           MOVE "controls_apply_pressure" TO LBL
           CALL "rm_fluidnetwork_controls_apply_pressure" USING
               BY REFERENCE CT-ELEV BY VALUE CT-N2
               BY REFERENCE CT-FIXED BY VALUE CT-N1
               BY REFERENCE CT-SIMPLE BY VALUE CT-N7
               BY REFERENCE CT-RULES BY VALUE CT-N1
               BY REFERENCE CT-HEADS BY VALUE CT-N2
               BY REFERENCE CT-LINKS BY VALUE CT-N1
               BY REFERENCE CT-SCRATCH BY VALUE CT-SCRATCH-LEN
               BY REFERENCE CT-CHANGED BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE CT-CHANGED TO GOT
           MOVE 1 TO WANT
           PERFORM COMPARE-VALUES
           MOVE CT-LINKS-V(1) TO GOT
           MOVE 0 TO WANT
           PERFORM COMPARE-VALUES
           CALL "rm_fluidnetwork_controls_apply_pressure" USING
               BY REFERENCE CT-ELEV BY VALUE CT-N2
               BY REFERENCE CT-FIXED BY VALUE CT-N1
               BY REFERENCE CT-SIMPLE BY VALUE CT-N7
               BY REFERENCE CT-RULES BY VALUE CT-N1
               BY REFERENCE CT-HEADS BY VALUE CT-N1
               BY REFERENCE CT-LINKS BY VALUE CT-N1
               BY REFERENCE CT-SCRATCH BY VALUE CT-SCRATCH-LEN
               BY REFERENCE CT-CHANGED BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * apply_rules reads LINKS and writes NEXT; LINKS stays open.
           PERFORM CONTROLS-SETUP
           MOVE 0 TO CT-SIMPLE-V(4)
           MOVE 0 TO CT-SIMPLE-V(5)
           MOVE 1 TO CT-SIMPLE-V(6)
           MOVE 30.0 TO CT-SIMPLE-V(7)
           MOVE "controls_apply_rules" TO LBL
           CALL "rm_fluidnetwork_controls_apply_rules" USING
               BY REFERENCE CT-ELEV BY VALUE CT-N2
               BY REFERENCE CT-FIXED BY VALUE CT-N1
               BY REFERENCE CT-SIMPLE BY VALUE CT-N7
               BY REFERENCE CT-RULES BY VALUE CT-N1
               BY REFERENCE CT-HEADS BY VALUE CT-N2
               BY VALUE CT-TIME
               BY REFERENCE CT-LINKS BY REFERENCE CT-NEXT
               BY VALUE CT-N1
               BY REFERENCE CT-SCRATCH BY VALUE CT-SCRATCH-LEN
               BY REFERENCE CT-CHANGED BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE CT-LINKS-V(1) TO GOT
           MOVE 1 TO WANT
           PERFORM COMPARE-VALUES
           CALL "rm_fluidnetwork_controls_apply_rules" USING
               BY REFERENCE CT-ELEV BY VALUE CT-N2
               BY REFERENCE CT-FIXED BY VALUE CT-N1
               BY REFERENCE CT-SIMPLE BY VALUE CT-N7
               BY REFERENCE CT-RULES BY VALUE CT-N1
               BY REFERENCE CT-HEADS BY VALUE CT-N1
               BY VALUE CT-TIME
               BY REFERENCE CT-LINKS BY REFERENCE CT-NEXT
               BY VALUE CT-N1
               BY REFERENCE CT-SCRATCH BY VALUE CT-SCRATCH-LEN
               BY REFERENCE CT-CHANGED BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
           .

       PUMP-VALVE-CHECKS.
           MOVE SPACES TO TXT
           STRING "[PUMPS]" X"0A" "A N1 N2 head C1" X"0A"
               "B N2 N3 power 7.5 speed 0.8" X"0A"
               "[VALVES]" X"0A" "V1 A B 300 prv 40" X"0A"
               "V2 B C 200 TCV 2.5 0.3" X"0A"
               DELIMITED BY SIZE INTO TXT
           MOVE 0 TO TXT-LEN
           INSPECT TXT TALLYING TXT-LEN FOR CHARACTERS
               BEFORE INITIAL "   "
           MOVE "inp_pump_read" TO LBL
           MOVE 1 TO NC(1)
           CALL "rm_fluidnetwork_inp_pump_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN BY VALUE NC(1)
               BY REFERENCE RM-INP-PUMP BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE RM-INP-PUMP-HAS-POWER TO GOT
           MOVE 1 TO WANT
           PERFORM COMPARE-VALUES
           MOVE RM-INP-PUMP-POWER TO GOT
           MOVE 7.5 TO WANT
           PERFORM COMPARE-VALUES
           MOVE RM-INP-PUMP-SPEED TO GOT
           MOVE 0.8 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 5 TO NC(1)
           CALL "rm_fluidnetwork_inp_pump_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN BY VALUE NC(1)
               BY REFERENCE RM-INP-PUMP BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE RM-INP-PUMP-FOUND TO GOT
           MOVE 0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE "inp_valve_read" TO LBL
           MOVE 1 TO NC(1)
           CALL "rm_fluidnetwork_inp_valve_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN BY VALUE NC(1)
               BY REFERENCE RM-INP-VALVE BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE RM-INP-VALVE-DIAMETER TO GOT
           MOVE 200.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE RM-INP-VALVE-KIND TO GOT
           MOVE 4 TO WANT
           PERFORM COMPARE-VALUES
           MOVE RM-INP-VALVE-MINOR-LOSS TO GOT
           MOVE 0.3 TO WANT
           PERFORM COMPARE-VALUES
           MOVE SPACES TO TXT
           STRING "[VALVES]" X"0A" "V3 B C 1 XXX 1" X"0A"
               DELIMITED BY SIZE INTO TXT
           MOVE 0 TO NC(1)
           MOVE 30 TO TXT-LEN
           CALL "rm_fluidnetwork_inp_valve_read" USING
               BY REFERENCE TXT BY VALUE TXT-LEN BY VALUE NC(1)
               BY REFERENCE RM-INP-VALVE BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           ADD 1 TO CHECKS
           IF WS-RC = 0
               ADD 1 TO FAULTS
               DISPLAY "FAULT no error for inp_valve_read"
           END-IF
           .

       MISC-CHECKS.
      * work_len: the scratch length is a size_t; an overflow is an error.
           MOVE "work_len" TO LBL
           MOVE 3 TO NC(1)
           MOVE 4 TO NC(2)
           CALL "rm_fluidnetwork_work_len" USING
               BY VALUE NC(1) BY VALUE NC(2)
               BY REFERENCE CNT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           ADD 1 TO CHECKS
           IF CNT = 0
               ADD 1 TO FAULTS
               DISPLAY "FAULT work_len is 0"
           END-IF
           MOVE 18446744073709551615 TO NC(1)
           CALL "rm_fluidnetwork_work_len" USING
               BY VALUE NC(1) BY VALUE NC(2)
               BY REFERENCE CNT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
      * inp_counts: the sections give the counts.
           MOVE "inp_counts" TO LBL
           MOVE SPACES TO TXT
           STRING "[JUNCTIONS]" X"0A" "J1 10 1" X"0A" "J2 11 1" X"0A"
               "[RESERVOIRS]" X"0A" "R1 50" X"0A"
               DELIMITED BY SIZE INTO TXT
           MOVE 0 TO TXT-LEN
           INSPECT TXT TALLYING TXT-LEN FOR CHARACTERS
               BEFORE INITIAL "   "
           CALL "rm_fluidnetwork_inp_counts" USING
               BY REFERENCE TXT BY VALUE TXT-LEN
               BY REFERENCE RM-INP-COUNTS BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           MOVE RM-INP-COUNTS-JUNCTIONS TO GOT
           MOVE 2 TO WANT
           PERFORM COMPARE-VALUES
           MOVE RM-INP-COUNTS-RESERVOIRS TO GOT
           MOVE 1 TO WANT
           PERFORM COMPARE-VALUES
      * ldlt_solve: solve [4 1; 1 3] x = [1 2]; check the residual.
           MOVE "ldlt_solve" TO LBL
           MOVE 4.0 TO VEC-A-V(1)
           MOVE 1.0 TO VEC-A-V(2)
           MOVE 1.0 TO VEC-A-V(3)
           MOVE 4.0 TO CURVE2-V(2)
           MOVE 1.0 TO CURVE2-V(3)
           MOVE 1.0 TO CURVE2-V(4)
           MOVE 3.0 TO CURVE2-V(5)
           MOVE 1.0 TO CURVE2-V(6)
           MOVE 2.0 TO CURVE2-V(7)
           MOVE 4 TO NC(1)
           MOVE 2 TO NC(2)
           MOVE 8192 TO NC(3)
           CALL "rm_fluidnetwork_ldlt_solve" USING
               BY REFERENCE CURVE2-V(2) BY VALUE NC(1)
               BY REFERENCE CURVE2-V(6) BY VALUE NC(2)
               BY REFERENCE CT-SCRATCH BY VALUE NC(3)
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-OK
           COMPUTE GOT = 4.0 * CURVE2-V(6) + 1.0 * CURVE2-V(7)
           MOVE 1.0 TO WANT
           PERFORM COMPARE-VALUES
           COMPUTE GOT = 1.0 * CURVE2-V(6) + 3.0 * CURVE2-V(7)
           MOVE 2.0 TO WANT
           PERFORM COMPARE-VALUES
           MOVE 3 TO NC(2)
           CALL "rm_fluidnetwork_ldlt_solve" USING
               BY REFERENCE CURVE2-V(2) BY VALUE NC(1)
               BY REFERENCE CURVE2-V(6) BY VALUE NC(2)
               BY REFERENCE CT-SCRATCH BY VALUE NC(3)
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           PERFORM EXPECT-INVALID
           .

       LOAD-INP-TEXT.
           MOVE SPACES TO TXT
           STRING "[PATTERNS]" X"0A" "P1 1.0 1.5 2.0" X"0A"
               "[CURVES]" X"0A" "C1 1 2" X"0A" "C1 4 8" X"0A"
               "[TIMES]" X"0A" "Duration 2:00" X"0A"
               "Hydraulic Timestep 1:00" X"0A"
               "Pattern Timestep 1:00" X"0A"
               DELIMITED BY SIZE INTO TXT
           MOVE 0 TO TXT-LEN
           INSPECT TXT TALLYING TXT-LEN FOR CHARACTERS
               BEFORE INITIAL "   "
           MOVE 2 TO ID-LEN
           .
