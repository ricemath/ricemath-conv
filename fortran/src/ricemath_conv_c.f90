! C ABI declarations; copyright (c) 2026 Kevin J. Rice.
module ricemath_conv_c
  use, intrinsic :: iso_c_binding
  implicit none
  type, bind(C) :: rm_detail
    integer(c_int32_t) :: code, flags
    integer(c_int64_t) :: expected, found, index
    real(c_double) :: expected_value, found_value
    character(c_char) :: field(32), reason(128)
  end type
  type, bind(C) :: rm_complex
    real(c_double) :: re, im
  end type
  type, bind(C) :: rm_complex_f32
    real(c_float) :: re, im
  end type
  interface
    function rm_conv_fft_len( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_fft_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fft_len_f32( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_fft_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fft_scratch_len( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_fft_scratch_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fft_scratch_len_f32( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_fft_scratch_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oa_block_len( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_oa_block_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oa_block_len_f32( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_oa_block_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oa_scratch_len( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_oa_scratch_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oa_scratch_len_f32( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_oa_scratch_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_stream_scratch_len( &
        nk, &
        block, &
        out, &
        detail) &
        bind(C, name="rm_conv_stream_scratch_len") result(status)
      import
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: block
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_stream_scratch_len_f32( &
        nk, &
        block, &
        out, &
        detail) &
        bind(C, name="rm_conv_stream_scratch_len_f32") result(status)
      import
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: block
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_scratch_len( &
        ny, &
        out, &
        detail) &
        bind(C, name="rm_conv_wiener_scratch_len") result(status)
      import
      integer(c_size_t), value :: ny
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_scratch_len_f32( &
        ny, &
        out, &
        detail) &
        bind(C, name="rm_conv_wiener_scratch_len_f32") result(status)
      import
      integer(c_size_t), value :: ny
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve( &
        x, &
        nx, &
        k, &
        nk, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_f32( &
        x, &
        nx, &
        k, &
        nk, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_correlate( &
        x, &
        nx, &
        k, &
        nk, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_correlate") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_correlate_f32( &
        x, &
        nx, &
        k, &
        nk, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_correlate_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_2d( &
        x, &
        nx, &
        rows, &
        k, &
        nk, &
        k_rows, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_2d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: rows
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: k_rows
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_2d_f32( &
        x, &
        nx, &
        rows, &
        k, &
        nk, &
        k_rows, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_2d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: rows
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: k_rows
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_correlate_2d( &
        x, &
        nx, &
        rows, &
        k, &
        nk, &
        k_rows, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_correlate_2d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: rows
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: k_rows
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_correlate_2d_f32( &
        x, &
        nx, &
        rows, &
        k, &
        nk, &
        k_rows, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_correlate_2d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: rows
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: k_rows
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftconvolve( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftconvolve") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftconvolve_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftconvolve_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftcorrelate( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftcorrelate") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftcorrelate_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftcorrelate_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_output_len( &
        nx, &
        nk, &
        mode, &
        out, &
        detail) &
        bind(C, name="rm_conv_output_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_output_len_f32( &
        nx, &
        nk, &
        mode, &
        out, &
        detail) &
        bind(C, name="rm_conv_output_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_method_cost( &
        method, &
        nx, &
        nk, &
        complex, &
        written, &
        detail) &
        bind(C, name="rm_conv_method_cost") result(status)
      import
      integer(c_int32_t), value :: method
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: complex
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_method_cost_f32( &
        method, &
        nx, &
        nk, &
        complex, &
        written, &
        detail) &
        bind(C, name="rm_conv_method_cost_f32") result(status)
      import
      integer(c_int32_t), value :: method
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: complex
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_choose_method( &
        nx, &
        nk, &
        complex, &
        finite, &
        written, &
        detail) &
        bind(C, name="rm_conv_choose_method") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: complex
      integer(c_int32_t), value :: finite
      integer(c_int32_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_choose_method_f32( &
        nx, &
        nk, &
        complex, &
        finite, &
        written, &
        detail) &
        bind(C, name="rm_conv_choose_method_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: complex
      integer(c_int32_t), value :: finite
      integer(c_int32_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oaconvolve( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oaconvolve") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oaconvolve_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oaconvolve_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oacorrelate( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oacorrelate") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oacorrelate_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oacorrelate_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_auto( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_auto") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_auto_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_auto_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_auto( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_auto") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_auto_f32( &
        x, &
        nx, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_auto_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_batch( &
        x, &
        nx, &
        lens, &
        nlens, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_batch") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: lens(*)
      integer(c_size_t), value :: nlens
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_batch_f32( &
        x, &
        nx, &
        lens, &
        nlens, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_batch_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: lens(*)
      integer(c_size_t), value :: nlens
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_batch( &
        x, &
        nx, &
        lens, &
        nlens, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_batch") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: lens(*)
      integer(c_size_t), value :: nlens
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_batch_f32( &
        x, &
        nx, &
        lens, &
        nlens, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_batch_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: lens(*)
      integer(c_size_t), value :: nlens
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_axis( &
        x, &
        nx, &
        shape, &
        axis, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        lane, &
        nlane, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_axis") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      integer(c_size_t), value :: axis
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: lane(*)
      integer(c_size_t), value :: nlane
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_axis_f32( &
        x, &
        nx, &
        shape, &
        axis, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        lane, &
        nlane, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_axis_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      integer(c_size_t), value :: axis
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: lane(*)
      integer(c_size_t), value :: nlane
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_axis( &
        x, &
        nx, &
        shape, &
        axis, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        lane, &
        nlane, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_axis") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      integer(c_size_t), value :: axis
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: lane(*)
      integer(c_size_t), value :: nlane
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_axis_f32( &
        x, &
        nx, &
        shape, &
        axis, &
        k, &
        nk, &
        mode, &
        scratch, &
        nscratch, &
        lane, &
        nlane, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_axis_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      integer(c_size_t), value :: axis
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: lane(*)
      integer(c_size_t), value :: nlane
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_overlap_save( &
        x, &
        nx, &
        k, &
        nk, &
        block, &
        scratch, &
        nscratch, &
        history, &
        nhistory, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_overlap_save") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: block
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: history(*)
      integer(c_size_t), value :: nhistory
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_overlap_save_f32( &
        x, &
        nx, &
        k, &
        nk, &
        block, &
        scratch, &
        nscratch, &
        history, &
        nhistory, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_overlap_save_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: block
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: history(*)
      integer(c_size_t), value :: nhistory
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_direct_fir( &
        x, &
        nx, &
        k, &
        nk, &
        history, &
        nhistory, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_direct_fir") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: history(*)
      integer(c_size_t), value :: nhistory
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_direct_fir_f32( &
        x, &
        nx, &
        k, &
        nk, &
        history, &
        nhistory, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_direct_fir_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: history(*)
      integer(c_size_t), value :: nhistory
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve( &
        y, &
        ny, &
        k, &
        nk, &
        snr, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double), value :: snr
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_f32( &
        y, &
        ny, &
        k, &
        nk, &
        snr, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float), value :: snr
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_nsr( &
        y, &
        ny, &
        k, &
        nk, &
        nsr, &
        nnsr, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_nsr") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: nsr(*)
      integer(c_size_t), value :: nnsr
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_nsr_f32( &
        y, &
        ny, &
        k, &
        nk, &
        nsr, &
        nnsr, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_nsr_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: nsr(*)
      integer(c_size_t), value :: nnsr
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_gcv( &
        y, &
        ny, &
        k, &
        nk, &
        lambda, &
        scratch, &
        nscratch, &
        written, &
        detail) &
        bind(C, name="rm_conv_tikhonov_gcv") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double), value :: lambda
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_gcv_f32( &
        y, &
        ny, &
        k, &
        nk, &
        lambda, &
        scratch, &
        nscratch, &
        written, &
        detail) &
        bind(C, name="rm_conv_tikhonov_gcv_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float), value :: lambda
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_richardson_lucy( &
        y, &
        ny, &
        k, &
        nk, &
        iterations, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_richardson_lucy") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: iterations
      real(c_double) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_richardson_lucy_f32( &
        y, &
        ny, &
        k, &
        nk, &
        iterations, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_richardson_lucy_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t), value :: iterations
      real(c_float) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_u_work_len( &
        nx, &
        nk, &
        mode, &
        written, &
        detail) &
        bind(C, name="rm_conv_u_work_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_u_work_len_f32( &
        nx, &
        nk, &
        mode, &
        written, &
        detail) &
        bind(C, name="rm_conv_u_work_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_correlate_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_correlate_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftconvolve_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftconvolve_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftconvolve_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftconvolve_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftcorrelate_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftcorrelate_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_fftcorrelate_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_fftcorrelate_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oaconvolve_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oaconvolve_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oaconvolve_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oaconvolve_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oacorrelate_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oacorrelate_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_oacorrelate_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_oacorrelate_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_correlate_u( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_correlate_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_correlate_u_f32( &
        x, &
        nx, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_correlate_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_u( &
        y, &
        ny, &
        k, &
        nk, &
        snr, &
        std_dev, &
        nstd_dev, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_u") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double), value :: snr
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_u_f32( &
        y, &
        ny, &
        k, &
        nk, &
        snr, &
        std_dev, &
        nstd_dev, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_u_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float), value :: snr
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_nsr_u( &
        y, &
        ny, &
        k, &
        nk, &
        nsr, &
        nnsr, &
        std_dev, &
        nstd_dev, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_nsr_u") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: nsr(*)
      integer(c_size_t), value :: nnsr
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_wiener_deconvolve_nsr_u_f32( &
        y, &
        ny, &
        k, &
        nk, &
        nsr, &
        nnsr, &
        std_dev, &
        nstd_dev, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_wiener_deconvolve_nsr_u_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: nsr(*)
      integer(c_size_t), value :: nnsr
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_lcurve_u( &
        y, &
        ny, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        lambda, &
        detail) &
        bind(C, name="rm_conv_tikhonov_lcurve_u") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: lambda
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_lcurve_u_f32( &
        y, &
        ny, &
        k, &
        nk, &
        std_dev, &
        nstd_dev, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        lambda, &
        detail) &
        bind(C, name="rm_conv_tikhonov_lcurve_u_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: lambda
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_lcurve( &
        y, &
        ny, &
        k, &
        nk, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        lambda, &
        detail) &
        bind(C, name="rm_conv_tikhonov_lcurve") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: lambda
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_lcurve_f32( &
        y, &
        ny, &
        k, &
        nk, &
        scratch, &
        nscratch, &
        out, &
        nout, &
        lambda, &
        detail) &
        bind(C, name="rm_conv_tikhonov_lcurve_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: lambda
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_gcv_u( &
        y, &
        ny, &
        k, &
        nk, &
        lambda, &
        std_dev, &
        nstd_dev, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        score, &
        score_std, &
        detail) &
        bind(C, name="rm_conv_tikhonov_gcv_u") result(status)
      import
      real(c_double) :: y(*)
      integer(c_size_t), value :: ny
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      real(c_double), value :: lambda
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_double) :: score
      real(c_double) :: score_std
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_tikhonov_gcv_u_f32( &
        y, &
        ny, &
        k, &
        nk, &
        lambda, &
        std_dev, &
        nstd_dev, &
        work, &
        nwork, &
        scratch, &
        nscratch, &
        score, &
        score_std, &
        detail) &
        bind(C, name="rm_conv_tikhonov_gcv_u_f32") result(status)
      import
      real(c_float) :: y(*)
      integer(c_size_t), value :: ny
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      real(c_float), value :: lambda
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      type(rm_complex_f32) :: scratch(*)
      integer(c_size_t), value :: nscratch
      real(c_float) :: score
      real(c_float) :: score_std
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_output_len_3d( &
        shape, &
        k_shape, &
        mode, &
        out, &
        detail) &
        bind(C, name="rm_conv_output_len_3d") result(status)
      import
      integer(c_size_t) :: shape(*)
      integer(c_size_t) :: k_shape(*)
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_output_len_3d_f32( &
        shape, &
        k_shape, &
        mode, &
        out, &
        detail) &
        bind(C, name="rm_conv_output_len_3d_f32") result(status)
      import
      integer(c_size_t) :: shape(*)
      integer(c_size_t) :: k_shape(*)
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_u3_work_len( &
        shape, &
        k_shape, &
        mode, &
        out, &
        detail) &
        bind(C, name="rm_conv_u3_work_len") result(status)
      import
      integer(c_size_t) :: shape(*)
      integer(c_size_t) :: k_shape(*)
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_u3_work_len_f32( &
        shape, &
        k_shape, &
        mode, &
        out, &
        detail) &
        bind(C, name="rm_conv_u3_work_len_f32") result(status)
      import
      integer(c_size_t) :: shape(*)
      integer(c_size_t) :: k_shape(*)
      integer(c_int32_t), value :: mode
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_3d( &
        x, &
        nx, &
        shape, &
        k, &
        nk, &
        k_shape, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_3d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t) :: k_shape(*)
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_circular_convolve_3d_f32( &
        x, &
        nx, &
        shape, &
        k, &
        nk, &
        k_shape, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_circular_convolve_3d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t) :: k_shape(*)
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_3d( &
        x, &
        nx, &
        shape, &
        k, &
        nk, &
        k_shape, &
        mode, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_3d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t) :: k_shape(*)
      integer(c_int32_t), value :: mode
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_3d_f32( &
        x, &
        nx, &
        shape, &
        k, &
        nk, &
        k_shape, &
        mode, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_3d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t) :: k_shape(*)
      integer(c_int32_t), value :: mode
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_3d_u( &
        x, &
        nx, &
        shape, &
        k, &
        nk, &
        k_shape, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_3d_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_double) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t) :: k_shape(*)
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_3d_u_f32( &
        x, &
        nx, &
        shape, &
        k, &
        nk, &
        k_shape, &
        std_dev, &
        nstd_dev, &
        std_dev_k, &
        nstd_dev_k, &
        mode, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_3d_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_float) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_size_t) :: k_shape(*)
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: std_dev_k(*)
      integer(c_size_t), value :: nstd_dev_k
      integer(c_int32_t), value :: mode
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_exact_scratch_len( &
        nx, &
        nk, &
        out, &
        detail) &
        bind(C, name="rm_conv_exact_scratch_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nk
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_convolve_exact( &
        x, &
        nx, &
        k, &
        nk, &
        scratch, &
        nscratch, &
        out_lo, &
        out_hi, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_convolve_exact") result(status)
      import
      integer(c_int64_t) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_int64_t) :: k(*)
      integer(c_size_t), value :: nk
      integer(c_int64_t) :: scratch(*)
      integer(c_size_t), value :: nscratch
      integer(c_int64_t) :: out_lo(*)
      integer(c_int64_t) :: out_hi(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_error_kind( &
        code) &
        bind(C, name="rm_conv_error_kind") result(status)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: status
    end function
    function rm_conv_error_kind_name( &
        code) &
        bind(C, name="rm_conv_error_kind_name") result(status)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: status
    end function
    function rm_conv_version() &
        bind(C, name="rm_conv_version") result(status)
      import
      type(c_ptr) :: status
    end function
    ! resampling and smoothing (generated by tools/gen_resample_lang.py)
    function rm_conv_upfirdn_len( &
        nx, &
        nh, &
        up, &
        down, &
        out, &
        detail) &
        bind(C, name="rm_conv_upfirdn_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nh
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_upfirdn_len_f32( &
        nx, &
        nh, &
        up, &
        down, &
        out, &
        detail) &
        bind(C, name="rm_conv_upfirdn_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: nh
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_len( &
        nx, &
        up, &
        down, &
        out, &
        detail) &
        bind(C, name="rm_conv_resample_poly_len") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_len_f32( &
        nx, &
        up, &
        down, &
        out, &
        detail) &
        bind(C, name="rm_conv_resample_poly_len_f32") result(status)
      import
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_kaiser_filter_len( &
        up, &
        down, &
        half_width, &
        out, &
        detail) &
        bind(C, name="rm_conv_kaiser_filter_len") result(status)
      import
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t), value :: half_width
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_kaiser_filter_len_f32( &
        up, &
        down, &
        half_width, &
        out, &
        detail) &
        bind(C, name="rm_conv_kaiser_filter_len_f32") result(status)
      import
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t), value :: half_width
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_upfirdn( &
        x, &
        nx, &
        h, &
        nh, &
        up, &
        down, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_upfirdn") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: h(*)
      integer(c_size_t), value :: nh
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_upfirdn_f32( &
        x, &
        nx, &
        h, &
        nh, &
        up, &
        down, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_upfirdn_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: h(*)
      integer(c_size_t), value :: nh
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_upfirdn_u( &
        x, &
        nx, &
        h, &
        nh, &
        up, &
        down, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_upfirdn_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: h(*)
      integer(c_size_t), value :: nh
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_upfirdn_u_f32( &
        x, &
        nx, &
        h, &
        nh, &
        up, &
        down, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_upfirdn_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: h(*)
      integer(c_size_t), value :: nh
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_kaiser_lowpass( &
        up, &
        down, &
        half_width, &
        beta, &
        h, &
        nh, &
        written, &
        detail) &
        bind(C, name="rm_conv_kaiser_lowpass") result(status)
      import
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t), value :: half_width
      real(c_double), value :: beta
      real(c_double) :: h(*)
      integer(c_size_t), value :: nh
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_kaiser_lowpass_f32( &
        up, &
        down, &
        half_width, &
        beta, &
        h, &
        nh, &
        written, &
        detail) &
        bind(C, name="rm_conv_kaiser_lowpass_f32") result(status)
      import
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t), value :: half_width
      real(c_float), value :: beta
      real(c_float) :: h(*)
      integer(c_size_t), value :: nh
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly( &
        x, &
        nx, &
        up, &
        down, &
        h, &
        nh, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_poly") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_double) :: h(*)
      integer(c_size_t), value :: nh
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_f32( &
        x, &
        nx, &
        up, &
        down, &
        h, &
        nh, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_poly_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_float) :: h(*)
      integer(c_size_t), value :: nh
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_u( &
        x, &
        nx, &
        up, &
        down, &
        h, &
        nh, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_poly_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_double) :: h(*)
      integer(c_size_t), value :: nh
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_u_f32( &
        x, &
        nx, &
        up, &
        down, &
        h, &
        nh, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_poly_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      real(c_float) :: h(*)
      integer(c_size_t), value :: nh
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_kaiser( &
        x, &
        nx, &
        up, &
        down, &
        half_width, &
        beta, &
        out, &
        nout, &
        filter, &
        nfilter, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_poly_kaiser") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t), value :: half_width
      real(c_double), value :: beta
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: filter(*)
      integer(c_size_t), value :: nfilter
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_poly_kaiser_f32( &
        x, &
        nx, &
        up, &
        down, &
        half_width, &
        beta, &
        out, &
        nout, &
        filter, &
        nfilter, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_poly_kaiser_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: up
      integer(c_size_t), value :: down
      integer(c_size_t), value :: half_width
      real(c_float), value :: beta
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: filter(*)
      integer(c_size_t), value :: nfilter
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_fourier( &
        x, &
        nx, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_fourier") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_fourier_f32( &
        x, &
        nx, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_fourier_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_fourier_u( &
        x, &
        nx, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_fourier_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_resample_fourier_u_f32( &
        x, &
        nx, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_resample_fourier_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_coeffs_work_len( &
        window, &
        degree, &
        out, &
        detail) &
        bind(C, name="rm_conv_savgol_coeffs_work_len") result(status)
      import
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_coeffs_work_len_f32( &
        window, &
        degree, &
        out, &
        detail) &
        bind(C, name="rm_conv_savgol_coeffs_work_len_f32") result(status)
      import
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_filter_work_len( &
        window, &
        degree, &
        out, &
        detail) &
        bind(C, name="rm_conv_savgol_filter_work_len") result(status)
      import
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_filter_work_len_f32( &
        window, &
        degree, &
        out, &
        detail) &
        bind(C, name="rm_conv_savgol_filter_work_len_f32") result(status)
      import
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_kernel_len( &
        sigma, &
        truncate, &
        out, &
        detail) &
        bind(C, name="rm_conv_gaussian_kernel_len") result(status)
      import
      real(c_double), value :: sigma
      real(c_double), value :: truncate
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_kernel_len_f32( &
        sigma, &
        truncate, &
        out, &
        detail) &
        bind(C, name="rm_conv_gaussian_kernel_len_f32") result(status)
      import
      real(c_float), value :: sigma
      real(c_float), value :: truncate
      integer(c_size_t) :: out
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_coeffs( &
        window, &
        degree, &
        deriv, &
        delta, &
        coeffs, &
        ncoeffs, &
        work, &
        nwork, &
        written, &
        detail) &
        bind(C, name="rm_conv_savgol_coeffs") result(status)
      import
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t), value :: deriv
      real(c_double), value :: delta
      real(c_double) :: coeffs(*)
      integer(c_size_t), value :: ncoeffs
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_coeffs_f32( &
        window, &
        degree, &
        deriv, &
        delta, &
        coeffs, &
        ncoeffs, &
        work, &
        nwork, &
        written, &
        detail) &
        bind(C, name="rm_conv_savgol_coeffs_f32") result(status)
      import
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t), value :: deriv
      real(c_float), value :: delta
      real(c_float) :: coeffs(*)
      integer(c_size_t), value :: ncoeffs
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_filter( &
        x, &
        nx, &
        window, &
        degree, &
        deriv, &
        delta, &
        edge, &
        cval, &
        out, &
        nout, &
        work, &
        nwork, &
        written, &
        detail) &
        bind(C, name="rm_conv_savgol_filter") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t), value :: deriv
      real(c_double), value :: delta
      integer(c_int32_t), value :: edge
      real(c_double), value :: cval
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_filter_f32( &
        x, &
        nx, &
        window, &
        degree, &
        deriv, &
        delta, &
        edge, &
        cval, &
        out, &
        nout, &
        work, &
        nwork, &
        written, &
        detail) &
        bind(C, name="rm_conv_savgol_filter_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t), value :: deriv
      real(c_float), value :: delta
      integer(c_int32_t), value :: edge
      real(c_float), value :: cval
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_filter_u( &
        x, &
        nx, &
        window, &
        degree, &
        deriv, &
        delta, &
        edge, &
        cval, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        written, &
        detail) &
        bind(C, name="rm_conv_savgol_filter_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t), value :: deriv
      real(c_double), value :: delta
      integer(c_int32_t), value :: edge
      real(c_double), value :: cval
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_savgol_filter_u_f32( &
        x, &
        nx, &
        window, &
        degree, &
        deriv, &
        delta, &
        edge, &
        cval, &
        std_dev, &
        nstd_dev, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        work, &
        nwork, &
        written, &
        detail) &
        bind(C, name="rm_conv_savgol_filter_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t), value :: window
      integer(c_size_t), value :: degree
      integer(c_size_t), value :: deriv
      real(c_float), value :: delta
      integer(c_int32_t), value :: edge
      real(c_float), value :: cval
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_kernel( &
        sigma, &
        order, &
        truncate, &
        kernel, &
        nkernel, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_kernel") result(status)
      import
      real(c_double), value :: sigma
      integer(c_size_t), value :: order
      real(c_double), value :: truncate
      real(c_double) :: kernel(*)
      integer(c_size_t), value :: nkernel
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_kernel_f32( &
        sigma, &
        order, &
        truncate, &
        kernel, &
        nkernel, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_kernel_f32") result(status)
      import
      real(c_float), value :: sigma
      integer(c_size_t), value :: order
      real(c_float), value :: truncate
      real(c_float) :: kernel(*)
      integer(c_size_t), value :: nkernel
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_1d( &
        x, &
        nx, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        kernel, &
        nkernel, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_1d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double), value :: sigma
      integer(c_size_t), value :: order
      real(c_double), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_double), value :: cval
      real(c_double) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_1d_f32( &
        x, &
        nx, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        kernel, &
        nkernel, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_1d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float), value :: sigma
      integer(c_size_t), value :: order
      real(c_float), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_float), value :: cval
      real(c_float) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_1d_u( &
        x, &
        nx, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        std_dev, &
        nstd_dev, &
        kernel, &
        nkernel, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_1d_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      real(c_double), value :: sigma
      integer(c_size_t), value :: order
      real(c_double), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_double), value :: cval
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_double) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      real(c_double) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_1d_u_f32( &
        x, &
        nx, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        std_dev, &
        nstd_dev, &
        kernel, &
        nkernel, &
        out, &
        nout, &
        out_std, &
        nout_std, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_1d_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      real(c_float), value :: sigma
      integer(c_size_t), value :: order
      real(c_float), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_float), value :: cval
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: nstd_dev
      real(c_float) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      real(c_float) :: out_std(*)
      integer(c_size_t), value :: nout_std
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_2d( &
        x, &
        nx, &
        shape, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        kernel, &
        nkernel, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_2d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_double) :: sigma(*)
      integer(c_size_t) :: order(*)
      real(c_double), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_double), value :: cval
      real(c_double) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_2d_f32( &
        x, &
        nx, &
        shape, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        kernel, &
        nkernel, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_2d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_float) :: sigma(*)
      integer(c_size_t) :: order(*)
      real(c_float), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_float), value :: cval
      real(c_float) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_3d( &
        x, &
        nx, &
        shape, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        kernel, &
        nkernel, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_3d") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_double) :: sigma(*)
      integer(c_size_t) :: order(*)
      real(c_double), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_double), value :: cval
      real(c_double) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_double) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_double) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function rm_conv_gaussian_filter_3d_f32( &
        x, &
        nx, &
        shape, &
        sigma, &
        order, &
        truncate, &
        edge, &
        cval, &
        kernel, &
        nkernel, &
        work, &
        nwork, &
        out, &
        nout, &
        written, &
        detail) &
        bind(C, name="rm_conv_gaussian_filter_3d_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: nx
      integer(c_size_t) :: shape(*)
      real(c_float) :: sigma(*)
      integer(c_size_t) :: order(*)
      real(c_float), value :: truncate
      integer(c_int32_t), value :: edge
      real(c_float), value :: cval
      real(c_float) :: kernel(*)
      integer(c_size_t), value :: nkernel
      real(c_float) :: work(*)
      integer(c_size_t), value :: nwork
      real(c_float) :: out(*)
      integer(c_size_t), value :: nout
      integer(c_size_t) :: written
      type(rm_detail) :: detail
      integer(c_int32_t) :: status
    end function
  end interface
end module
