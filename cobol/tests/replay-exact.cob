      *> Replay of the exact fixtures (tests/fixtures/exact.tsv): the
      *> length helpers, the cost model and the method choice, for the
      *> double and the float entry points. Input: replay file made by
      *> prepare.sh; its path is the first command-line argument.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY-EXACT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REPLAY ASSIGN TO WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REPLAY.
       01 REC.
          05 R-FN        PIC X(20).
          05 R-A1        PIC 9(20).
          05 R-A2        PIC 9(20).
          05 R-A3        PIC 9(20).
          05 R-A4        PIC 9(20).
          05 R-ERR       PIC 9.
          05 R-VAL       PIC 9(20).
       WORKING-STORAGE SECTION.
       COPY "RMCONV-CODES".
       COPY "RMCONV-DETAIL".
       01 WS-PATH        PIC X(256).
       01 WS-EOF         PIC 9 VALUE 0.
       01 N-A1           USAGE BINARY-DOUBLE UNSIGNED.
       01 N-A2           USAGE BINARY-DOUBLE UNSIGNED.
       01 N-A3           USAGE BINARY-DOUBLE UNSIGNED.
       01 N-A4           USAGE BINARY-DOUBLE UNSIGNED.
       01 I-A1           USAGE BINARY-LONG.
       01 I-A3           USAGE BINARY-LONG.
       01 I-A4           USAGE BINARY-LONG.
       01 OUT-SIZE       USAGE BINARY-DOUBLE UNSIGNED.
       01 OUT-INT        USAGE BINARY-LONG.
       01 RC             USAGE BINARY-LONG.
       01 KIND           PIC 9(9).
       01 GOT            PIC 9(20).
       01 CHECKS         PIC 9(9) VALUE 0.
       01 FAILS          PIC 9(9) VALUE 0.
       01 VAR-NO        PIC 9.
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
           DISPLAY "replay-exact: " CHECKS " checks, " FAILS " failed"
           IF FAILS > 0 OR CHECKS = 0
               DISPLAY "replay-exact FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "replay-exact OK"
           END-IF
           STOP RUN.
       ONE-ROW.
           MOVE R-A1 TO N-A1
           MOVE R-A2 TO N-A2
           MOVE R-A3 TO N-A3
           MOVE R-A4 TO N-A4
           MOVE R-A1 TO I-A1
           MOVE R-A3 TO I-A3
           MOVE R-A4 TO I-A4
           PERFORM VARYING VAR-NO FROM 0 BY 1 UNTIL VAR-NO > 1
               MOVE 0 TO OUT-SIZE
               MOVE 0 TO OUT-INT
               PERFORM CALL-ONE
               PERFORM JUDGE
           END-PERFORM.
       CALL-ONE.
           EVALUATE TRUE
           WHEN R-FN = "output_len" AND VAR-NO = 0
               MOVE R-A3 TO I-A3
               CALL STATIC "rm_conv_output_len" USING
                   BY VALUE N-A1 N-A2 I-A3
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "output_len"
               CALL STATIC "rm_conv_output_len_f32" USING
                   BY VALUE N-A1 N-A2 I-A3
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "fft_len" AND VAR-NO = 0
               CALL STATIC "rm_conv_fft_len" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "fft_len"
               CALL STATIC "rm_conv_fft_len_f32" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "fft_scratch_len" AND VAR-NO = 0
               CALL STATIC "rm_conv_fft_scratch_len" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "fft_scratch_len"
               CALL STATIC "rm_conv_fft_scratch_len_f32" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "oa_block_len" AND VAR-NO = 0
               CALL STATIC "rm_conv_oa_block_len" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "oa_block_len"
               CALL STATIC "rm_conv_oa_block_len_f32" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "oa_scratch_len" AND VAR-NO = 0
               CALL STATIC "rm_conv_oa_scratch_len" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "oa_scratch_len"
               CALL STATIC "rm_conv_oa_scratch_len_f32" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "stream_scratch_len" AND VAR-NO = 0
               CALL STATIC "rm_conv_stream_scratch_len" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "stream_scratch_len"
               CALL STATIC "rm_conv_stream_scratch_len_f32" USING
                   BY VALUE N-A1 N-A2
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "wiener_scratch_len" AND VAR-NO = 0
               CALL STATIC "rm_conv_wiener_scratch_len" USING
                   BY VALUE N-A1
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "wiener_scratch_len"
               CALL STATIC "rm_conv_wiener_scratch_len_f32" USING
                   BY VALUE N-A1
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "method_cost" AND VAR-NO = 0
               CALL STATIC "rm_conv_method_cost" USING
                   BY VALUE I-A1 N-A2 N-A3 I-A4
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "method_cost"
               CALL STATIC "rm_conv_method_cost_f32" USING
                   BY VALUE I-A1 N-A2 N-A3 I-A4
                   BY REFERENCE OUT-SIZE RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "choose_method" AND VAR-NO = 0
               CALL STATIC "rm_conv_choose_method" USING
                   BY VALUE N-A1 N-A2 I-A3 I-A4
                   BY REFERENCE OUT-INT RM-CONV-DETAIL
                   RETURNING RC
           WHEN R-FN = "choose_method"
               CALL STATIC "rm_conv_choose_method_f32" USING
                   BY VALUE N-A1 N-A2 I-A3 I-A4
                   BY REFERENCE OUT-INT RM-CONV-DETAIL
                   RETURNING RC
           WHEN OTHER
               DISPLAY "unknown function " R-FN
               MOVE 99 TO RC
           END-EVALUATE.
       JUDGE.
           ADD 1 TO CHECKS
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF R-FN = "choose_method"
               MOVE OUT-INT TO GOT
           ELSE
               MOVE OUT-SIZE TO GOT
           END-IF
           EVALUATE TRUE
           WHEN R-ERR = 0
               IF RC NOT = 0 OR GOT NOT = R-VAL
                   PERFORM REPORT-FAIL
               END-IF
           WHEN R-ERR = 1
               IF KIND NOT = RM-CONV-INVALID-INPUT
                   PERFORM REPORT-FAIL
               END-IF
           WHEN OTHER
               IF KIND NOT = RM-CONV-NO-VALUE
                   PERFORM REPORT-FAIL
               END-IF
           END-EVALUATE.
       REPORT-FAIL.
           ADD 1 TO FAILS
           DISPLAY "FAIL " R-FN " v" VAR-NO " args " R-A1 " " R-A2
               " " R-A3 " " R-A4 " rc " RC " got " GOT
               " want " R-VAL " err " R-ERR.
