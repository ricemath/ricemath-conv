!> Fortran binding of the C library of ricemath-conv (capi/include/ricemath_conv.h).
!>
!> Every routine takes double precision real samples and returns a status.
!> A status of zero is success. Any other value is an error kind of the C
!> library; the optional argument `message` then holds the field and the reason.
!> A routine never stops the program.
module ricemath_conv
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0
  integer, parameter, public :: rm_invalid_input = 1
  integer, parameter, public :: rm_no_value = 2
  integer, parameter, public :: rm_null_pointer = 3
  integer, parameter, public :: rm_panic = 4
  integer, parameter, public :: rm_unknown_error = 5

  integer, parameter, public :: rm_full = 0
  integer, parameter, public :: rm_same = 1
  integer, parameter, public :: rm_valid = 2

  !> Error detail record of the C library (RmConvErrorDetail).
  type, bind(C) :: detail_t
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type detail_t

  !> Complex scratch element of the C library (RmConvComplex).
  type, bind(C) :: complex_t
    real(c_double) :: re = 0
    real(c_double) :: im = 0
  end type complex_t

  interface
    function c_output_len(nx, nk, mode, out, detail) &
        bind(C, name="rm_conv_output_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: nx, nk
      integer(c_int32_t), value :: mode
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_output_len
    function c_fft_len(nx, nk, out, detail) bind(C, name="rm_conv_fft_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: nx, nk
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_fft_len
    function c_fft_scratch_len(nx, nk, out, detail) &
        bind(C, name="rm_conv_fft_scratch_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: nx, nk
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_fft_scratch_len
    function c_oa_block_len(nx, nk, out, detail) &
        bind(C, name="rm_conv_oa_block_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: nx, nk
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_oa_block_len
    function c_oa_scratch_len(nx, nk, out, detail) &
        bind(C, name="rm_conv_oa_scratch_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: nx, nk
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_oa_scratch_len
    function c_stream_scratch_len(nk, block, out, detail) &
        bind(C, name="rm_conv_stream_scratch_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: nk, block
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_stream_scratch_len
    function c_wiener_scratch_len(ny, out, detail) &
        bind(C, name="rm_conv_wiener_scratch_len") result(st)
      import :: c_size_t, c_int32_t, detail_t
      integer(c_size_t), value :: ny
      integer(c_size_t), intent(out) :: out
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_wiener_scratch_len

    function c_convolve(x, nx, k, nk, mode, out, nout, written, detail) &
        bind(C, name="rm_conv_convolve") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nout
      integer(c_int32_t), value :: mode
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_convolve
    function c_correlate(x, nx, k, nk, mode, out, nout, written, detail) &
        bind(C, name="rm_conv_correlate") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nout
      integer(c_int32_t), value :: mode
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_correlate
    function c_circular_convolve(x, nx, k, nk, out, nout, written, detail) &
        bind(C, name="rm_conv_circular_convolve") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nout
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_circular_convolve
    function c_circular_correlate(x, nx, k, nk, out, nout, written, detail) &
        bind(C, name="rm_conv_circular_correlate") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nout
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_circular_correlate

    function c_fftconvolve(x, nx, k, nk, mode, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_fftconvolve") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nsc, nout
      integer(c_int32_t), value :: mode
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_fftconvolve
    function c_fftcorrelate(x, nx, k, nk, mode, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_fftcorrelate") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nsc, nout
      integer(c_int32_t), value :: mode
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_fftcorrelate
    function c_oaconvolve(x, nx, k, nk, mode, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_oaconvolve") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nsc, nout
      integer(c_int32_t), value :: mode
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_oaconvolve
    function c_oacorrelate(x, nx, k, nk, mode, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_oacorrelate") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nsc, nout
      integer(c_int32_t), value :: mode
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_oacorrelate
    function c_convolve_auto(x, nx, k, nk, mode, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_convolve_auto") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nsc, nout
      integer(c_int32_t), value :: mode
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_convolve_auto
    function c_correlate_auto(x, nx, k, nk, mode, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_correlate_auto") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, nsc, nout
      integer(c_int32_t), value :: mode
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_correlate_auto

    function c_overlap_save(x, nx, k, nk, block, sc, nsc, hist, nhist, out, nout, &
        written, detail) bind(C, name="rm_conv_overlap_save") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: x(*), k(*)
      integer(c_size_t), value :: nx, nk, block, nsc, nhist, nout
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(inout) :: hist(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_overlap_save
    function c_wiener(y, ny, k, nk, snr, sc, nsc, out, nout, written, detail) &
        bind(C, name="rm_conv_wiener_deconvolve") result(st)
      import :: c_size_t, c_int32_t, c_double, detail_t, complex_t
      real(c_double), intent(in) :: y(*), k(*)
      integer(c_size_t), value :: ny, nk, nsc, nout
      real(c_double), value :: snr
      type(complex_t), intent(inout) :: sc(*)
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), intent(out) :: written
      type(detail_t), intent(inout) :: detail
      integer(c_int32_t) :: st
    end function c_wiener

    function c_error_kind(code) bind(C, name="rm_conv_error_kind") result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_conv_error_kind_name") result(p)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function c_error_kind_name
    function c_version() bind(C, name="rm_conv_version") result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function c_version
  end interface

  public :: rm_convolve, rm_correlate, rm_fftconvolve, rm_fftcorrelate
  public :: rm_oaconvolve, rm_oacorrelate, rm_convolve_auto, rm_correlate_auto
  public :: rm_circular_convolve, rm_circular_correlate
  public :: rm_overlap_save, rm_wiener_deconvolve
  public :: rm_output_len, rm_fft_len, rm_fft_scratch_len, rm_oa_block_len
  public :: rm_oa_scratch_len, rm_stream_scratch_len, rm_wiener_scratch_len
  public :: rm_error_kind, rm_error_kind_name, rm_version

contains

  !> Text of a NUL-ended C string.
  function text_of(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ""
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function text_of

  !> Text of a fixed C character field up to its NUL.
  function field_text(chars) result(s)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: s
    integer :: n
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function field_text

  !> Message of an error: kind name, field and reason.
  subroutine fill_message(st, detail, message)
    integer, intent(in) :: st
    type(detail_t), intent(in) :: detail
    character(len=*), intent(out), optional :: message
    if (present(message)) then
      if (st == 0) then
        message = ""
      else
        message = rm_error_kind_name(st)//": "//field_text(detail%field)//": "// &
                  field_text(detail%reason)
      end if
    end if
  end subroutine fill_message

  !> Copy of a vector that is never of size zero, so that the C library gets a pointer.
  function padded(v) result(w)
    real(c_double), intent(in) :: v(:)
    real(c_double), allocatable :: w(:)
    allocate (w(max(size(v), 1)))
    w = 0.0_c_double
    w(1:size(v)) = v
  end function padded

  !> Length of the scratch space for the FFT based routines.
  function scratch_count(nx, nk) result(n)
    integer(c_size_t), intent(in) :: nx, nk
    integer(c_size_t) :: n, helper
    type(detail_t) :: d
    n = 1
    if (c_fft_scratch_len(nx, nk, helper, d) == 0) n = max(n, helper)
    if (c_oa_scratch_len(nx, nk, helper, d) == 0) n = max(n, helper)
  end function scratch_count

  !> Direct convolution; `y` has the length that `mode` selects.
  subroutine rm_convolve(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(1, x, k, mode, y, stat, message)
  end subroutine rm_convolve

  subroutine rm_correlate(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(2, x, k, mode, y, stat, message)
  end subroutine rm_correlate

  subroutine rm_fftconvolve(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(3, x, k, mode, y, stat, message)
  end subroutine rm_fftconvolve

  subroutine rm_fftcorrelate(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(4, x, k, mode, y, stat, message)
  end subroutine rm_fftcorrelate

  subroutine rm_oaconvolve(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(5, x, k, mode, y, stat, message)
  end subroutine rm_oaconvolve

  subroutine rm_oacorrelate(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(6, x, k, mode, y, stat, message)
  end subroutine rm_oacorrelate

  subroutine rm_convolve_auto(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(7, x, k, mode, y, stat, message)
  end subroutine rm_convolve_auto

  subroutine rm_correlate_auto(x, k, mode, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: mode
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(8, x, k, mode, y, stat, message)
  end subroutine rm_correlate_auto

  !> Circular convolution; `y` has the length of `x`.
  subroutine rm_circular_convolve(x, k, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(9, x, k, 0, y, stat, message)
  end subroutine rm_circular_convolve

  subroutine rm_circular_correlate(x, k, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(10, x, k, 0, y, stat, message)
  end subroutine rm_circular_correlate

  !> Overlap-save filtering of the whole signal in blocks of `block` samples.
  subroutine rm_overlap_save(x, k, block, y, stat, message)
    real(c_double), intent(in) :: x(:), k(:)
    integer, intent(in) :: block
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(11, x, k, 0, y, stat, message, param_n=block)
  end subroutine rm_overlap_save

  !> Wiener deconvolution of `y` by the kernel `k`; `snr` is the signal to noise ratio.
  subroutine rm_wiener_deconvolve(y, k, snr, x, stat, message)
    real(c_double), intent(in) :: y(:), k(:)
    real(c_double), intent(in) :: snr
    real(c_double), allocatable, intent(out) :: x(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    call run(12, y, k, 0, x, stat, message, param_r=snr)
  end subroutine rm_wiener_deconvolve

  !> Shared body of the routines above.
  subroutine run(op, x, k, mode, y, stat, message, param_n, param_r)
    integer, intent(in) :: op, mode
    real(c_double), intent(in) :: x(:), k(:)
    real(c_double), allocatable, intent(out) :: y(:)
    integer, intent(out) :: stat
    character(len=*), intent(out), optional :: message
    integer, intent(in), optional :: param_n
    real(c_double), intent(in), optional :: param_r
    real(c_double), allocatable :: xs(:), ks(:), hist(:), out(:)
    type(complex_t), allocatable :: sc(:)
    type(detail_t) :: d
    integer(c_size_t) :: nx, nk, nout, nsc, written, nh, block
    integer(c_int32_t) :: st, m

    nx = int(size(x), c_size_t)
    nk = int(size(k), c_size_t)
    m = int(mode, c_int32_t)
    xs = padded(x)
    ks = padded(k)
    nout = nx + nk
    nsc = 1
    if (op >= 3 .and. op <= 8) nsc = scratch_count(nx, nk)
    if (op == 11) then
      block = 0
      if (present(param_n)) block = int(max(param_n, 0), c_size_t)
      if (c_stream_scratch_len(nk, block, nsc, d) /= 0) nsc = 1
    end if
    if (op == 12) then
      if (c_wiener_scratch_len(nx, nsc, d) /= 0) nsc = 1
    end if
    nsc = max(nsc, 1_c_size_t)
    allocate (out(max(nout, 1_c_size_t)))
    allocate (sc(nsc))
    written = 0
    st = 0
    select case (op)
    case (1)
      st = c_convolve(xs, nx, ks, nk, m, out, nout, written, d)
    case (2)
      st = c_correlate(xs, nx, ks, nk, m, out, nout, written, d)
    case (3)
      st = c_fftconvolve(xs, nx, ks, nk, m, sc, nsc, out, nout, written, d)
    case (4)
      st = c_fftcorrelate(xs, nx, ks, nk, m, sc, nsc, out, nout, written, d)
    case (5)
      st = c_oaconvolve(xs, nx, ks, nk, m, sc, nsc, out, nout, written, d)
    case (6)
      st = c_oacorrelate(xs, nx, ks, nk, m, sc, nsc, out, nout, written, d)
    case (7)
      st = c_convolve_auto(xs, nx, ks, nk, m, sc, nsc, out, nout, written, d)
    case (8)
      st = c_correlate_auto(xs, nx, ks, nk, m, sc, nsc, out, nout, written, d)
    case (9)
      st = c_circular_convolve(xs, nx, ks, nk, out, nx, written, d)
    case (10)
      st = c_circular_correlate(xs, nx, ks, nk, out, nx, written, d)
    case (11)
      nh = max(nk, 1_c_size_t) - 1
      allocate (hist(max(nh, 1_c_size_t)))
      hist = 0.0_c_double
      st = c_overlap_save(xs, nx, ks, nk, block, sc, nsc, hist, nh, out, nout, &
                          written, d)
    case default
      st = c_wiener(xs, nx, ks, nk, param_r, sc, nsc, out, nx, written, d)
    end select

    stat = int(iand(st, 255_c_int32_t))
    if (st == 0) then
      allocate (y(written))
      y = out(1:written)
    else
      allocate (y(0))
    end if
    call fill_message(stat, d, message)
  end subroutine run

  !> Number of samples a result holds for `mode`.
  subroutine rm_output_len(nx, nk, mode, n, stat)
    integer, intent(in) :: nx, nk, mode
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_output_len(int(max(nx, 0), c_size_t), int(max(nk, 0), c_size_t), &
                            int(mode, c_int32_t), out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_output_len

  !> Length of the FFT that the FFT methods use.
  subroutine rm_fft_len(nx, nk, n, stat)
    integer, intent(in) :: nx, nk
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_fft_len(int(max(nx, 0), c_size_t), int(max(nk, 0), c_size_t), out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_fft_len

  subroutine rm_fft_scratch_len(nx, nk, n, stat)
    integer, intent(in) :: nx, nk
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_fft_scratch_len(int(max(nx, 0), c_size_t), int(max(nk, 0), c_size_t), &
                                 out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_fft_scratch_len

  subroutine rm_oa_block_len(nx, nk, n, stat)
    integer, intent(in) :: nx, nk
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_oa_block_len(int(max(nx, 0), c_size_t), int(max(nk, 0), c_size_t), &
                              out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_oa_block_len

  subroutine rm_oa_scratch_len(nx, nk, n, stat)
    integer, intent(in) :: nx, nk
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_oa_scratch_len(int(max(nx, 0), c_size_t), int(max(nk, 0), c_size_t), &
                                out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_oa_scratch_len

  subroutine rm_stream_scratch_len(nk, block, n, stat)
    integer, intent(in) :: nk, block
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_stream_scratch_len(int(max(nk, 0), c_size_t), &
                                    int(max(block, 0), c_size_t), out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_stream_scratch_len

  subroutine rm_wiener_scratch_len(ny, n, stat)
    integer, intent(in) :: ny
    integer, intent(out) :: n, stat
    integer(c_size_t) :: out
    type(detail_t) :: d
    out = 0
    stat = int(c_wiener_scratch_len(int(max(ny, 0), c_size_t), out, d))
    n = merge(int(out), 0, stat == 0)
  end subroutine rm_wiener_scratch_len

  !> Error kind (one of the rm_ constants) of a status.
  function rm_error_kind(stat) result(kind)
    integer, intent(in) :: stat
    integer :: kind
    kind = int(c_error_kind(int(stat, c_int32_t)))
  end function rm_error_kind

  !> Name of the error kind of a status.
  function rm_error_kind_name(stat) result(name)
    integer, intent(in) :: stat
    character(len=:), allocatable :: name
    name = text_of(c_error_kind_name(int(stat, c_int32_t)))
  end function rm_error_kind_name

  !> Version of the C library.
  function rm_version() result(v)
    character(len=:), allocatable :: v
    v = text_of(c_version())
  end function rm_version

end module ricemath_conv
