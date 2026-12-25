!> Replays tests/data/resample.tsv and tests/data/smoothing.tsv (read in place) through the C ABI of
!> the resampling and smoothing functions, at the tolerances of tests/resample.rs and
!> tests/smoothing.rs, and checks invalid inputs. The data directory comes from
!> RICEMATH_CONV_DATA, else ../tests/data.
program check_resample
  use, intrinsic :: iso_c_binding
  use ricemath_conv_c
  implicit none
  integer :: failures, checked
  character(len=1024) :: dir
  failures = 0
  checked = 0
  call get_environment_variable("RICEMATH_CONV_DATA", dir)
  if (len_trim(dir) == 0) dir = "../tests/data"
  call replay(trim(dir)//"/resample.tsv")
  call replay(trim(dir)//"/smoothing.tsv")
  call invalid_inputs()
  call expect(checked > 60, "enough reference rows replayed")
  if (failures > 0) then
    print '(a,i0,a)', "check_resample: ", failures, " failed"
    error stop 1
  end if
  print '(a,i0,a)', "check_resample: all passed, ", checked, " checks"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', "FAILED: ", what
    end if
  end subroutine expect

  !> Split a tab separated line into fields.
  subroutine split(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=4096), intent(out) :: fields(16)
    integer, intent(out) :: n
    integer :: a, b
    n = 0
    a = 1
    do
      b = index(line(a:), char(9))
      n = n + 1
      if (b == 0) then
        fields(n) = line(a:)
        exit
      end if
      fields(n) = line(a:a + b - 2)
      a = a + b
      if (n == 16) exit
    end do
  end subroutine split

  function count_list(text) result(n)
    character(len=*), intent(in) :: text
    integer :: n, i
    n = 0
    if (text(1:1) == "-" .and. len_trim(text) == 1) return
    n = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ",") n = n + 1
    end do
  end function count_list

  function list(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: v(:)
    character(len=len(text)) :: t
    integer :: i
    allocate (v(count_list(text)))
    if (size(v) == 0) return
    t = text
    do i = 1, len(t)
      if (t(i:i) == ",") t(i:i) = " "
    end do
    read (t, *) v
  end function list

  function num(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function num

  function whole(text) result(v)
    character(len=*), intent(in) :: text
    integer(c_size_t) :: v
    v = int(nint(num(text)), c_size_t)
  end function whole

  function edge_code(text) result(v)
    character(len=*), intent(in) :: text
    integer(c_int32_t) :: v
    select case (trim(text))
    case ("reflect"); v = 0
    case ("nearest"); v = 1
    case ("constant"); v = 2
    case ("periodic"); v = 3
    case default; v = 4
    end select
  end function edge_code

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a(:), b(:), tol
    near = size(a) == size(b)
    if (near) near = all(abs(a - b) <= tol)
  end function near

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=16384) :: line
    character(len=4096) :: f(16)
    integer :: unit, ios, n
    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      print '(2a)', "cannot open ", path
      error stop 2
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. len_trim(line) == 0) cycle
      call split(trim(line), f, n)
      call row(f, n)
    end do
    close (unit)
  end subroutine replay

  subroutine row(f, n)
    character(len=4096), intent(in) :: f(16)
    integer, intent(in) :: n
    real(c_double), allocatable :: x(:), h(:), want(:), got(:), s(:), kern(:), wk(:), d2(:), f32want(:)
    real(c_float), allocatable :: x32(:), h32(:), got32(:)
    integer(c_size_t) :: up, down, written, len_out, nw
    integer(c_int32_t) :: st
    type(rm_detail) :: det
    real(c_double) :: scale
    character(len=64) :: fn
    fn = f(1)
    select case (trim(fn))
    case ("upfirdn")
      up = whole(f(3)); down = whole(f(4)); x = list(f(6)); h = list(f(7)); want = list(f(8))
      allocate (got(size(want)))
      st = rm_conv_upfirdn(x, int(size(x), c_size_t), h, int(size(h), c_size_t), up, down, got, &
                           int(size(got), c_size_t), written, det)
      call expect(st == 0 .and. int(written) == size(want), trim(f(2))//" upfirdn status")
      call expect(near(got, want, 0.0_c_double), trim(f(2))//" upfirdn exact")
      x32 = real(x, c_float); h32 = real(h, c_float); allocate (got32(size(want)))
      st = rm_conv_upfirdn_f32(x32, int(size(x), c_size_t), h32, int(size(h), c_size_t), up, down, got32, &
                               int(size(got32), c_size_t), written, det)
      call expect(st == 0 .and. all(real(got32, c_double) == want), trim(f(2))//" upfirdn f32 exact")
      checked = checked + 2
    case ("upfirdn_len")
      up = whole(f(3)); down = whole(f(4)); x = list(f(5))
      st = rm_conv_upfirdn_len(int(x(1), c_size_t), int(x(2), c_size_t), up, down, len_out, det)
      call expect(st == 0 .and. real(len_out, c_double) == num(f(8)), trim(f(2))//" upfirdn_len")
      checked = checked + 1
    case ("resample_poly_len")
      st = rm_conv_resample_poly_len(whole(f(5)), whole(f(3)), whole(f(4)), len_out, det)
      call expect(st == 0 .and. real(len_out, c_double) == num(f(8)), trim(f(2))//" resample_poly_len")
      checked = checked + 1
    case ("kaiser_filter_len")
      st = rm_conv_kaiser_filter_len(whole(f(3)), whole(f(4)), whole(f(5)), len_out, det)
      call expect(st == 0 .and. real(len_out, c_double) == num(f(8)), trim(f(2))//" kaiser_filter_len")
      checked = checked + 1
    case ("kaiser_lowpass")
      want = list(f(8)); scale = num(f(9)); x = list(f(5))
      allocate (got(size(want)))
      st = rm_conv_kaiser_lowpass(whole(f(3)), whole(f(4)), int(x(1), c_size_t), x(2), got, &
                                  int(size(got), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double * max(scale, 1.0_c_double)), &
                  trim(f(2))//" kaiser_lowpass")
      checked = checked + 1
    case ("resample_poly")
      up = whole(f(3)); down = whole(f(4)); x = list(f(6)); h = list(f(7)); want = list(f(8))
      scale = num(f(9)); allocate (got(size(want)))
      st = rm_conv_resample_poly(x, int(size(x), c_size_t), up, down, h, int(size(h), c_size_t), got, &
                                 int(size(got), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double * scale), trim(f(2))//" resample_poly")
      checked = checked + 1
    case ("resample_poly_kaiser")
      up = whole(f(3)); down = whole(f(4)); s = list(f(5)); x = list(f(6)); want = list(f(8))
      scale = num(f(9)); allocate (got(size(want)))
      allocate (kern(int(rm_filter_len(up, down, int(s(1), c_size_t)))))
      st = rm_conv_resample_poly_kaiser(x, int(size(x), c_size_t), up, down, int(s(1), c_size_t), s(2), got, &
                                        int(size(got), c_size_t), kern, int(size(kern), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double * scale), trim(f(2))//" resample_poly_kaiser")
      checked = checked + 1
    case ("resample_fourier")
      x = list(f(6)); want = list(f(8)); scale = num(f(9)); allocate (got(size(want)))
      st = rm_conv_resample_fourier(x, int(size(x), c_size_t), got, int(size(got), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double * max(scale, 1.0_c_double)), &
                  trim(f(2))//" resample_fourier")
      checked = checked + 1
    case ("upfirdn_u")
      up = whole(f(3)); down = whole(f(4)); s = list(f(5)); x = list(f(6)); h = list(f(7)); want = list(f(8))
      allocate (got(size(want)), d2(size(want)))
      if (size(s) == 1 .and. size(x) > 1) s = [(s(1), nw=1, size(x))]
      st = rm_conv_upfirdn_u(x, int(size(x), c_size_t), h, int(size(h), c_size_t), up, down, s, &
                             int(size(s), c_size_t), got, int(size(got), c_size_t), d2, int(size(d2), c_size_t), &
                             written, det)
      call expect(st == 0 .and. int(written) == size(want), trim(f(2))//" upfirdn_u status")
      checked = checked + 1
    case ("savgol_coeffs_work_len")
      st = rm_conv_savgol_coeffs_work_len(whole(f(3)), whole(f(4)), len_out, det)
      call expect(st == 0 .and. real(len_out, c_double) == num(f(10)), trim(f(2))//" savgol_coeffs_work_len")
      checked = checked + 1
    case ("savgol_filter_work_len")
      st = rm_conv_savgol_filter_work_len(whole(f(3)), whole(f(4)), len_out, det)
      call expect(st == 0 .and. real(len_out, c_double) == num(f(10)), trim(f(2))//" savgol_filter_work_len")
      checked = checked + 1
    case ("savgol_coeffs")
      want = list(f(10)); allocate (got(size(want)))
      st = rm_conv_savgol_filter_work_len(whole(f(3)), whole(f(4)), len_out, det)
      allocate (wk(len_out + 64))
      st = rm_conv_savgol_coeffs(whole(f(3)), whole(f(4)), whole(f(5)), num(f(6)), got, &
                                 int(size(got), c_size_t), wk, int(size(wk), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double), trim(f(2))//" savgol_coeffs")
      checked = checked + 1
    case ("savgol_filter")
      x = list(f(8)); want = list(f(10)); allocate (got(size(want)))
      st = rm_conv_savgol_filter_work_len(whole(f(3)), whole(f(4)), len_out, det)
      allocate (wk(len_out + 64))
      st = rm_conv_savgol_filter(x, int(size(x), c_size_t), whole(f(3)), whole(f(4)), whole(f(5)), num(f(6)), &
                                 edge_code(f(7)), 0.0_c_double, got, int(size(got), c_size_t), wk, &
                                 int(size(wk), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-12_c_double), trim(f(2))//" savgol_filter")
      checked = checked + 1
    case ("gaussian_kernel_len")
      st = rm_conv_gaussian_kernel_len(num(f(3)), num(f(5)), len_out, det)
      call expect(st == 0 .and. real(len_out, c_double) == num(f(10)), trim(f(2))//" gaussian_kernel_len")
      checked = checked + 1
    case ("gaussian_kernel")
      want = list(f(10)); allocate (got(size(want)))
      st = rm_conv_gaussian_kernel(num(f(3)), whole(f(4)), num(f(5)), got, int(size(got), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double), trim(f(2))//" gaussian_kernel")
      checked = checked + 1
    case ("gaussian_filter_1d")
      x = list(f(8)); want = list(f(10)); allocate (got(size(want)))
      st = rm_conv_gaussian_kernel_len(num(f(3)), num(f(5)), len_out, det)
      allocate (kern(len_out))
      st = rm_conv_gaussian_filter_1d(x, int(size(x), c_size_t), num(f(3)), whole(f(4)), num(f(5)), &
                                      edge_code(f(7)), 0.0_c_double, kern, int(size(kern), c_size_t), got, &
                                      int(size(got), c_size_t), written, det)
      call expect(st == 0 .and. near(got, want, 1.0e-13_c_double), trim(f(2))//" gaussian_filter_1d")
      checked = checked + 1
    end select
    if (.false.) print *, n
  end subroutine row

  function rm_filter_len(up, down, half) result(n)
    integer(c_size_t), intent(in) :: up, down, half
    integer(c_size_t) :: n
    type(rm_detail) :: det
    integer(c_int32_t) :: st
    st = rm_conv_kaiser_filter_len(up, down, half, n, det)
  end function rm_filter_len

  !> Given bad arguments, when the functions run, then each returns a non-zero status and leaves
  !> the written count alone.
  subroutine invalid_inputs()
    real(c_double) :: x(2), h(1), out(4)
    integer(c_size_t) :: written, len_out
    integer(c_int32_t) :: st
    type(rm_detail) :: det
    x = [1.0_c_double, 2.0_c_double]; h = [1.0_c_double]; written = 7
    st = rm_conv_resample_poly(x, 2_c_size_t, 0_c_size_t, 1_c_size_t, h, 1_c_size_t, out, 4_c_size_t, written, det)
    call expect(st /= 0 .and. written == 7, "resample_poly up = 0 is invalid")
    st = rm_conv_upfirdn_len(2_c_size_t, 1_c_size_t, 1_c_size_t, 0_c_size_t, len_out, det)
    call expect(st /= 0, "upfirdn_len down = 0 is invalid")
    st = rm_conv_gaussian_kernel_len(-1.0_c_double, 4.0_c_double, len_out, det)
    call expect(st /= 0, "gaussian_kernel_len negative sigma is invalid")
    checked = checked + 3
  end subroutine invalid_inputs

end program check_resample
