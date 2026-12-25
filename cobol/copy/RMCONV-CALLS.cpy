      *> C ABI call paragraphs; copyright (c) 2026 Kevin J. Rice.
       rm-conv-fft-len.
           CALL STATIC "rm_conv_fft_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fft-len-f32.
           CALL STATIC "rm_conv_fft_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fft-scratch-len.
           CALL STATIC "rm_conv_fft_scratch_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fft-scratch-len-f32.
           CALL STATIC "rm_conv_fft_scratch_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oa-block-len.
           CALL STATIC "rm_conv_oa_block_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oa-block-len-f32.
           CALL STATIC "rm_conv_oa_block_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oa-scratch-len.
           CALL STATIC "rm_conv_oa_scratch_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oa-scratch-len-f32.
           CALL STATIC "rm_conv_oa_scratch_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-stream-scratch-len.
           CALL STATIC "rm_conv_stream_scratch_len" USING
               BY VALUE RM-nk
               BY VALUE RM-block
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-stream-scratch-len-f32.
           CALL STATIC "rm_conv_stream_scratch_len_f32" USING
               BY VALUE RM-nk
               BY VALUE RM-block
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-scratch-len.
           CALL STATIC "rm_conv_wiener_scratch_len" USING
               BY VALUE RM-ny
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-scratch-len-f32.
           CALL STATIC "rm_conv_wiener_scratch_len_f32" USING
               BY VALUE RM-ny
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve.
           CALL STATIC "rm_conv_circular_convolve" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-f32.
           CALL STATIC "rm_conv_circular_convolve_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-correlate.
           CALL STATIC "rm_conv_circular_correlate" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-correlate-f32.
           CALL STATIC "rm_conv_circular_correlate_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-2d.
           CALL STATIC "rm_conv_circular_convolve_2d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-rows
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-rows
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-2d-f32.
           CALL STATIC "rm_conv_circular_convolve_2d_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-rows
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-rows
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-correlate-2d.
           CALL STATIC "rm_conv_circular_correlate_2d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-rows
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-rows
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-correlate-2d-f32.
           CALL STATIC "rm_conv_circular_correlate_2d_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-rows
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-rows
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve.
           CALL STATIC "rm_conv_convolve" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-f32.
           CALL STATIC "rm_conv_convolve_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate.
           CALL STATIC "rm_conv_correlate" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-f32.
           CALL STATIC "rm_conv_correlate_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftconvolve.
           CALL STATIC "rm_conv_fftconvolve" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftconvolve-f32.
           CALL STATIC "rm_conv_fftconvolve_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftcorrelate.
           CALL STATIC "rm_conv_fftcorrelate" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftcorrelate-f32.
           CALL STATIC "rm_conv_fftcorrelate_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-output-len.
           CALL STATIC "rm_conv_output_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-output-len-f32.
           CALL STATIC "rm_conv_output_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-method-cost.
           CALL STATIC "rm_conv_method_cost" USING
               BY VALUE RM-method
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-complex
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-method-cost-f32.
           CALL STATIC "rm_conv_method_cost_f32" USING
               BY VALUE RM-method
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-complex
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-choose-method.
           CALL STATIC "rm_conv_choose_method" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-complex
               BY VALUE RM-finite
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-choose-method-f32.
           CALL STATIC "rm_conv_choose_method_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-complex
               BY VALUE RM-finite
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oaconvolve.
           CALL STATIC "rm_conv_oaconvolve" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oaconvolve-f32.
           CALL STATIC "rm_conv_oaconvolve_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oacorrelate.
           CALL STATIC "rm_conv_oacorrelate" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oacorrelate-f32.
           CALL STATIC "rm_conv_oacorrelate_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-auto.
           CALL STATIC "rm_conv_convolve_auto" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-auto-f32.
           CALL STATIC "rm_conv_convolve_auto_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-auto.
           CALL STATIC "rm_conv_correlate_auto" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-auto-f32.
           CALL STATIC "rm_conv_correlate_auto_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-batch.
           CALL STATIC "rm_conv_convolve_batch" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-lens
               BY VALUE RM-nlens
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-batch-f32.
           CALL STATIC "rm_conv_convolve_batch_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-lens
               BY VALUE RM-nlens
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-batch.
           CALL STATIC "rm_conv_correlate_batch" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-lens
               BY VALUE RM-nlens
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-batch-f32.
           CALL STATIC "rm_conv_correlate_batch_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-lens
               BY VALUE RM-nlens
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-axis.
           CALL STATIC "rm_conv_convolve_axis" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-axis
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-lane
               BY VALUE RM-nlane
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-axis-f32.
           CALL STATIC "rm_conv_convolve_axis_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-axis
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-lane
               BY VALUE RM-nlane
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-axis.
           CALL STATIC "rm_conv_correlate_axis" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-axis
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-lane
               BY VALUE RM-nlane
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-axis-f32.
           CALL STATIC "rm_conv_correlate_axis_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-axis
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-lane
               BY VALUE RM-nlane
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-overlap-save.
           CALL STATIC "rm_conv_overlap_save" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-block
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-history
               BY VALUE RM-nhistory
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-overlap-save-f32.
           CALL STATIC "rm_conv_overlap_save_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-block
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-history
               BY VALUE RM-nhistory
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-direct-fir.
           CALL STATIC "rm_conv_direct_fir" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-history
               BY VALUE RM-nhistory
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-direct-fir-f32.
           CALL STATIC "rm_conv_direct_fir_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-history
               BY VALUE RM-nhistory
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve.
           CALL STATIC "rm_conv_wiener_deconvolve" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-snr
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-f32.
           CALL STATIC "rm_conv_wiener_deconvolve_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-snr-f32
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-nsr.
           CALL STATIC "rm_conv_wiener_deconvolve_nsr" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-nsr
               BY VALUE RM-nnsr
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-nsr-f32.
           CALL STATIC "rm_conv_wiener_deconvolve_nsr_f32" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-nsr
               BY VALUE RM-nnsr
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-gcv.
           CALL STATIC "rm_conv_tikhonov_gcv" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-lambda
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-gcv-f32.
           CALL STATIC "rm_conv_tikhonov_gcv_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-lambda-f32
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-richardson-lucy.
           CALL STATIC "rm_conv_richardson_lucy" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-iterations
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-richardson-lucy-f32.
           CALL STATIC "rm_conv_richardson_lucy_f32" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-iterations
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-u-work-len.
           CALL STATIC "rm_conv_u_work_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-u-work-len-f32.
           CALL STATIC "rm_conv_u_work_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-mode
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-u.
           CALL STATIC "rm_conv_convolve_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-u-f32.
           CALL STATIC "rm_conv_convolve_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-u.
           CALL STATIC "rm_conv_correlate_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-correlate-u-f32.
           CALL STATIC "rm_conv_correlate_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftconvolve-u.
           CALL STATIC "rm_conv_fftconvolve_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftconvolve-u-f32.
           CALL STATIC "rm_conv_fftconvolve_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftcorrelate-u.
           CALL STATIC "rm_conv_fftcorrelate_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-fftcorrelate-u-f32.
           CALL STATIC "rm_conv_fftcorrelate_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oaconvolve-u.
           CALL STATIC "rm_conv_oaconvolve_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oaconvolve-u-f32.
           CALL STATIC "rm_conv_oaconvolve_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oacorrelate-u.
           CALL STATIC "rm_conv_oacorrelate_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-oacorrelate-u-f32.
           CALL STATIC "rm_conv_oacorrelate_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-u.
           CALL STATIC "rm_conv_circular_convolve_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-u-f32.
           CALL STATIC "rm_conv_circular_convolve_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-correlate-u.
           CALL STATIC "rm_conv_circular_correlate_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-correlate-u-f32.
           CALL STATIC "rm_conv_circular_correlate_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-u.
           CALL STATIC "rm_conv_wiener_deconvolve_u" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-snr
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-u-f32.
           CALL STATIC "rm_conv_wiener_deconvolve_u_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-snr-f32
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-nsr-u.
           CALL STATIC "rm_conv_wiener_deconvolve_nsr_u" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-nsr
               BY VALUE RM-nnsr
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-wiener-deconvolve-nsr-u-f32.
           CALL STATIC "rm_conv_wiener_deconvolve_nsr_u_f32" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-nsr
               BY VALUE RM-nnsr
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-lcurve-u.
           CALL STATIC "rm_conv_tikhonov_lcurve_u" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-lambda-ref
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-lcurve-u-f32.
           CALL STATIC "rm_conv_tikhonov_lcurve_u_f32" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-lambda-ref
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-lcurve.
           CALL STATIC "rm_conv_tikhonov_lcurve" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-lambda-ref
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-lcurve-f32.
           CALL STATIC "rm_conv_tikhonov_lcurve_f32" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-lambda-ref
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-gcv-u.
           CALL STATIC "rm_conv_tikhonov_gcv_u" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-lambda
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-score
               BY VALUE RM-score-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-tikhonov-gcv-u-f32.
           CALL STATIC "rm_conv_tikhonov_gcv_u_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-lambda-f32
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-score
               BY VALUE RM-score-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-output-len-3d.
           CALL STATIC "rm_conv_output_len_3d" USING
               BY VALUE RM-shape
               BY VALUE RM-k-shape
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-output-len-3d-f32.
           CALL STATIC "rm_conv_output_len_3d_f32" USING
               BY VALUE RM-shape
               BY VALUE RM-k-shape
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-u3-work-len.
           CALL STATIC "rm_conv_u3_work_len" USING
               BY VALUE RM-shape
               BY VALUE RM-k-shape
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-u3-work-len-f32.
           CALL STATIC "rm_conv_u3_work_len_f32" USING
               BY VALUE RM-shape
               BY VALUE RM-k-shape
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-3d.
           CALL STATIC "rm_conv_circular_convolve_3d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-shape
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-circular-convolve-3d-f32.
           CALL STATIC "rm_conv_circular_convolve_3d_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-shape
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-3d.
           CALL STATIC "rm_conv_convolve_3d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-shape
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-3d-f32.
           CALL STATIC "rm_conv_convolve_3d_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-shape
               BY VALUE RM-mode
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-3d-u.
           CALL STATIC "rm_conv_convolve_3d_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-shape
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-3d-u-f32.
           CALL STATIC "rm_conv_convolve_3d_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-k-shape
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-std-dev-k
               BY VALUE RM-nstd-dev-k
               BY VALUE RM-mode
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-exact-scratch-len.
           CALL STATIC "rm_conv_exact_scratch_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nk
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-convolve-exact.
           CALL STATIC "rm_conv_convolve_exact" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-k
               BY VALUE RM-nk
               BY VALUE RM-scratch
               BY VALUE RM-nscratch
               BY VALUE RM-out-lo
               BY VALUE RM-out-hi
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-error-kind.
           CALL STATIC "rm_conv_error_kind" USING
               BY VALUE RM-code
               RETURNING RM-STATUS.
       rm-conv-error-kind-name.
           CALL STATIC "rm_conv_error_kind_name" USING
               BY VALUE RM-code
               RETURNING RM-TEXT.
       rm-conv-version.
           CALL STATIC "rm_conv_version"
               RETURNING RM-TEXT.
      *> baseline and peaks (generated by tools/gen_baseline_peaks_cobol.py)
       rm-conv-baseline-asls-work-len.
           CALL STATIC "rm_conv_baseline_asls_work_len" USING
               BY VALUE RM-n
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-asls-work-len-f32.
           CALL STATIC "rm_conv_baseline_asls_work_len_f32" USING
               BY VALUE RM-n
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-two-ranges.
           CALL STATIC "rm_conv_baseline_two_ranges" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-left
               BY VALUE RM-right
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-two-ranges-f32.
           CALL STATIC "rm_conv_baseline_two_ranges_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-left
               BY VALUE RM-right
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-polynomial.
           CALL STATIC "rm_conv_baseline_polynomial" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-degree
               BY VALUE RM-clips
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-polynomial-f32.
           CALL STATIC "rm_conv_baseline_polynomial_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-degree
               BY VALUE RM-clips
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-asls.
           CALL STATIC "rm_conv_baseline_asls" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-lambda
               BY VALUE RM-p
               BY VALUE RM-max-iter
               BY VALUE RM-tol
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-asls-f32.
           CALL STATIC "rm_conv_baseline_asls_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-lambda-f32
               BY VALUE RM-p-f32
               BY VALUE RM-max-iter
               BY VALUE RM-tol-f32
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-blank.
           CALL STATIC "rm_conv_baseline_blank" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-blank
               BY VALUE RM-nblank
               BY VALUE RM-scale
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-blank-f32.
           CALL STATIC "rm_conv_baseline_blank_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-blank
               BY VALUE RM-nblank
               BY VALUE RM-scale-f32
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-blank-u.
           CALL STATIC "rm_conv_baseline_blank_u" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-blank
               BY VALUE RM-nblank
               BY VALUE RM-scale
               BY VALUE RM-std-y
               BY VALUE RM-nstd-y
               BY VALUE RM-std-blank
               BY VALUE RM-nstd-blank
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-baseline-blank-u-f32.
           CALL STATIC "rm_conv_baseline_blank_u_f32_cob" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-blank
               BY VALUE RM-nblank
               BY VALUE RM-scale-f32
               BY VALUE RM-std-y
               BY VALUE RM-nstd-y
               BY VALUE RM-std-blank
               BY VALUE RM-nstd-blank
               BY VALUE RM-baseline
               BY VALUE RM-nbaseline
               BY VALUE RM-corrected
               BY VALUE RM-ncorrected
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-find-peaks-work-len.
           CALL STATIC "rm_conv_find_peaks_work_len" USING
               BY VALUE RM-n
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-find-peaks-work-len-f32.
           CALL STATIC "rm_conv_find_peaks_work_len_f32" USING
               BY VALUE RM-n
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-find-peaks.
           CALL STATIC "rm_conv_find_peaks" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-limits
               BY VALUE RM-peaks
               BY VALUE RM-npeaks
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-find-peaks-f32.
           CALL STATIC "rm_conv_find_peaks_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-limits
               BY VALUE RM-peaks
               BY VALUE RM-npeaks
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area.
           CALL STATIC "rm_conv_peak_area" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-lo
               BY VALUE RM-hi
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-f32.
           CALL STATIC "rm_conv_peak_area_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-lo-f32
               BY VALUE RM-hi-f32
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-baseline.
           CALL STATIC "rm_conv_peak_area_baseline" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-lo
               BY VALUE RM-hi
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-baseline-f32.
           CALL STATIC "rm_conv_peak_area_baseline_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-lo-f32
               BY VALUE RM-hi-f32
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-u.
           CALL STATIC "rm_conv_peak_area_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-std-y
               BY VALUE RM-nstd-y
               BY VALUE RM-lo
               BY VALUE RM-hi
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-u-f32.
           CALL STATIC "rm_conv_peak_area_u_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-std-y
               BY VALUE RM-nstd-y
               BY VALUE RM-lo-f32
               BY VALUE RM-hi-f32
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-baseline-u.
           CALL STATIC "rm_conv_peak_area_baseline_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-std-y
               BY VALUE RM-nstd-y
               BY VALUE RM-lo
               BY VALUE RM-hi
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-area-baseline-u-f32.
           CALL STATIC "rm_conv_peak_area_baseline_u_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-std-y
               BY VALUE RM-nstd-y
               BY VALUE RM-lo-f32
               BY VALUE RM-hi-f32
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-resolution.
           CALL STATIC "rm_conv_peak_resolution" USING
               BY VALUE RM-a
               BY VALUE RM-b
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-resolution-f32.
           CALL STATIC "rm_conv_peak_resolution_f32" USING
               BY VALUE RM-a
               BY VALUE RM-b
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-resolution-u.
           CALL STATIC "rm_conv_peak_resolution_u" USING
               BY VALUE RM-a
               BY VALUE RM-b
               BY VALUE RM-std-position
               BY VALUE RM-std-width
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-resolution-u-f32.
           CALL STATIC "rm_conv_peak_resolution_u_f32" USING
               BY VALUE RM-a
               BY VALUE RM-b
               BY VALUE RM-std-position
               BY VALUE RM-std-width
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-noise-std.
           CALL STATIC "rm_conv_noise_std" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-noise-std-f32.
           CALL STATIC "rm_conv_noise_std_f32" USING
               BY VALUE RM-y
               BY VALUE RM-ny
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-snr.
           CALL STATIC "rm_conv_peak_snr" USING
               BY VALUE RM-peak
               BY VALUE RM-noise
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-snr-f32.
           CALL STATIC "rm_conv_peak_snr_f32_cob" USING
               BY VALUE RM-peak
               BY VALUE RM-noise-f32
               BY VALUE RM-value
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-snr-u.
           CALL STATIC "rm_conv_peak_snr_u" USING
               BY VALUE RM-peak
               BY VALUE RM-noise
               BY VALUE RM-std-prominence
               BY VALUE RM-std-noise
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-peak-snr-u-f32.
           CALL STATIC "rm_conv_peak_snr_u_f32_cob" USING
               BY VALUE RM-peak
               BY VALUE RM-noise-f32
               BY VALUE RM-std-prominence-f32
               BY VALUE RM-std-noise-f32
               BY VALUE RM-value
               BY VALUE RM-out-std
               BY VALUE RM-detail
               RETURNING RM-STATUS.
      *> resampling and smoothing (generated by tools/gen_resample_lang.py)
       rm-conv-upfirdn-len.
           CALL STATIC "rm_conv_upfirdn_len" USING
               BY VALUE RM-nx
               BY VALUE RM-nh
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-upfirdn-len-f32.
           CALL STATIC "rm_conv_upfirdn_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-nh
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-len.
           CALL STATIC "rm_conv_resample_poly_len" USING
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-len-f32.
           CALL STATIC "rm_conv_resample_poly_len_f32" USING
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-kaiser-filter-len.
           CALL STATIC "rm_conv_kaiser_filter_len" USING
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-half-width
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-kaiser-filter-len-f32.
           CALL STATIC "rm_conv_kaiser_filter_len_f32" USING
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-half-width
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-upfirdn.
           CALL STATIC "rm_conv_upfirdn" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-upfirdn-f32.
           CALL STATIC "rm_conv_upfirdn_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-upfirdn-u.
           CALL STATIC "rm_conv_upfirdn_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-upfirdn-u-f32.
           CALL STATIC "rm_conv_upfirdn_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-kaiser-lowpass.
           CALL STATIC "rm_conv_kaiser_lowpass" USING
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-half-width
               BY VALUE RM-beta
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-kaiser-lowpass-f32.
           CALL STATIC "rm_conv_kaiser_lowpass_f32_cob" USING
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-half-width
               BY VALUE RM-beta-f32
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly.
           CALL STATIC "rm_conv_resample_poly" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-f32.
           CALL STATIC "rm_conv_resample_poly_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-u.
           CALL STATIC "rm_conv_resample_poly_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-u-f32.
           CALL STATIC "rm_conv_resample_poly_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-h
               BY VALUE RM-nh
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-kaiser.
           CALL STATIC "rm_conv_resample_poly_kaiser" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-half-width
               BY VALUE RM-beta
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-filter
               BY VALUE RM-nfilter
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-poly-kaiser-f32.
           CALL STATIC "rm_conv_resample_poly_kaiser_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-up
               BY VALUE RM-down
               BY VALUE RM-half-width
               BY VALUE RM-beta-f32
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-filter
               BY VALUE RM-nfilter
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-fourier.
           CALL STATIC "rm_conv_resample_fourier" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-fourier-f32.
           CALL STATIC "rm_conv_resample_fourier_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-fourier-u.
           CALL STATIC "rm_conv_resample_fourier_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-resample-fourier-u-f32.
           CALL STATIC "rm_conv_resample_fourier_u_f32" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-coeffs-work-len.
           CALL STATIC "rm_conv_savgol_coeffs_work_len" USING
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-coeffs-work-len-f32.
           CALL STATIC "rm_conv_savgol_coeffs_work_len_f32" USING
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-filter-work-len.
           CALL STATIC "rm_conv_savgol_filter_work_len" USING
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-filter-work-len-f32.
           CALL STATIC "rm_conv_savgol_filter_work_len_f32" USING
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-kernel-len.
           CALL STATIC "rm_conv_gaussian_kernel_len" USING
               BY VALUE RM-sigma
               BY VALUE RM-truncate
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-kernel-len-f32.
           CALL STATIC "rm_conv_gaussian_kernel_len_f32_cob" USING
               BY VALUE RM-sigma-f32
               BY VALUE RM-truncate-f32
               BY VALUE RM-out
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-coeffs.
           CALL STATIC "rm_conv_savgol_coeffs" USING
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-deriv
               BY VALUE RM-delta
               BY VALUE RM-coeffs
               BY VALUE RM-ncoeffs
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-coeffs-f32.
           CALL STATIC "rm_conv_savgol_coeffs_f32_cob" USING
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-deriv
               BY VALUE RM-delta-f32
               BY VALUE RM-coeffs
               BY VALUE RM-ncoeffs
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-filter.
           CALL STATIC "rm_conv_savgol_filter" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-deriv
               BY VALUE RM-delta
               BY VALUE RM-edge
               BY VALUE RM-cval
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-filter-f32.
           CALL STATIC "rm_conv_savgol_filter_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-deriv
               BY VALUE RM-delta-f32
               BY VALUE RM-edge
               BY VALUE RM-cval-f32
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-filter-u.
           CALL STATIC "rm_conv_savgol_filter_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-deriv
               BY VALUE RM-delta
               BY VALUE RM-edge
               BY VALUE RM-cval
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-savgol-filter-u-f32.
           CALL STATIC "rm_conv_savgol_filter_u_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-window
               BY VALUE RM-degree
               BY VALUE RM-deriv
               BY VALUE RM-delta-f32
               BY VALUE RM-edge
               BY VALUE RM-cval-f32
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-kernel.
           CALL STATIC "rm_conv_gaussian_kernel" USING
               BY VALUE RM-sigma
               BY VALUE RM-order
               BY VALUE RM-truncate
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-kernel-f32.
           CALL STATIC "rm_conv_gaussian_kernel_f32_cob" USING
               BY VALUE RM-sigma-f32
               BY VALUE RM-order
               BY VALUE RM-truncate-f32
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-1d.
           CALL STATIC "rm_conv_gaussian_filter_1d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-sigma
               BY VALUE RM-order
               BY VALUE RM-truncate
               BY VALUE RM-edge
               BY VALUE RM-cval
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-1d-f32.
           CALL STATIC "rm_conv_gaussian_filter_1d_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-sigma-f32
               BY VALUE RM-order
               BY VALUE RM-truncate-f32
               BY VALUE RM-edge
               BY VALUE RM-cval-f32
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-1d-u.
           CALL STATIC "rm_conv_gaussian_filter_1d_u" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-sigma
               BY VALUE RM-order
               BY VALUE RM-truncate
               BY VALUE RM-edge
               BY VALUE RM-cval
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-1d-u-f32.
           CALL STATIC "rm_conv_gaussian_filter_1d_u_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-sigma-f32
               BY VALUE RM-order
               BY VALUE RM-truncate-f32
               BY VALUE RM-edge
               BY VALUE RM-cval-f32
               BY VALUE RM-std-dev
               BY VALUE RM-nstd-dev
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-out-std
               BY VALUE RM-nout-std
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-2d.
           CALL STATIC "rm_conv_gaussian_filter_2d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-sigmas
               BY VALUE RM-orders
               BY VALUE RM-truncate
               BY VALUE RM-edge
               BY VALUE RM-cval
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-2d-f32.
           CALL STATIC "rm_conv_gaussian_filter_2d_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-sigmas
               BY VALUE RM-orders
               BY VALUE RM-truncate-f32
               BY VALUE RM-edge
               BY VALUE RM-cval-f32
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-3d.
           CALL STATIC "rm_conv_gaussian_filter_3d" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-sigmas
               BY VALUE RM-orders
               BY VALUE RM-truncate
               BY VALUE RM-edge
               BY VALUE RM-cval
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
       rm-conv-gaussian-filter-3d-f32.
           CALL STATIC "rm_conv_gaussian_filter_3d_f32_cob" USING
               BY VALUE RM-x
               BY VALUE RM-nx
               BY VALUE RM-shape
               BY VALUE RM-sigmas
               BY VALUE RM-orders
               BY VALUE RM-truncate-f32
               BY VALUE RM-edge
               BY VALUE RM-cval-f32
               BY VALUE RM-kernel
               BY VALUE RM-nkernel
               BY VALUE RM-work
               BY VALUE RM-nwork
               BY VALUE RM-out
               BY VALUE RM-nout
               BY VALUE RM-written
               BY VALUE RM-detail
               RETURNING RM-STATUS.
