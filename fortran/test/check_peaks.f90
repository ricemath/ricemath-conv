!> Replays tests/data/baseline.tsv and tests/data/peaks.tsv (read in place) through the C ABI of the
!> baseline, peak and noise functions, at the tolerances of tests/baseline.rs and tests/peaks.rs,
!> and checks one invalid input for each function. The data directory comes from
!> RICEMATH_CONV_DATA, else ../tests/data.
program check_peaks
  use, intrinsic :: iso_c_binding
  use ricemath_conv_c
  implicit none
  integer :: failures, checked
  character(len=1024) :: dir
  failures = 0
  checked = 0
  call get_environment_variable("RICEMATH_CONV_DATA", dir)
  if (len_trim(dir) == 0) dir = "../tests/data"
  call replay(trim(dir)//"/baseline.tsv")
  call replay(trim(dir)//"/peaks.tsv")
  call invalid_inputs()
  call expect(checked > 60, "enough reference rows replayed")
  if (failures > 0) then
    print '(a,i0,a)', "check_peaks: ", failures, " failed"
    error stop 1
  end if
  print '(a,i0,a)', "check_peaks: all passed, ", checked, " checks"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', "FAILED: ", what
    end if
    checked = checked + 1
  end subroutine expect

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
    if (len_trim(text) == 0 .or. (text(1:1) == "-" .and. len_trim(text) == 1)) return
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

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a(:), b(:), tol
    near = size(a) == size(b)
    if (near) near = all(abs(a - b) <= tol * max(1.0_c_double, abs(b)))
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
      call row(f)
    end do
    close (unit)
  end subroutine replay

  subroutine row(f)
    character(len=4096), intent(in) :: f(16)
    real(c_double), allocatable :: x(:), y(:), want(:), b(:), c(:), w(:), lim(:), v(:), sd(:)
    type(rm_peak), allocatable :: peaks(:)
    integer(c_size_t), allocatable :: iw(:)
    type(rm_detail) :: d
    integer(c_size_t) :: wrote, nw
    integer(c_int32_t) :: st
    real(c_double) :: val, sdv, p(4)
    type(rm_peak) :: pa, pb
    integer :: k
    character(len=40) :: id
    id = trim(f(1))//" "//trim(f(2))
    x = list(f(7))
    y = list(f(8))
    want = list(f(9))
    p = [(num(f(2 + k)), k=1, 4)]
    select case (trim(f(1)))
    case ("baseline_two_ranges")
      allocate (b(size(x)), c(size(x)))
      st = rm_conv_baseline_two_ranges(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), &
           p(1:2), p(3:4), b, size(b, kind=c_size_t), c, size(c, kind=c_size_t), wrote, d)
      call expect(st == 0 .and. near(b, want, 1.0e-12_c_double), trim(id))
      call expect(near(c, y - b, 1.0e-15_c_double), trim(id)//" corrected")
    case ("baseline_polynomial")
      allocate (b(size(x)), c(size(x)))
      st = rm_conv_baseline_polynomial(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), &
           whole(f(3)), whole(f(4)), b, size(b, kind=c_size_t), c, size(c, kind=c_size_t), wrote, d)
      call expect(st == 0 .and. near(b, want, 1.0e-8_c_double), trim(id))
    case ("baseline_asls")
      allocate (b(size(y)), c(size(y)))
      st = rm_conv_baseline_asls_work_len(size(y, kind=c_size_t), nw, d)
      allocate (w(nw))
      st = rm_conv_baseline_asls(y, size(y, kind=c_size_t), p(1), p(2), whole(f(5)), p(4), &
           b, size(b, kind=c_size_t), c, size(c, kind=c_size_t), w, nw, wrote, d)
      call expect(st == 0 .and. wrote >= 2 .and. wrote < 200 .and. near(b, want, 1.0e-8_c_double), trim(id))
    case ("baseline_asls_work_len")
      st = rm_conv_baseline_asls_work_len(whole(f(3)), nw, d)
      call expect(st == 0 .and. nw == whole_of(want(1)), trim(id))
    case ("baseline_blank")
      allocate (b(size(y)), c(size(y)))
      st = rm_conv_baseline_blank(y, size(y, kind=c_size_t), x, size(x, kind=c_size_t), p(1), &
           b, size(b, kind=c_size_t), c, size(c, kind=c_size_t), wrote, d)
      call expect(st == 0 .and. near(c, want, 1.0e-12_c_double), trim(id))
    case ("baseline_blank_u")
      allocate (b(size(y)), c(size(y)), v(size(y)))
      st = rm_conv_baseline_blank_u(y, size(y, kind=c_size_t), x, size(x, kind=c_size_t), p(1), &
           [p(2)], 1_c_size_t, [p(3)], 1_c_size_t, b, size(b, kind=c_size_t), c, size(c, kind=c_size_t), &
           v, size(v, kind=c_size_t), wrote, d)
      call expect(st == 0 .and. near(v, want, 1.0e-12_c_double), trim(id))
    case ("find_peaks")
      if (trim(f(2)) == "gauss") return
      allocate (peaks(512), iw(2 * size(x)))
      lim = [p(4), p(2), p(3), ieee_nan(), p(1)]
      st = rm_conv_find_peaks(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), lim, peaks, &
           512_c_size_t, iw, size(iw, kind=c_size_t), wrote, d)
      call expect(st == 0 .and. int(wrote) * 10 == size(want), trim(id)//" count")
      if (st == 0 .and. int(wrote) * 10 == size(want)) then
        do k = 1, int(wrote)
          call expect(peaks(k)%index == whole_of(want(10 * k - 9)) .and. &
                      peaks(k)%left_base == whole_of(want(10 * k - 4)) .and. &
                      peaks(k)%right_base == whole_of(want(10 * k - 3)), trim(id)//" index")
          call expect(near([peaks(k)%position, peaks(k)%height, peaks(k)%fit_height, peaks(k)%prominence, &
                            peaks(k)%width, peaks(k)%left_x, peaks(k)%right_x], &
                           [want(10 * k - 8:10 * k - 5), want(10 * k - 2:10 * k)], 1.0e-12_c_double), &
                      trim(id)//" values")
        end do
      end if
    case ("find_peaks_work_len")
      st = rm_conv_find_peaks_work_len(whole(f(3)), nw, d)
      call expect(st == 0 .and. nw == whole_of(want(1)), trim(id))
    case ("peak_area", "peak_area_baseline")
      if (trim(f(1)) == "peak_area") then
        st = rm_conv_peak_area(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), p(1), p(2), val, d)
      else
        st = rm_conv_peak_area_baseline(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), p(1), p(2), val, d)
      end if
      call expect(st == 0 .and. near([val], want(1:1), 1.0e-12_c_double), trim(id))
    case ("peak_area_u", "peak_area_baseline_u")
      sd = [p(3)]
      if (trim(f(1)) == "peak_area_u") then
        st = rm_conv_peak_area_u(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), sd, 1_c_size_t, &
             p(1), p(2), val, sdv, d)
      else
        st = rm_conv_peak_area_baseline_u(x, size(x, kind=c_size_t), y, size(y, kind=c_size_t), sd, &
             1_c_size_t, p(1), p(2), val, sdv, d)
      end if
      call expect(st == 0 .and. near([val, sdv], want(1:2), 1.0e-12_c_double), trim(id))
    case ("peak_resolution")
      pa = make_peak(p(1), p(2))
      pb = make_peak(p(3), p(4))
      st = rm_conv_peak_resolution(pa, pb, val, d)
      call expect(st == 0 .and. near([val], want(1:1), 1.0e-12_c_double), trim(id))
    case ("peak_resolution_u")
      pa = make_peak(p(1), p(2))
      pb = make_peak(p(3), p(4))
      st = rm_conv_peak_resolution_u(pa, pb, x, y, val, sdv, d)
      call expect(st == 0 .and. near([val, sdv], want(1:2), 1.0e-12_c_double), trim(id))
    case ("noise_std")
      st = rm_conv_noise_std(y, size(y, kind=c_size_t), val, d)
      call expect(st == 0 .and. near([val], want(1:1), 1.0e-12_c_double), trim(id))
    case ("peak_snr")
      pa = rm_peak(0, 0, 0, 0.0_c_double, 0.0_c_double, 0.0_c_double, p(1), 0.0_c_double, 0.0_c_double, 0.0_c_double)
      st = rm_conv_peak_snr(pa, p(2), val, d)
      call expect(st == 0 .and. near([val], want(1:1), 1.0e-12_c_double), trim(id))
    case ("peak_snr_u")
      pa = rm_peak(0, 0, 0, 0.0_c_double, 0.0_c_double, 0.0_c_double, p(1), 0.0_c_double, 0.0_c_double, 0.0_c_double)
      st = rm_conv_peak_snr_u(pa, p(2), p(3), p(4), val, sdv, d)
      call expect(st == 0 .and. near([val, sdv], want(1:2), 1.0e-12_c_double), trim(id))
    end select
  end subroutine row

  function whole_of(v) result(n)
    real(c_double), intent(in) :: v
    integer(c_size_t) :: n
    n = int(nint(v), c_size_t)
  end function whole_of

  function ieee_nan() result(v)
    real(c_double) :: v
    v = transfer(int(z'7FF8000000000000', c_int64_t), v)
  end function ieee_nan

  function make_peak(position, width) result(q)
    real(c_double), intent(in) :: position, width
    type(rm_peak) :: q
    q = rm_peak(0, 0, 0, position, 0.0_c_double, 0.0_c_double, 0.0_c_double, width, 0.0_c_double, 0.0_c_double)
  end function make_peak

  !> Given an invalid input, when a function is called, then the status is not zero.
  subroutine invalid_inputs()
    type(rm_detail) :: d
    type(rm_peak) :: q
    integer(c_size_t) :: wrote
    real(c_double) :: y(3), b(3), c(3), val, w(18)
    integer(c_size_t) :: iw(6)
    type(rm_peak) :: peaks(4)
    y = [1.0_c_double, 2.0_c_double, 1.0_c_double]
    q = make_peak(1.0_c_double, 0.0_c_double)
    call expect(rm_conv_noise_std(y, 0_c_size_t, val, d) /= 0, "noise_std empty")
    call expect(rm_conv_peak_snr(q, 0.0_c_double, val, d) /= 0, "peak_snr zero noise")
    call expect(rm_conv_peak_area(y, 3_c_size_t, y, 3_c_size_t, 2.0_c_double, 1.0_c_double, val, d) /= 0, &
                "peak_area reversed range")
    call expect(rm_conv_peak_area_baseline(y, 3_c_size_t, y, 2_c_size_t, 0.0_c_double, 1.0_c_double, val, d) /= 0, &
                "peak_area_baseline length")
    call expect(rm_conv_peak_resolution(q, q, val, d) /= 0, "peak_resolution zero width")
    call expect(rm_conv_baseline_blank(y, 3_c_size_t, y, 2_c_size_t, 1.0_c_double, b, 3_c_size_t, c, 3_c_size_t, &
                wrote, d) /= 0, "baseline_blank length")
    call expect(rm_conv_baseline_polynomial(y, 3_c_size_t, y, 3_c_size_t, 9_c_size_t, 0_c_size_t, b, 3_c_size_t, &
                c, 3_c_size_t, wrote, d) /= 0, "baseline_polynomial degree")
    call expect(rm_conv_baseline_two_ranges(y, 3_c_size_t, y, 2_c_size_t, [0.0_c_double, 1.0_c_double], &
                [1.0_c_double, 2.0_c_double], b, 3_c_size_t, c, 3_c_size_t, wrote, d) /= 0, &
                "baseline_two_ranges length")
    call expect(rm_conv_baseline_asls(y, 3_c_size_t, -1.0_c_double, 0.01_c_double, 10_c_size_t, 1.0e-6_c_double, b, &
                3_c_size_t, c, 3_c_size_t, w, 18_c_size_t, wrote, d) /= 0, "baseline_asls lambda")
    call expect(rm_conv_find_peaks(y, 3_c_size_t, y, 2_c_size_t, [ieee_nan(), ieee_nan(), ieee_nan(), ieee_nan(), &
                0.5_c_double], peaks, 4_c_size_t, iw, 6_c_size_t, wrote, d) /= 0, "find_peaks length")
  end subroutine invalid_inputs
end program check_peaks
