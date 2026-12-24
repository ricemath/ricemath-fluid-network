      * Checks the -U calls of cobol/copybooks/RMUNCP.cpy: the plain call
      * stays the same, the gradients agree with
      * tests/data/uncertain_reference.tsv, the covariance, the errors and
      * the notes. RICEMATH_FLUIDNETWORK_ROOT names the repository
      * (default "."). The last part is the example of note handling.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF-FILE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REF-FILE.
       01 REF-LINE PIC X(2000).
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMTYPES.
       COPY RMUNCD.
       01 WS-ROOT        PIC X(500) VALUE ".".
       01 WS-PATH        PIC X(600).
       01 WS-TAB         PIC X VALUE X"09".
       01 WS-EOF         PIC X VALUE "N".
       01 F-NAME         PIC X(40).
       01 F-OUT          PIC X(10).
       01 F-INPUTS       PIC X(900).
       01 F-DERIVS       PIC X(900).
       01 TXT            PIC X(60) OCCURS 5 TIMES.
       01 A              COMP-2 OCCURS 5 TIMES.
       01 D              COMP-2 OCCURS 5 TIMES.
       01 NIN            BINARY-LONG.
       01 NOUT           BINARY-LONG.
       01 OUT-INDEX      BINARY-LONG.
       01 I              BINARY-LONG.
       01 J              BINARY-LONG.
       01 FAULTS         BINARY-LONG VALUE 0.
       01 ROWS           BINARY-LONG VALUE 0.
       01 LABEL-TEXT     PIC X(60).
       01 OK-FLAG        BINARY-LONG.
       01 PLAIN-OUT      COMP-2.
       01 GOT            COMP-2.
       01 WANT           COMP-2.
       01 DIFF           COMP-2.
       01 TOL            COMP-2.
       01 VAR            COMP-2.
       01 EXPECT-SD      COMP-2.
       01 COPY-VALUE     COMP-2.
       01 COPY-SD        COMP-2.
       01 COPY-NOTE      BINARY-LONG.
       01 BAD-BITS.
          05 BAD-RAW     PIC X(8).
       01 BAD-VALUE REDEFINES BAD-BITS COMP-2.
       01 EXACT-SEEN     BINARY-LONG.
       01 TALLY-N        BINARY-LONG.
       COPY RMUNCL.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-ROOT FROM ENVIRONMENT "RICEMATH_FLUIDNETWORK_ROOT"
               ON EXCEPTION MOVE "." TO WS-ROOT
           END-ACCEPT
           PERFORM PLAIN-MATCHES
           PERFORM REFERENCE-ROWS
           PERFORM COVARIANCE
           PERFORM ERRORS
           PERFORM SEAMS
           PERFORM NOTE-EXAMPLE
           DISPLAY "reference rows: " ROWS " faults: " FAULTS
           IF FAULTS > 0 OR ROWS < 48
               DISPLAY "the -U checks failed"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "uncertain checks passed"
           END-IF
           STOP RUN.

       CHECK.
           IF OK-FLAG NOT = 1
               ADD 1 TO FAULTS
               DISPLAY "FAULT " FUNCTION TRIM(LABEL-TEXT)
           END-IF
           .

       CLOSE-TO.
      * OK-FLAG is 1 when GOT is within 1e-9 of WANT, relative.
           COMPUTE DIFF = GOT - WANT
           IF DIFF < 0
               COMPUTE DIFF = 0 - DIFF
           END-IF
           COMPUTE TOL = 0.000000001 * WANT
           IF TOL < 0
               COMPUTE TOL = 0 - TOL
           END-IF
           IF TOL < 0.000000000001
               MOVE 0.000000000001 TO TOL
           END-IF
           MOVE 0 TO OK-FLAG
           IF DIFF <= TOL
               MOVE 1 TO OK-FLAG
           END-IF
           .

      * Every std_dev is zero here: the nominal result must equal the
      * plain call, and the standard deviation must be zero.
       SET-REYNOLDS.
           MOVE 0.05 TO RM-REYNOLDS-UD-VALUE(1)
           MOVE 0.3 TO RM-REYNOLDS-UD-VALUE(2)
           MOVE 0.000001 TO RM-REYNOLDS-UD-VALUE(3)
           MOVE 0 TO RM-REYNOLDS-UD-STD-DEV(1)
           MOVE 0 TO RM-REYNOLDS-UD-STD-DEV(2)
           MOVE 0 TO RM-REYNOLDS-UD-STD-DEV(3)
           MOVE 0 TO RM-REYNOLDS-UD-USE-CORR
           .

       PLAIN-MATCHES.
           PERFORM SET-REYNOLDS
           CALL "rm_fluidnetwork_reynolds" USING
               BY VALUE RM-REYNOLDS-UD-VALUE(1)
               BY VALUE RM-REYNOLDS-UD-VALUE(2)
               BY VALUE RM-REYNOLDS-UD-VALUE(3)
               BY REFERENCE PLAIN-OUT
               BY REFERENCE RM-DETAIL
               RETURNING RM-U-STATUS
           END-CALL
           MOVE "plain call status" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-U-STATUS = 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
           PERFORM RM-REYNOLDS-U
           MOVE "-U status" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-U-STATUS = 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
           MOVE "-U nominal value equals the plain value" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-REYNOLDS-UD-OUT-VALUE(1) = PLAIN-OUT
               MOVE 1 TO OK-FLAG
           END-IF
           PERFORM CHECK
           MOVE "exact inputs give std_dev 0 and no note" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-REYNOLDS-UD-OUT-STD-DEV(1) = 0
              AND RM-REYNOLDS-UD-OUT-NOTE(1) = 0
               MOVE 1 TO OK-FLAG
           END-IF
           PERFORM CHECK
           .

       REFERENCE-ROWS.
           STRING FUNCTION TRIM(WS-ROOT)
               "/tests/data/uncertain_reference.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           OPEN INPUT REF-FILE
           PERFORM UNTIL WS-EOF = "Y"
               READ REF-FILE
                   AT END MOVE "Y" TO WS-EOF
                   NOT AT END
                       IF REF-LINE(1:1) NOT = "#"
                           PERFORM ONE-ROW
                       END-IF
               END-READ
           END-PERFORM
           CLOSE REF-FILE
           .

       ONE-ROW.
           UNSTRING REF-LINE DELIMITED BY WS-TAB
               INTO F-NAME F-OUT F-INPUTS F-DERIVS
           END-UNSTRING
           MOVE 0 TO NIN
           UNSTRING F-INPUTS DELIMITED BY "," OR SPACE
               INTO TXT(1) TXT(2) TXT(3) TXT(4) TXT(5)
               TALLYING IN NIN
           END-UNSTRING
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NIN
               COMPUTE A(I) = FUNCTION NUMVAL-F(TXT(I))
           END-PERFORM
           UNSTRING F-DERIVS DELIMITED BY "," OR SPACE
               INTO TXT(1) TXT(2) TXT(3) TXT(4) TXT(5)
           END-UNSTRING
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NIN
               COMPUTE D(I) = FUNCTION NUMVAL-F(TXT(I))
           END-PERFORM
           COMPUTE OUT-INDEX = FUNCTION NUMVAL(F-OUT)
           ADD 1 TO ROWS
           EVALUATE FUNCTION TRIM(F-NAME)
           WHEN "hazen_williams_resistance"
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                   MOVE A(I) TO RM-HAZEN-WILLIAMS-RESISTANCE-UD-VALUE(I)
                   MOVE 0 TO RM-HAZEN-WILLIAMS-RESISTANCE-UD-STD-DEV(I)
               END-PERFORM
               MOVE 0 TO RM-HAZEN-WILLIAMS-RESISTANCE-UD-USE-CORR
               PERFORM RM-HAZEN-WILLIAMS-RESISTANCE-U
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                   COMPUTE J = OUT-INDEX * 3 + I
                   MOVE RM-HAZEN-WILLIAMS-RESISTANCE-UD-GRAD(J) TO GOT
                   MOVE D(I) TO WANT
                   PERFORM CHECK-GRAD
               END-PERFORM
           WHEN "hazen_williams_loss"
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   MOVE A(I) TO RM-HAZEN-WILLIAMS-LOSS-UD-VALUE(I)
                   MOVE 0 TO RM-HAZEN-WILLIAMS-LOSS-UD-STD-DEV(I)
               END-PERFORM
               MOVE 0 TO RM-HAZEN-WILLIAMS-LOSS-UD-USE-CORR
               PERFORM RM-HAZEN-WILLIAMS-LOSS-U
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   COMPUTE J = OUT-INDEX * 4 + I
                   MOVE RM-HAZEN-WILLIAMS-LOSS-UD-GRAD(J) TO GOT
                   MOVE D(I) TO WANT
                   PERFORM CHECK-GRAD
               END-PERFORM
           WHEN "manning_loss"
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   MOVE A(I) TO RM-MANNING-LOSS-UD-VALUE(I)
                   MOVE 0 TO RM-MANNING-LOSS-UD-STD-DEV(I)
               END-PERFORM
               MOVE 0 TO RM-MANNING-LOSS-UD-USE-CORR
               PERFORM RM-MANNING-LOSS-U
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
                   COMPUTE J = OUT-INDEX * 4 + I
                   MOVE RM-MANNING-LOSS-UD-GRAD(J) TO GOT
                   MOVE D(I) TO WANT
                   PERFORM CHECK-GRAD
               END-PERFORM
           WHEN "emitter_flow"
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                   MOVE A(I) TO RM-EMITTER-FLOW-UD-VALUE(I)
                   MOVE 0 TO RM-EMITTER-FLOW-UD-STD-DEV(I)
               END-PERFORM
               MOVE 0 TO RM-EMITTER-FLOW-UD-USE-CORR
               PERFORM RM-EMITTER-FLOW-U
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                   COMPUTE J = OUT-INDEX * 3 + I
                   MOVE RM-EMITTER-FLOW-UD-GRAD(J) TO GOT
                   MOVE D(I) TO WANT
                   PERFORM CHECK-GRAD
               END-PERFORM
           WHEN OTHER
               MOVE "unknown reference function" TO LABEL-TEXT
               MOVE 0 TO OK-FLAG
               PERFORM CHECK
           END-EVALUATE
           .

       CHECK-GRAD.
           PERFORM CLOSE-TO
           MOVE "reference gradient" TO LABEL-TEXT
           PERFORM CHECK
           .

      * The variance is the full covariance sum; no matrix gives the
      * identity. The expected value is made by hand from the gradient.
       COVARIANCE.
           PERFORM SET-REYNOLDS
           MOVE 0.002 TO RM-REYNOLDS-UD-STD-DEV(1)
           MOVE 0.01 TO RM-REYNOLDS-UD-STD-DEV(2)
           MOVE 0.00000002 TO RM-REYNOLDS-UD-STD-DEV(3)
           PERFORM RM-REYNOLDS-U
           MOVE RM-REYNOLDS-UD-OUT-STD-DEV(1) TO COPY-SD
      * identity matrix given: same result as no matrix
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 9
               MOVE 0 TO RM-REYNOLDS-UD-CORR(I)
           END-PERFORM
           MOVE 1 TO RM-REYNOLDS-UD-CORR(1)
           MOVE 1 TO RM-REYNOLDS-UD-CORR(5)
           MOVE 1 TO RM-REYNOLDS-UD-CORR(9)
           MOVE 1 TO RM-REYNOLDS-UD-USE-CORR
           PERFORM RM-REYNOLDS-U
           MOVE RM-REYNOLDS-UD-OUT-STD-DEV(1) TO GOT
           MOVE COPY-SD TO WANT
           PERFORM CLOSE-TO
           MOVE "identity matrix equals no matrix" TO LABEL-TEXT
           PERFORM CHECK
      * independent variance from the gradient
           COMPUTE VAR = 0
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
               COMPUTE VAR = VAR + (RM-REYNOLDS-UD-GRAD(I)
                   * RM-REYNOLDS-UD-STD-DEV(I)) ** 2
           END-PERFORM
           COMPUTE WANT = VAR ** 0.5
           MOVE COPY-SD TO GOT
           PERFORM CLOSE-TO
           MOVE "independent std_dev is the root of the sum" TO
               LABEL-TEXT
           PERFORM CHECK
      * correlations 0.4 (1,2) and -0.3 (2,3) add the cross terms
           MOVE 0.4 TO RM-REYNOLDS-UD-CORR(2)
           MOVE 0.4 TO RM-REYNOLDS-UD-CORR(4)
           MOVE -0.3 TO RM-REYNOLDS-UD-CORR(6)
           MOVE -0.3 TO RM-REYNOLDS-UD-CORR(8)
           PERFORM RM-REYNOLDS-U
           COMPUTE WANT = VAR + 2 * 0.4
               * RM-REYNOLDS-UD-GRAD(1) * RM-REYNOLDS-UD-STD-DEV(1)
               * RM-REYNOLDS-UD-GRAD(2) * RM-REYNOLDS-UD-STD-DEV(2)
               - 2 * 0.3
               * RM-REYNOLDS-UD-GRAD(2) * RM-REYNOLDS-UD-STD-DEV(2)
               * RM-REYNOLDS-UD-GRAD(3) * RM-REYNOLDS-UD-STD-DEV(3)
           COMPUTE WANT = WANT ** 0.5
           MOVE RM-REYNOLDS-UD-OUT-STD-DEV(1) TO GOT
           PERFORM CLOSE-TO
           MOVE "correlated std_dev is the full covariance sum" TO
               LABEL-TEXT
           PERFORM CHECK
           .

       SET-BAD-STD-DEV.
           PERFORM SET-REYNOLDS
           MOVE BAD-VALUE TO RM-REYNOLDS-UD-STD-DEV(2)
           MOVE 7 TO RM-REYNOLDS-UD-OUT-NOTE(1)
           MOVE 7.5 TO RM-REYNOLDS-UD-OUT-VALUE(1)
           PERFORM RM-REYNOLDS-U
           MOVE "a bad std_dev is an error" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-U-STATUS NOT = 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
           MOVE 0 TO TALLY-N
           INSPECT RM-DETAIL-FIELD TALLYING TALLY-N FOR ALL "std_dev"
           INSPECT RM-DETAIL-REASON TALLYING TALLY-N FOR ALL "std_dev"
           MOVE "the error names std_dev" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF TALLY-N > 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
           MOVE "a failed call leaves the outputs" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-REYNOLDS-UD-OUT-NOTE(1) = 7
              AND RM-REYNOLDS-UD-OUT-VALUE(1) = 7.5
               MOVE 1 TO OK-FLAG
           END-IF
           PERFORM CHECK
           .

       ERRORS.
      * negative, infinite and NaN std_dev
           MOVE -1 TO BAD-VALUE
           PERFORM SET-BAD-STD-DEV
           MOVE X"000000000000F07F" TO BAD-RAW
           PERFORM SET-BAD-STD-DEV
           MOVE X"000000000000F87F" TO BAD-RAW
           PERFORM SET-BAD-STD-DEV
      * a bad nominal value: the diameter must be more than 0
           PERFORM SET-REYNOLDS
           MOVE -0.3 TO RM-REYNOLDS-UD-VALUE(2)
           PERFORM RM-REYNOLDS-U
           MOVE "a bad nominal value is an invalid input" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF FUNCTION MOD(RM-U-STATUS, 256) =
              RM-FLUIDNETWORK-INVALID-INPUT
               MOVE 1 TO OK-FLAG
           END-IF
           PERFORM CHECK
           MOVE 0 TO TALLY-N
           INSPECT RM-DETAIL-FIELD TALLYING TALLY-N FOR ALL "diameter"
           MOVE "the error names the input" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF TALLY-N > 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
      * re must be more than 0; two std_dev of 700 leave that range
           MOVE 1000 TO RM-DARCY-FRICTION-FACTOR-UD-VALUE(1)
           MOVE 0.001 TO RM-DARCY-FRICTION-FACTOR-UD-VALUE(2)
           MOVE 700 TO RM-DARCY-FRICTION-FACTOR-UD-STD-DEV(1)
           MOVE 0 TO RM-DARCY-FRICTION-FACTOR-UD-STD-DEV(2)
           MOVE 0 TO RM-DARCY-FRICTION-FACTOR-UD-USE-CORR
           PERFORM RM-DARCY-FRICTION-FACTOR-U
           MOVE "near_limit is a success" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-U-STATUS = 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
           MOVE RM-DARCY-FRICTION-FACTOR-UD-OUT-NOTE(1) TO RM-U-NOTE
           PERFORM RM-NOTE-TEXT-U
           MOVE "near_limit kind and input 1" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-U-NOTE-KIND = RM-NOTE-NEAR-LIMIT
              AND RM-U-NOTE-INPUT = 1
               MOVE 1 TO OK-FLAG
           END-IF
           PERFORM CHECK
           MOVE 0 TO TALLY-N
           INSPECT RM-U-TEXT TALLYING TALLY-N FOR ALL "near_limit"
           MOVE "the note text says near_limit" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF TALLY-N > 0 MOVE 1 TO OK-FLAG END-IF
           PERFORM CHECK
           MOVE "near_limit gives the full result" TO LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-DARCY-FRICTION-FACTOR-UD-OUT-VALUE(1) > 0
              AND RM-DARCY-FRICTION-FACTOR-UD-OUT-STD-DEV(1) >= 0
               MOVE 1 TO OK-FLAG
           END-IF
           PERFORM CHECK
           .

      * A seam with zero and with small std_dev: a success, or an
      * unavailable output; a zero std_dev never gives NaN.
       SEAMS.
           MOVE 1 TO RM-PRESSURE-DEMAND-UD-VALUE(1)
           MOVE 0 TO RM-PRESSURE-DEMAND-UD-VALUE(2)
           MOVE 20 TO RM-PRESSURE-DEMAND-UD-VALUE(3)
           MOVE 0 TO RM-PRESSURE-DEMAND-UD-VALUE(4)
           MOVE 0.5 TO RM-PRESSURE-DEMAND-UD-VALUE(5)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5
               MOVE 0 TO RM-PRESSURE-DEMAND-UD-STD-DEV(I)
           END-PERFORM
           MOVE 0 TO RM-PRESSURE-DEMAND-UD-USE-CORR
           MOVE 0 TO EXPECT-SD
           PERFORM VARYING J FROM 0 BY 1 UNTIL J > 4
               IF J = 0
                   MOVE 0 TO RM-PRESSURE-DEMAND-UD-STD-DEV(4)
               ELSE
                   COMPUTE RM-PRESSURE-DEMAND-UD-STD-DEV(4) =
                       10 ** (J - 4)
               END-IF
               PERFORM RM-PRESSURE-DEMAND-U
               IF RM-U-STATUS = 0
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2
                       MOVE RM-PRESSURE-DEMAND-UD-OUT-NOTE(I)
                           TO RM-U-NOTE
                       PERFORM RM-NOTE-TEXT-U
                       MOVE "note kind is 0, 1 or 2" TO LABEL-TEXT
                       MOVE 0 TO OK-FLAG
                       IF RM-U-NOTE-KIND <= RM-NOTE-UNAVAILABLE
                           MOVE 1 TO OK-FLAG
                       END-IF
                       PERFORM CHECK
                       IF RM-U-NOTE-KIND NOT = RM-NOTE-UNAVAILABLE
                           MOVE "a usable output has std_dev >= 0"
                               TO LABEL-TEXT
                           MOVE 0 TO OK-FLAG
                           IF RM-PRESSURE-DEMAND-UD-OUT-STD-DEV(I) >= 0
                               MOVE 1 TO OK-FLAG
                           END-IF
                           PERFORM CHECK
                       END-IF
                   END-PERFORM
               ELSE
                   MOVE "a zero std_dev at a seam gives a result"
                       TO LABEL-TEXT
                   MOVE 0 TO OK-FLAG
                   IF J > 0 MOVE 1 TO OK-FLAG END-IF
                   PERFORM CHECK
               END-IF
           END-PERFORM
           .

      * The example of note handling: after every call read the note of
      * each output, then ask the C library for the text. A jump of
      * pipe_step_outlet_lag at time = travel_time gives no usable
      * output, so the call is an error and the detail says why.
       NOTE-EXAMPLE.
           MOVE 1 TO RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(1)
           MOVE 0.5 TO RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(2)
           MOVE 0.00001 TO RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(3)
           MOVE 100 TO RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(4)
           MOVE 100 TO RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(5)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5
               MOVE 0 TO RM-PIPE-STEP-OUTLET-LAG-UD-STD-DEV(I)
           END-PERFORM
           MOVE 0.001 TO RM-PIPE-STEP-OUTLET-LAG-UD-STD-DEV(5)
           MOVE 0 TO RM-PIPE-STEP-OUTLET-LAG-UD-USE-CORR
           PERFORM RM-PIPE-STEP-OUTLET-LAG-U
           DISPLAY "outlet lag at the jump: status " RM-U-STATUS
           IF RM-U-STATUS = 0
               MOVE RM-PIPE-STEP-OUTLET-LAG-UD-OUT-NOTE(1) TO RM-U-NOTE
               PERFORM RM-NOTE-TEXT-U
               DISPLAY "note " RM-U-NOTE " kind " RM-U-NOTE-KIND
                   " input " RM-U-NOTE-INPUT ": "
                   FUNCTION TRIM(RM-U-TEXT)
           ELSE
               DISPLAY "no usable output: "
                   FUNCTION TRIM(RM-DETAIL-FIELD)
                   " " FUNCTION TRIM(RM-DETAIL-REASON)
           END-IF
      * The jump has no usable output, or the call reports it.
           MOVE "a jump is an error or an unavailable output" TO
               LABEL-TEXT
           MOVE 0 TO OK-FLAG
           IF RM-U-STATUS NOT = 0
               MOVE 1 TO OK-FLAG
           ELSE
               IF FUNCTION MOD(RM-PIPE-STEP-OUTLET-LAG-UD-OUT-NOTE(1),
                   256) NOT = 0
                   MOVE 1 TO OK-FLAG
               END-IF
           END-IF
           PERFORM CHECK
           .
       COPY RMUNCP.
