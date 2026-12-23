      *> Calls every function of ricemath_conv.h from COBOL. The fixtures
      *> hold no case for the batch, axis, 2-D, FIR, Tikhonov, Richardson
      *> -Lucy and nsr forms, so each result is checked against the result
      *> of the C library for an equal task (see each check). Every float
      *> function is checked against its double twin. Then the error
      *> paths: the call returns a status and the program goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "RMCONV-CODES".
       COPY "RMCONV-DETAIL".
       COPY "RMCONV-COMPLEX".
       01 NX             USAGE BINARY-DOUBLE UNSIGNED VALUE 8.
       01 NK             USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
       01 NOUT           USAGE BINARY-DOUBLE UNSIGNED VALUE 64.
       01 NSCR           USAGE BINARY-DOUBLE UNSIGNED VALUE 4096.
       01 NHIST          USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01 NLENS          USAGE BINARY-DOUBLE UNSIGNED VALUE 2.
       01 NLANE          USAGE BINARY-DOUBLE UNSIGNED VALUE 64.
       01 NNSR           USAGE BINARY-DOUBLE UNSIGNED VALUE 8.
       01 N1             USAGE BINARY-DOUBLE UNSIGNED.
       01 N2             USAGE BINARY-DOUBLE UNSIGNED.
       01 ITER           USAGE BINARY-DOUBLE UNSIGNED VALUE 5.
       01 BLOCK-N        USAGE BINARY-DOUBLE UNSIGNED VALUE 4.
       01 AXIS-N         USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01 ROWS-N         USAGE BINARY-DOUBLE UNSIGNED VALUE 1.
       01 MODE-I         USAGE BINARY-LONG.
       01 RC             USAGE BINARY-LONG.
       01 RC2            USAGE BINARY-LONG.
       01 WD             USAGE BINARY-DOUBLE UNSIGNED.
       01 WF             USAGE BINARY-DOUBLE UNSIGNED.
       01 W1             USAGE BINARY-DOUBLE UNSIGNED.
       01 W2             USAGE BINARY-DOUBLE UNSIGNED.
       01 SNR-D          USAGE COMP-2 VALUE 100.
       01 SNR-F          USAGE COMP-1 VALUE 100.
       01 LAMBDA-D       USAGE COMP-2 VALUE 0.5.
       01 LAMBDA-F       USAGE COMP-1 VALUE 0.5.
       01 GCV-D          USAGE COMP-2.
       01 GCV-F          USAGE COMP-1.
       01 XS.
          05 XV          USAGE COMP-2 OCCURS 8 TIMES.
       01 KS.
          05 KV          USAGE COMP-2 OCCURS 3 TIMES.
       01 XFS.
          05 XF          USAGE COMP-1 OCCURS 8 TIMES.
       01 KFS.
          05 KF          USAGE COMP-1 OCCURS 3 TIMES.
       01 YS.
          05 YV          USAGE COMP-2 OCCURS 8 TIMES.
       01 YFS.
          05 YF          USAGE COMP-1 OCCURS 8 TIMES.
       01 NSRS.
          05 NSRV        USAGE COMP-2 OCCURS 8 TIMES.
       01 NSRFS.
          05 NSRF        USAGE COMP-1 OCCURS 8 TIMES.
       01 OD.
          05 ODV         USAGE COMP-2 OCCURS 64 TIMES.
       01 OFL.
          05 OFV         USAGE COMP-1 OCCURS 64 TIMES.
       01 OE.
          05 OEV         USAGE COMP-2 OCCURS 64 TIMES.
       01 OE2.
          05 OE2V        USAGE COMP-2 OCCURS 64 TIMES.
       01 LANE-D.
          05 LDV         USAGE COMP-2 OCCURS 64 TIMES.
       01 LANE-F.
          05 LFV         USAGE COMP-1 OCCURS 64 TIMES.
       01 HD.
          05 HDV         USAGE COMP-2 OCCURS 2 TIMES.
       01 HF.
          05 HFV         USAGE COMP-1 OCCURS 2 TIMES.
       01 SHAPE-T.
          05 SHAPE-V     USAGE BINARY-DOUBLE UNSIGNED OCCURS 2 TIMES.
       01 LENS-T.
          05 LENS-V      USAGE BINARY-DOUBLE UNSIGNED OCCURS 2 TIMES.
       01 I              PIC 9(5).
       01 CNT            PIC 9(5).
       01 DIFF           USAGE COMP-2.
       01 TOL            USAGE COMP-2.
       01 LABEL-T        PIC X(32).
       01 CHECKS         PIC 9(9) VALUE 0.
       01 FAILS          PIC 9(9) VALUE 0.
       01 KIND-OUT       USAGE BINARY-LONG.
       01 NAME-PTR       USAGE POINTER.
       01 VER-PTR        USAGE POINTER.
       01 NAME-TEXT      PIC X(64).
       01 NULL-PTR       USAGE POINTER VALUE NULL.
       LINKAGE SECTION.
       01 STATIC-TEXT    PIC X(64).
       PROCEDURE DIVISION.
       MAIN.
           PERFORM SET-INPUTS
           PERFORM TEST-FLOAT-TWINS
           PERFORM TEST-RELATIONS
           PERFORM TEST-ERRORS
           PERFORM TEST-TEXT
           DISPLAY "functions: " CHECKS " checks, " FAILS " failed"
           IF FAILS > 0
               DISPLAY "functions FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "functions OK"
           END-IF
           STOP RUN.
       SET-INPUTS.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               COMPUTE XV (I) = FUNCTION SIN(I) + 1.5
               COMPUTE YV (I) = FUNCTION COS(I) + 2.0
               COMPUTE XF (I) = XV (I)
               COMPUTE YF (I) = YV (I)
               COMPUTE NSRV (I) = 1 / 100
               COMPUTE NSRF (I) = NSRV (I)
           END-PERFORM
           COMPUTE KV (1) = 1 / 2
           COMPUTE KV (2) = 1 / 4
           COMPUTE KV (3) = 1 / 8
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
               COMPUTE KF (I) = KV (I)
           END-PERFORM
           MOVE 2 TO LENS-V (1)
           MOVE 6 TO LENS-V (2)
           MOVE 1 TO SHAPE-V (1)
           MOVE 8 TO SHAPE-V (2).
      *> One check: the double results OD(1..CNT) against the float
      *> results OF(1..CNT), relative 1e-4 of the largest value.
       CMP-TWINS.
           ADD 1 TO CHECKS
           IF RC NOT = 0 OR RC2 NOT = 0 OR WD NOT = WF OR WD = 0
               DISPLAY "FAIL " LABEL-T " rc " RC " " RC2 " n " WD " "
                   WF
               ADD 1 TO FAILS
           ELSE
               MOVE WD TO CNT
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > CNT
                   COMPUTE DIFF = FUNCTION ABS(ODV (I) - OFV (I))
                   COMPUTE TOL = 1.0E-4 * (1.0 + FUNCTION ABS(ODV (I)))
                   IF DIFF > TOL
                       DISPLAY "FAIL " LABEL-T " at " I " "
                           ODV (I) " " OFV (I)
                       ADD 1 TO FAILS
                       MOVE 0 TO CNT
                   END-IF
               END-PERFORM
           END-IF.
      *> One check: OD(1..CNT) against OE(1..CNT), both double.
       CMP-EXPECT.
           ADD 1 TO CHECKS
           IF RC NOT = 0 OR RC2 NOT = 0 OR WD NOT = W1
               DISPLAY "FAIL " LABEL-T " rc " RC " " RC2 " n " WD " "
                   W1
               ADD 1 TO FAILS
           ELSE
               MOVE WD TO CNT
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > CNT
                   COMPUTE DIFF = FUNCTION ABS(ODV (I) - OEV (I))
                   COMPUTE TOL = 1.0E-9 * (1.0 + FUNCTION ABS(OEV (I)))
                   IF DIFF > TOL
                       DISPLAY "FAIL " LABEL-T " at " I " "
                           ODV (I) " " OEV (I)
                       ADD 1 TO FAILS
                       MOVE 0 TO CNT
                   END-IF
               END-PERFORM
           END-IF.
       CLEAR-OUT.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 64
               MOVE 0 TO ODV (I) OFV (I) OEV (I) OE2V (I)
           END-PERFORM.
       TEST-FLOAT-TWINS.
           MOVE RM-CONV-MODE-FULL TO MODE-I
      *> convolve, correlate: direct forms
           PERFORM CLEAR-OUT
           MOVE "convolve f32" TO LABEL-T
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_convolve_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "correlate f32" TO LABEL-T
           CALL STATIC "rm_conv_correlate" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_correlate_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> the FFT and overlap-add forms and the automatic forms
           PERFORM CLEAR-OUT
           MOVE "fftconvolve f32" TO LABEL-T
           CALL STATIC "rm_conv_fftconvolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_fftconvolve_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE-F32
               BY VALUE NSCR BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "fftcorrelate f32" TO LABEL-T
           CALL STATIC "rm_conv_fftcorrelate" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_fftcorrelate_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE-F32
               BY VALUE NSCR BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "oaconvolve f32" TO LABEL-T
           CALL STATIC "rm_conv_oaconvolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_oaconvolve_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE-F32
               BY VALUE NSCR BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "oacorrelate f32" TO LABEL-T
           CALL STATIC "rm_conv_oacorrelate" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_oacorrelate_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE-F32
               BY VALUE NSCR BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "convolve_auto f32" TO LABEL-T
           CALL STATIC "rm_conv_convolve_auto" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_convolve_auto_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE-F32
               BY VALUE NSCR BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "correlate_auto f32" TO LABEL-T
           CALL STATIC "rm_conv_correlate_auto" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_correlate_auto_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               MODE-I BY REFERENCE RM-CONV-SCRATCH-TABLE-F32
               BY VALUE NSCR BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> circular forms
           PERFORM CLEAR-OUT
           MOVE "circular_convolve f32" TO LABEL-T
           CALL STATIC "rm_conv_circular_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_circular_convolve_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "circular_correlate f32" TO LABEL-T
           CALL STATIC "rm_conv_circular_correlate" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_circular_correlate_f32" USING
               BY REFERENCE XFS BY VALUE NX BY REFERENCE KFS BY VALUE NK
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> 2-D circular forms: 2 rows of 4 samples, kernel 1 row of 3
           MOVE 2 TO ROWS-N
           MOVE 1 TO N1
           PERFORM CLEAR-OUT
           MOVE "circular_convolve_2d f32" TO LABEL-T
           CALL STATIC "rm_conv_circular_convolve_2d" USING
               BY REFERENCE XS BY VALUE NX ROWS-N
               BY REFERENCE KS BY VALUE NK N1
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_circular_convolve_2d_f32" USING
               BY REFERENCE XFS BY VALUE NX ROWS-N
               BY REFERENCE KFS BY VALUE NK N1
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "circular_correlate_2d f32" TO LABEL-T
           CALL STATIC "rm_conv_circular_correlate_2d" USING
               BY REFERENCE XS BY VALUE NX ROWS-N
               BY REFERENCE KS BY VALUE NK N1
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_circular_correlate_2d_f32" USING
               BY REFERENCE XFS BY VALUE NX ROWS-N
               BY REFERENCE KFS BY VALUE NK N1
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> batch and axis forms
           PERFORM CLEAR-OUT
           MOVE "convolve_batch f32" TO LABEL-T
           CALL STATIC "rm_conv_convolve_batch" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE LENS-T BY VALUE NLENS
               BY REFERENCE KS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_convolve_batch_f32" USING
               BY REFERENCE XFS BY VALUE NX
               BY REFERENCE LENS-T BY VALUE NLENS
               BY REFERENCE KFS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "correlate_batch f32" TO LABEL-T
           CALL STATIC "rm_conv_correlate_batch" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE LENS-T BY VALUE NLENS
               BY REFERENCE KS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_correlate_batch_f32" USING
               BY REFERENCE XFS BY VALUE NX
               BY REFERENCE LENS-T BY VALUE NLENS
               BY REFERENCE KFS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "convolve_axis f32" TO LABEL-T
           CALL STATIC "rm_conv_convolve_axis" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE SHAPE-T BY VALUE AXIS-N
               BY REFERENCE KS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE LANE-D BY VALUE NLANE
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_convolve_axis_f32" USING
               BY REFERENCE XFS BY VALUE NX
               BY REFERENCE SHAPE-T BY VALUE AXIS-N
               BY REFERENCE KFS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE LANE-F BY VALUE NLANE
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "correlate_axis f32" TO LABEL-T
           CALL STATIC "rm_conv_correlate_axis" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE SHAPE-T BY VALUE AXIS-N
               BY REFERENCE KS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE LANE-D BY VALUE NLANE
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_correlate_axis_f32" USING
               BY REFERENCE XFS BY VALUE NX
               BY REFERENCE SHAPE-T BY VALUE AXIS-N
               BY REFERENCE KFS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE LANE-F BY VALUE NLANE
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> streaming forms (history of nk - 1 = 2 values, start at zero)
           PERFORM CLEAR-OUT
           MOVE 0 TO HDV (1) HDV (2) HFV (1) HFV (2)
           MOVE "overlap_save f32" TO LABEL-T
           CALL STATIC "rm_conv_overlap_save" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE KS BY VALUE NK BLOCK-N
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE HD BY VALUE NHIST
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_overlap_save_f32" USING
               BY REFERENCE XFS BY VALUE NX
               BY REFERENCE KFS BY VALUE NK BLOCK-N
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE HF BY VALUE NHIST
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE 0 TO HDV (1) HDV (2) HFV (1) HFV (2)
           MOVE "direct_fir f32" TO LABEL-T
           CALL STATIC "rm_conv_direct_fir" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE KS BY VALUE NK
               BY REFERENCE HD BY VALUE NHIST
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_direct_fir_f32" USING
               BY REFERENCE XFS BY VALUE NX
               BY REFERENCE KFS BY VALUE NK
               BY REFERENCE HF BY VALUE NHIST
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> deconvolution forms
           PERFORM CLEAR-OUT
           MOVE "wiener_deconvolve f32" TO LABEL-T
           CALL STATIC "rm_conv_wiener_deconvolve" USING
               BY REFERENCE YS BY VALUE NX
               BY REFERENCE KS BY VALUE NK SNR-D
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_wiener_deconvolve_f32_cob" USING
               BY REFERENCE YFS BY VALUE NX
               BY REFERENCE KFS BY VALUE NK SNR-F
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "wiener_deconvolve_nsr f32" TO LABEL-T
           CALL STATIC "rm_conv_wiener_deconvolve_nsr" USING
               BY REFERENCE YS BY VALUE NX
               BY REFERENCE KS BY VALUE NK
               BY REFERENCE NSRS BY VALUE NNSR
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_wiener_deconvolve_nsr_f32" USING
               BY REFERENCE YFS BY VALUE NX
               BY REFERENCE KFS BY VALUE NK
               BY REFERENCE NSRFS BY VALUE NNSR
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
           PERFORM CLEAR-OUT
           MOVE "richardson_lucy f32" TO LABEL-T
           CALL STATIC "rm_conv_richardson_lucy" USING
               BY REFERENCE YS BY VALUE NX
               BY REFERENCE KS BY VALUE NK ITER
               BY REFERENCE LANE-D BY VALUE NLANE
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_richardson_lucy_f32" USING
               BY REFERENCE YFS BY VALUE NX
               BY REFERENCE KFS BY VALUE NK ITER
               BY REFERENCE LANE-F BY VALUE NLANE
               BY REFERENCE OFL BY VALUE NOUT
               BY REFERENCE WF RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-TWINS
      *> tikhonov_gcv returns one double (or float) value
           ADD 1 TO CHECKS
           CALL STATIC "rm_conv_tikhonov_gcv" USING
               BY REFERENCE YS BY VALUE NX
               BY REFERENCE KS BY VALUE NK LAMBDA-D
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE GCV-D RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_tikhonov_gcv_f32_cob" USING
               BY REFERENCE YFS BY VALUE NX
               BY REFERENCE KFS BY VALUE NK LAMBDA-F
               BY REFERENCE RM-CONV-SCRATCH-TABLE-F32 BY VALUE NSCR
               BY REFERENCE GCV-F RM-CONV-DETAIL RETURNING RC2
           COMPUTE DIFF = FUNCTION ABS(GCV-D - GCV-F)
           COMPUTE TOL = 1.0E-3 * (1.0 + FUNCTION ABS(GCV-D))
           IF RC NOT = 0 OR RC2 NOT = 0 OR DIFF > TOL
               DISPLAY "FAIL tikhonov_gcv " RC " " RC2 " " GCV-D " "
                   GCV-F
               ADD 1 TO FAILS
           END-IF.
      *> Checks of one function against the result of another C call.
       TEST-RELATIONS.
           MOVE RM-CONV-MODE-FULL TO MODE-I
      *> batch = the convolve of each signal, one after the other
           PERFORM CLEAR-OUT
           MOVE "convolve_batch = convolve" TO LABEL-T
           CALL STATIC "rm_conv_convolve_batch" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE LENS-T BY VALUE NLENS
               BY REFERENCE KS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           MOVE 2 TO N1
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XS BY VALUE N1 BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OE BY VALUE NOUT
               BY REFERENCE W1 RM-CONV-DETAIL RETURNING RC2
           MOVE 6 TO N2
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XV (3) BY VALUE N2
               BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OE2 BY VALUE NOUT
               BY REFERENCE W2 RM-CONV-DETAIL RETURNING RC
      *> join the two results: OE(1..W1) then OE2(1..W2)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > W2
               COMPUTE CNT = W1 + I
               MOVE OE2V (I) TO OEV (CNT)
           END-PERFORM
           COMPUTE W1 = W1 + W2
           MOVE 0 TO RC2
           PERFORM CMP-EXPECT
      *> axis along a single row = convolve of that row
           PERFORM CLEAR-OUT
           MOVE "convolve_axis = convolve" TO LABEL-T
           CALL STATIC "rm_conv_convolve_axis" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE SHAPE-T BY VALUE AXIS-N
               BY REFERENCE KS BY VALUE NK MODE-I
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE LANE-D BY VALUE NLANE
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OE BY VALUE NOUT
               BY REFERENCE W1 RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-EXPECT
      *> 2-D circular with one row = 1-D circular
           PERFORM CLEAR-OUT
           MOVE "circular_convolve_2d = 1d" TO LABEL-T
           MOVE 1 TO ROWS-N
           MOVE 1 TO N1
           CALL STATIC "rm_conv_circular_convolve_2d" USING
               BY REFERENCE XS BY VALUE NX ROWS-N
               BY REFERENCE KS BY VALUE NK N1
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_circular_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               BY REFERENCE OE BY VALUE NOUT
               BY REFERENCE W1 RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-EXPECT
      *> wiener with an nsr array of 1/snr = wiener with snr
           PERFORM CLEAR-OUT
           MOVE "wiener_nsr = wiener" TO LABEL-T
           CALL STATIC "rm_conv_wiener_deconvolve_nsr" USING
               BY REFERENCE YS BY VALUE NX
               BY REFERENCE KS BY VALUE NK
               BY REFERENCE NSRS BY VALUE NNSR
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_wiener_deconvolve" USING
               BY REFERENCE YS BY VALUE NX
               BY REFERENCE KS BY VALUE NK SNR-D
               BY REFERENCE RM-CONV-SCRATCH-TABLE BY VALUE NSCR
               BY REFERENCE OE BY VALUE NOUT
               BY REFERENCE W1 RM-CONV-DETAIL RETURNING RC2
           PERFORM CMP-EXPECT
      *> direct_fir from a zero history = first nx values of convolve
           PERFORM CLEAR-OUT
           MOVE "direct_fir = convolve" TO LABEL-T
           MOVE 0 TO HDV (1) HDV (2)
           CALL STATIC "rm_conv_direct_fir" USING
               BY REFERENCE XS BY VALUE NX
               BY REFERENCE KS BY VALUE NK
               BY REFERENCE HD BY VALUE NHIST
               BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OE BY VALUE NOUT
               BY REFERENCE W1 RM-CONV-DETAIL RETURNING RC2
           MOVE WD TO W1
           PERFORM CMP-EXPECT.
       TEST-ERRORS.
      *> input the library rejects: empty kernel, short output, null
      *> pointer. Each call returns a status; the program goes on.
           PERFORM CLEAR-OUT
           MOVE 0 TO N1
           MOVE RM-CONV-MODE-FULL TO MODE-I
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE N1
               MODE-I BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           ADD 1 TO CHECKS
           IF FUNCTION MOD(RC, 256) NOT = RM-CONV-INVALID-INPUT
               DISPLAY "FAIL empty kernel status " RC
               ADD 1 TO FAILS
           END-IF
           ADD 1 TO CHECKS
           IF RM-DETAIL-FIELD = SPACES
               DISPLAY "FAIL detail field " RM-DETAIL-FIELD
               ADD 1 TO FAILS
           END-IF
           ADD 1 TO CHECKS
           IF RM-DETAIL-REASON = SPACES
               DISPLAY "FAIL detail reason is empty"
               ADD 1 TO FAILS
           END-IF
           MOVE 2 TO N1
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE XS BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OD BY VALUE N1
               BY REFERENCE WD BY VALUE NULL-PTR RETURNING RC
           ADD 1 TO CHECKS
           IF RC = 0
               DISPLAY "FAIL short output gave status 0"
               ADD 1 TO FAILS
           END-IF
           CALL STATIC "rm_conv_convolve" USING
               BY VALUE NULL-PTR BY VALUE NX BY REFERENCE KS BY VALUE NK
               MODE-I BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           ADD 1 TO CHECKS
           IF FUNCTION MOD(RC, 256) NOT = RM-CONV-NULL-POINTER
               DISPLAY "FAIL null pointer status " RC
               ADD 1 TO FAILS
           END-IF
           MOVE 2 TO MODE-I
           CALL STATIC "rm_conv_convolve" USING
               BY REFERENCE KS BY VALUE NK BY REFERENCE XS BY VALUE NX
               MODE-I BY REFERENCE OD BY VALUE NOUT
               BY REFERENCE WD RM-CONV-DETAIL RETURNING RC
           ADD 1 TO CHECKS
           IF FUNCTION MOD(RC, 256) NOT = RM-CONV-INVALID-INPUT
               DISPLAY "FAIL valid mode with a short signal " RC
               ADD 1 TO FAILS
           END-IF
           DISPLAY "errors: the process is still running".
       TEST-TEXT.
           CALL STATIC "rm_conv_error_kind" USING
               BY VALUE 259 RETURNING KIND-OUT
           ADD 1 TO CHECKS
           IF KIND-OUT NOT = RM-CONV-NULL-POINTER
               DISPLAY "FAIL error_kind " KIND-OUT
               ADD 1 TO FAILS
           END-IF
           CALL STATIC "rm_conv_error_kind_name" USING
               BY VALUE 1 RETURNING NAME-PTR
           SET ADDRESS OF STATIC-TEXT TO NAME-PTR
           MOVE SPACES TO NAME-TEXT
           UNSTRING STATIC-TEXT DELIMITED BY X"00" INTO NAME-TEXT
           ADD 1 TO CHECKS
           IF NAME-TEXT = SPACES
               DISPLAY "FAIL error_kind_name is empty"
               ADD 1 TO FAILS
           ELSE
               DISPLAY "kind 1 is named " FUNCTION TRIM(NAME-TEXT)
           END-IF
           CALL STATIC "rm_conv_version" RETURNING VER-PTR
           SET ADDRESS OF STATIC-TEXT TO VER-PTR
           MOVE SPACES TO NAME-TEXT
           UNSTRING STATIC-TEXT DELIMITED BY X"00" INTO NAME-TEXT
           ADD 1 TO CHECKS
           IF NAME-TEXT = SPACES
               DISPLAY "FAIL version is empty"
               ADD 1 TO FAILS
           ELSE
               DISPLAY "version " FUNCTION TRIM(NAME-TEXT)
           END-IF.
