      *> Replay of the value fixtures (tests/fixtures/values.tsv, real
      *> double rows of up to 40 samples): convolve, correlate, the FFT
      *> and overlap-add forms, the automatic forms, the circular forms,
      *> overlap_save and wiener_deconvolve. Each output must agree with
      *> the fixture value within 1e-9 of the scale of the row.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY-VALUES.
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
       COPY "RMCONV-CODES".
       COPY "RMCONV-DETAIL".
       COPY "RMCONV-COMPLEX".
       01 WS-PATH        PIC X(256).
       01 WS-EOF         PIC 9 VALUE 0.
       01 TOK            PIC X(64).
       01 PTR            PIC 9(5).
       01 FN             PIC X(24).
       01 MODE-I         USAGE BINARY-LONG.
       01 PARAM-D        USAGE COMP-2.
       01 BLOCK-N        USAGE BINARY-DOUBLE UNSIGNED.
       01 NX             USAGE BINARY-DOUBLE UNSIGNED.
       01 NK             USAGE BINARY-DOUBLE UNSIGNED.
       01 NOUT           USAGE BINARY-DOUBLE UNSIGNED.
       01 NEXP           USAGE BINARY-DOUBLE UNSIGNED.
       01 NHIST          USAGE BINARY-DOUBLE UNSIGNED.
       01 NSCR           USAGE BINARY-DOUBLE UNSIGNED VALUE 4096.
       01 WRITTEN        USAGE BINARY-DOUBLE UNSIGNED.
       01 RC             USAGE BINARY-LONG.
       01 XS.
          05 XV          USAGE COMP-2 OCCURS 40 TIMES.
       01 KS.
          05 KV          USAGE COMP-2 OCCURS 40 TIMES.
       01 OS.
          05 OV          USAGE COMP-2 OCCURS 140 TIMES.
       01 EXPECTED.
          05 EV          USAGE COMP-2 OCCURS 140 TIMES.
       01 HIST.
          05 HV          USAGE COMP-2 OCCURS 40 TIMES.
       01 I              PIC 9(5).
       01 SCALE-D        USAGE COMP-2.
       01 SUMX           USAGE COMP-2.
       01 MAXK           USAGE COMP-2.
       01 MAXO           USAGE COMP-2.
       01 TOL            USAGE COMP-2.
       01 DIFF           USAGE COMP-2.
       01 BAD            PIC 9.
       01 CHECKS         PIC 9(9) VALUE 0.
       01 FAILS          PIC 9(9) VALUE 0.
       01 ZERO-SD USAGE COMP-2 VALUE 0.
       01 ZERO-SD-K USAGE COMP-2 VALUE 0.
       01 STD-OUT.
          05 STD-VALUE USAGE COMP-2 OCCURS 140 TIMES.
       01 U-WORK.
          05 U-VALUE USAGE COMP-2 OCCURS 2048 TIMES.
       01 ONE-N USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01 WORK-N USAGE BINARY-DOUBLE UNSIGNED VALUE 2048.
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
           DISPLAY "replay-values: " CHECKS " rows, " FAILS " failed"
           IF FAILS > 0 OR CHECKS = 0
               DISPLAY "replay-values FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "replay-values OK"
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
           COMPUTE MODE-I = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE PARAM-D = FUNCTION NUMVAL-F(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NX = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NK = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NOUT = FUNCTION NUMVAL(TOK)
           PERFORM NEXT-TOKEN
           COMPUTE NEXP = FUNCTION NUMVAL(TOK)
           MOVE 0 TO SUMX MAXK MAXO
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
               PERFORM NEXT-TOKEN
               COMPUTE XV (I) = FUNCTION NUMVAL-F(TOK)
               COMPUTE SUMX = SUMX + FUNCTION ABS(XV (I))
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NK
               PERFORM NEXT-TOKEN
               COMPUTE KV (I) = FUNCTION NUMVAL-F(TOK)
               IF FUNCTION ABS(KV (I)) > MAXK
                   COMPUTE MAXK = FUNCTION ABS(KV (I))
               END-IF
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NEXP
               PERFORM NEXT-TOKEN
               COMPUTE EV (I) = FUNCTION NUMVAL-F(TOK)
               IF FUNCTION ABS(EV (I)) > MAXO
                   COMPUTE MAXO = FUNCTION ABS(EV (I))
               END-IF
           END-PERFORM
           COMPUTE TOL = 1.0E-9 * (1.0 + MAXO + SUMX * MAXK)
           MOVE 0 TO WRITTEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 140
               MOVE 0 TO OV (I)
           END-PERFORM
           PERFORM CALL-IT
           PERFORM COMPARE.
       CALL-IT.
           EVALUATE FN
           WHEN "convolve"
               CALL STATIC "rm_conv_convolve_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N MODE-I
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "correlate"
               CALL STATIC "rm_conv_correlate_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N MODE-I
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "fftconvolve"
               CALL STATIC "rm_conv_fftconvolve_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N MODE-I
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "fftcorrelate"
               CALL STATIC "rm_conv_fftcorrelate_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N MODE-I
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "oaconvolve"
               CALL STATIC "rm_conv_oaconvolve_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N MODE-I
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "oacorrelate"
               CALL STATIC "rm_conv_oacorrelate_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N MODE-I
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "convolve_auto"
               CALL STATIC "rm_conv_convolve_auto" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK MODE-I
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "correlate_auto"
               CALL STATIC "rm_conv_correlate_auto" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK MODE-I
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "circular_convolve"
               CALL STATIC "rm_conv_circular_convolve_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "circular_correlate"
               CALL STATIC "rm_conv_circular_correlate_u" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK
                   BY REFERENCE ZERO-SD BY VALUE ONE-N
                   BY REFERENCE ZERO-SD-K BY VALUE ONE-N
                   BY REFERENCE STD-OUT BY VALUE NOUT
                   BY REFERENCE U-WORK BY VALUE WORK-N
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "overlap_save"
               COMPUTE BLOCK-N = PARAM-D
               COMPUTE NHIST = NK - 1
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > 40
                   MOVE 0 TO HV (I)
               END-PERFORM
               CALL STATIC "rm_conv_overlap_save" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK BLOCK-N
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
                   BY REFERENCE HIST BY VALUE NHIST
                   BY REFERENCE OS BY VALUE NOUT
                   BY REFERENCE WRITTEN RM-CONV-DETAIL
                   RETURNING RC
           WHEN "wiener_deconvolve"
               CALL STATIC "rm_conv_wiener_deconvolve" USING
                   BY REFERENCE XS BY VALUE NX
                   BY REFERENCE KS BY VALUE NK PARAM-D
                   BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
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
               DISPLAY "FAIL " FN " mode " MODE-I " nx " NX " nk " NK
                   " rc " RC " written " WRITTEN " want " NEXP
                   " first " OV (1) " want " EV (1)
           END-IF.
