!> Calls of the binding that do not need the fixture file: results of the C
!> library, error statuses and the length helpers.
program check_functions
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_conv
  implicit none
  integer :: failures
  failures = 0

  call methods_agree()
  call bad_input_gives_status()
  call helpers()

  if (failures > 0) then
    print '(a,i0,a)', "check_functions: ", failures, " failed"
    error stop 1
  end if
  print '(a)', "check_functions: all passed"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', "FAILED: ", what
    end if
  end subroutine expect

  !> Given one input, when each method is called, then all agree with the direct sum.
  subroutine methods_agree()
    real(c_double) :: x(7), k(3)
    real(c_double), allocatable :: want(:), got(:)
    integer :: st, mode, i
    x = [(real(mod(i * 7, 11), c_double) - 4.5_c_double, i=1, 7)]
    k = [0.25_c_double, -1.5_c_double, 2.0_c_double]
    do mode = rm_full, rm_valid
      call rm_convolve(x, k, mode, want, st)
      call expect(st == rm_ok, "convolve status")
      call rm_fftconvolve(x, k, mode, got, st)
      call expect(st == rm_ok .and. close(got, want), "fftconvolve")
      call rm_oaconvolve(x, k, mode, got, st)
      call expect(st == rm_ok .and. close(got, want), "oaconvolve")
      call rm_convolve_auto(x, k, mode, got, st)
      call expect(st == rm_ok .and. close(got, want), "convolve_auto")
      call rm_correlate(x, k, mode, want, st)
      call expect(st == rm_ok, "correlate status")
      call rm_fftcorrelate(x, k, mode, got, st)
      call expect(st == rm_ok .and. close(got, want), "fftcorrelate")
      call rm_oacorrelate(x, k, mode, got, st)
      call expect(st == rm_ok .and. close(got, want), "oacorrelate")
      call rm_correlate_auto(x, k, mode, got, st)
      call expect(st == rm_ok .and. close(got, want), "correlate_auto")
    end do
    call rm_convolve([1.0_c_double, 2.0_c_double, 3.0_c_double], &
                     [0.0_c_double, 1.0_c_double, 0.5_c_double], rm_full, got, st)
    call expect(st == rm_ok .and. size(got) == 5, "full length")
    call expect(close(got, [0.0_c_double, 1.0_c_double, 2.5_c_double, 4.0_c_double, &
                            1.5_c_double]), "convolve example")
    call rm_circular_convolve([1.0_c_double, 2.0_c_double, 3.0_c_double], &
                              [0.0_c_double, 1.0_c_double, 0.0_c_double], got, st)
    call expect(st == rm_ok .and. close(got, [3.0_c_double, 1.0_c_double, 2.0_c_double]), &
                "circular shift")
    call rm_circular_correlate(x, k, got, st)
    call expect(st == rm_ok .and. size(got) == 7, "circular correlate")
    call rm_overlap_save(x, k, 4, got, st)
    call expect(st == rm_ok .and. size(got) > 0, "overlap_save")
    call rm_wiener_deconvolve(x(:4), k, 1.0e6_c_double, got, st)
    call expect(st == rm_ok .and. size(got) == 4, "wiener_deconvolve")
  end subroutine methods_agree

  !> Given input the C library rejects, when a routine is called, then it returns a status.
  subroutine bad_input_gives_status()
    real(c_double) :: x(3), none(0)
    real(c_double), allocatable :: y(:)
    character(len=200) :: msg
    integer :: st, i
    x = [1.0_c_double, 2.0_c_double, 3.0_c_double]
    call rm_convolve(none, x, rm_full, y, st, msg)
    call expect(st == rm_invalid_input .and. size(y) == 0, "empty signal")
    call expect(len_trim(msg) > 0, "message for empty signal")
    call rm_convolve(x, none, rm_full, y, st)
    call expect(st == rm_invalid_input, "empty kernel")
    call rm_convolve(x, x, 9, y, st)
    call expect(st /= rm_ok, "unknown mode")
    call rm_fftconvolve(x, [(1.0_c_double, i=1, 5)], rm_valid, y, st)
    call expect(st /= rm_ok, "valid mode with a long kernel")
    call rm_circular_convolve(none, x, y, st)
    call expect(st /= rm_ok, "circular empty")
    call rm_overlap_save(x, x, 0, y, st)
    call expect(st /= rm_ok, "block of zero")
    call rm_wiener_deconvolve(x, x, -1.0_c_double, y, st)
    call expect(st /= rm_ok, "negative snr")
    call expect(rm_error_kind_name(rm_invalid_input) /= "", "kind name")
  end subroutine bad_input_gives_status

  subroutine helpers()
    integer :: n, st
    call rm_output_len(10, 3, rm_full, n, st)
    call expect(st == rm_ok .and. n == 12, "output_len full")
    call rm_output_len(10, 3, rm_same, n, st)
    call expect(st == rm_ok .and. n == 10, "output_len same")
    call rm_output_len(10, 3, rm_valid, n, st)
    call expect(st == rm_ok .and. n == 8, "output_len valid")
    call rm_output_len(3, 10, rm_valid, n, st)
    call expect(st /= rm_ok, "output_len valid too long")
    call rm_output_len(0, 3, rm_full, n, st)
    call expect(st /= rm_ok, "output_len empty")
    call rm_fft_len(10, 3, n, st)
    call expect(st == rm_ok .and. n >= 12, "fft_len")
    call rm_fft_scratch_len(10, 3, n, st)
    call expect(st == rm_ok .and. n >= 1, "fft_scratch_len")
    call rm_oa_block_len(100, 3, n, st)
    call expect(st == rm_ok .and. n >= 1, "oa_block_len")
    call rm_oa_scratch_len(100, 3, n, st)
    call expect(st == rm_ok .and. n >= 1, "oa_scratch_len")
    call rm_stream_scratch_len(3, 8, n, st)
    call expect(st == rm_ok, "stream_scratch_len")
    call rm_wiener_scratch_len(8, n, st)
    call expect(st == rm_ok .and. n >= 1, "wiener_scratch_len")
    call expect(len(rm_version()) > 0, "version")
  end subroutine helpers

  logical function close(a, b)
    real(c_double), intent(in) :: a(:), b(:)
    close = size(a) == size(b)
    if (close) close = all(abs(a - b) <= 1.0e-12_c_double * (1.0_c_double + abs(b)))
  end function close

end program check_functions
