      *> Replay of tests/data/resample.tsv (upfirdn and resample_poly, double rows of up to 40
      *> samples): each output must agree with the reference value within 1e-13 of the scale
      *> of the row, as in tests/resample.rs. Then one invalid input: up = 0 must give a
      *> non-zero status and leave the written count alone.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY-RESAMPLE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REPLAY ASSIGN TO WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REPLAY.
       01 REC            PIC X(9000).
       WORKING-STORAGE SECTION.
       COPY "RMCONV-DETAIL".
       01 WS-PATH        PIC X(256).
       01 WS-EOF         PIC 9 VALUE 0.
       01 TOK            PIC X(64).
       01 PTR            PIC 9(5).
       01 FN             PIC X(24).
       01 UP-N           USAGE BINARY-DOUBLE UNSIGNED.
       01 DOWN-N         USAGE BINARY-DOUBLE UNSIGNED.
       01 NX             USAGE BINARY-DOUBLE UNSIGNED.
       01 NH             USAGE BINARY-DOUBLE UNSIGNED.
       01 NEXP           USAGE BINARY-DOUBLE UNSIGNED.
       01 NOUT           USAGE BINARY-DOUBLE UNSIGNED VALUE 140.
       01 WRITTEN        USAGE BINARY-DOUBLE UNSIGNED.
       01 RC             USAGE BINARY-LONG.
       01 XS.
          05 XV          USAGE COMP-2 OCCURS 40 TIMES.
       01 HS.
          05 HV          USAGE COMP-2 OCCURS 40 TIMES.
       01 OS.
          05 OV          USAGE COMP-2 OCCURS 140 TIMES.
       01 EXPECTED.
          05 EV          USAGE COMP-2 OCCURS 140 TIMES.
       01 I              PIC 9(5).
       01 SCALE-D        USAGE COMP-2.
       01 TOL            USAGE COMP-2.
       01 DIFF           USAGE COMP-2.
       01 BAD            PIC 9.
       01 CHECKS         PIC 9(9) VALUE 0.
       01 FAILS          PIC 9(9) VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-PATH FROM COMMAND-LINE
           OPEN INPUT REPLAY
           PERFORM UNTIL WS-EOF = 1
               READ REPLAY
                   AT END MOVE 1 TO WS-EOF
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE REPLAY
           PERFORM INVALID-INPUT
           DISPLAY "replay-resample: " CHECKS " rows, " FAILS " failed"
           IF FAILS > 0 OR CHECKS = 0
               DISPLAY "replay-resample FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "replay-resample OK"
           END-IF
           STOP RUN.
       NEXT-TOKEN.
           MOVE SPACES TO TOK
           UNSTRING REC DELIMITED BY ALL SPACE
               INTO TOK WITH POINTER PTR.
       ONE-ROW.
           ADD 1 TO CHECKS
           MOVE 1 TO PTR
           PERFORM NEXT-TOKEN
           MOVE TOK TO FN
           PERFORM NEXT-TOKEN
           COMPUTE UP-N = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE DOWN-N = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NX = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NH = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NEXP = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE SCALE-D = FUNCTION NUMVAL-F(TOK)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
               PERFORM NEXT-TOKEN
               COMPUTE XV (I) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NH
               PERFORM NEXT-TOKEN
               COMPUTE HV (I) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NEXP
               PERFORM NEXT-TOKEN
               COMPUTE EV (I) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM
           COMPUTE TOL = 1.0E-13 * SCALE-D
           MOVE 0 TO WRITTEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 140
               MOVE 0 TO OV (I)
           END-PERFORM
           PERFORM CALL-IT
           PERFORM COMPARE.
       CALL-IT.
           EVALUATE FN
           WHEN "upfirdn"
               MOVE 0 TO TOL
               CALL STATIC "rm_conv_upfirdn" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE HS BY VALUE NH
                   BY VALUE UP-N DOWN-N
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "resample_poly"
               CALL STATIC "rm_conv_resample_poly" USING
                   BY REFERENCE XS BY VALUE NX
                   BY VALUE UP-N DOWN-N
                   BY REFERENCE HS BY VALUE NH
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN OTHER
               DISPLAY "unknown function " FN
               MOVE 99 TO RC
           END-EVALUATE.
       COMPARE.
           MOVE 0 TO BAD
           IF RC NOT = 0 OR WRITTEN NOT = NEXP
               MOVE 1 TO BAD
           END-IF
           IF BAD = 0
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NEXP
                   COMPUTE DIFF = FUNCTION ABS(OV (I) - EV (I))
                   IF DIFF > TOL
                       MOVE 1 TO BAD
                   END-IF
               END-PERFORM
           END-IF
           IF BAD = 1
               ADD 1 TO FAILS
               DISPLAY "FAIL " FN " nx " NX " nh " NH " rc " RC
                   " written " WRITTEN " want " NEXP
                   " first " OV (1) " want " EV (1)
           END-IF.
       INVALID-INPUT.
           ADD 1 TO CHECKS
           MOVE 7 TO WRITTEN
           MOVE 0 TO UP-N
           MOVE 1 TO DOWN-N
           CALL STATIC "rm_conv_resample_poly" USING
               BY REFERENCE XS BY VALUE NX
               BY VALUE UP-N DOWN-N
               BY REFERENCE HS BY VALUE NH
               BY REFERENCE OS BY VALUE NOUT
               BY REFERENCE WRITTEN RM-CONV-DETAIL
               RETURNING RC
           IF RC = 0 OR WRITTEN NOT = 7
               ADD 1 TO FAILS
               DISPLAY "FAIL invalid input: rc " RC " written " WRITTEN
           END-IF.
