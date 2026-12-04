UDF(output_len, OUTPUT_LEN, LEN3, "Return the output length in samples for mode 0 full, 1 same, 2 valid.")
UDF(fft_len, FFT_LEN, LEN2, "Return the smallest power of two at least nx + nk - 1 (samples).")
UDF(fft_scratch_len, FFT_SCRATCH_LEN, LEN2, "Return the FFT scratch length, 2 L + L / 2 for L = fft_len(nx, nk) (complex values).")
UDF(oa_block_len, OA_BLOCK_LEN, LEN2, "Return the overlap-add FFT length, min(fft_len(nx, nk), next power of two of 8 nk) (samples).")
