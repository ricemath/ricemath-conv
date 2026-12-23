!> Replay of the real-sample rows of tests/fixtures/values.tsv through the binding.
!> The directory comes from RICEMATH_CONV_FIXTURES, else ../tests/fixtures.
program check_fixtures
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_conv
  use ricemath_conv_c
  implicit none
  integer, parameter :: ncol = 13
  character(len=:), allocatable :: line, fields(:)
  integer :: unit, ios, rows, bad, skipped
  character(len=1024) :: dir
  character(len=:), allocatable :: path
  integer :: lens(ncol), starts(ncol)

  call get_environment_variable("RICEMATH_CONV_FIXTURES", dir)
  if (len_trim(dir) == 0) dir = "../tests/fixtures"
  path = trim(dir)//"/values.tsv"
  open (newunit=unit, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print '(2a)', "cannot open ", path
    error stop 2
  end if
  rows = 0
  bad = 0
  skipped = 0
  do
    call read_line(unit, line, ios)
    if (ios /= 0) exit
    if (len(line) == 0) cycle
    if (line(1:1) == "#") cycle
    if (line(1:8) == "function") cycle
    call replay_row(line)
  end do
  close (unit)
  print '(a,i0,a,i0,a,i0,a)', "check_fixtures: ", rows, " rows replayed, ", skipped, &
    " skipped, ", bad, " failed"
  if (rows < 400 .or. bad > 0) error stop 1

contains

  subroutine read_line(u, s, st)
    integer, intent(in) :: u
    character(len=:), allocatable, intent(out) :: s
    integer, intent(out) :: st
    character(len=4096) :: buf
    integer :: n
    s = ""
    do
      read (u, '(a)', advance="no", size=n, iostat=st) buf
      if (n > 0) s = s//buf(1:n)
      if (is_iostat_eor(st)) then
        st = 0
        return
      end if
      if (st /= 0) return
    end do
  end subroutine read_line

  !> Cut a line at the tab characters.
  subroutine split(s, first, last, n)
    character(len=*), intent(in) :: s
    integer, intent(out) :: first(ncol), last(ncol), n
    integer :: i, begin
    n = 0
    begin = 1
    do i = 1, len(s) + 1
      if (i > len(s)) then
        n = n + 1
        if (n <= ncol) then
          first(n) = begin
          last(n) = i - 1
        end if
      else if (s(i:i) == char(9)) then
        n = n + 1
        if (n <= ncol) then
          first(n) = begin
          last(n) = i - 1
        end if
        begin = i + 1
      end if
    end do
  end subroutine split

  !> Parse a comma list; "empty" and "-" are no values.
  subroutine values(text, v)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: v(:)
    integer :: n, i
    if (text == "empty" .or. text == "-" .or. len(text) == 0) then
      allocate (v(0))
      return
    end if
    n = 1
    do i = 1, len(text)
      if (text(i:i) == ",") n = n + 1
    end do
    allocate (v(n))
    read (text, *) v
  end subroutine values

  subroutine replay_row(s)
    character(len=*), intent(in) :: s
    integer :: first(ncol), last(ncol), n, st, mode, block
    character(len=:), allocatable :: fn, kind, modename, param, errname, tol
    real(c_double), allocatable :: x(:), k(:), want(:), got(:), scale(:)
    real(c_double) :: snr
    logical :: ok

    call split(s, first, last, n)
    if (n < ncol) then
      bad = bad + 1
      print '(a)', "short row"
      return
    end if
    fn = s(first(1):last(1))
    kind = s(first(3):last(3))
    modename = s(first(4):last(4))
    param = s(first(5):last(5))
    errname = s(first(9):last(9))
    tol = s(first(11):last(11))
    if (kind /= "r" .or. errname == "InvalidInput:out") then
      skipped = skipped + 1
      return
    end if
    call values(s(first(6):last(6)), x)
    call values(s(first(7):last(7)), k)
    call values(s(first(10):last(10)), want)
    call values(s(first(12):last(12)), scale)
    mode = rm_full
    if (modename == "same") mode = rm_same
    if (modename == "valid") mode = rm_valid
    st = -1
    select case (fn)
    case ("convolve")
      call rm_convolve(x, k, mode, got, st)
    case ("correlate")
      call rm_correlate(x, k, mode, got, st)
    case ("fftconvolve")
      call rm_fftconvolve(x, k, mode, got, st)
    case ("fftcorrelate")
      call rm_fftcorrelate(x, k, mode, got, st)
    case ("oaconvolve")
      call rm_oaconvolve(x, k, mode, got, st)
    case ("oacorrelate")
      call rm_oacorrelate(x, k, mode, got, st)
    case ("convolve_auto")
      call rm_convolve_auto(x, k, mode, got, st)
    case ("correlate_auto")
      call rm_correlate_auto(x, k, mode, got, st)
    case ("circular_convolve")
      call rm_circular_convolve(x, k, got, st)
    case ("circular_correlate")
      call rm_circular_correlate(x, k, got, st)
    case ("overlap_save")
      read (param, *) block
      call rm_overlap_save(x, k, block, got, st)
    case ("wiener_deconvolve")
      read (param, *) snr
      call rm_wiener_deconvolve(x, k, snr, got, st)
    case default
      skipped = skipped + 1
      return
    end select
    if (errname == "-" .and. st == 0) call replay_u(fn, x, k, mode, got)
    rows = rows + 1
    if (errname /= "-") then
      ok = st /= rm_ok
    else
      ok = st == rm_ok
      if (ok) ok = within(got, want, scale, tol)
    end if
    if (.not. ok) then
      bad = bad + 1
      print '(4a,i0)', "FAILED: ", fn, " ", s(first(2):last(2)), " status ", st
    end if
  end subroutine replay_row

  subroutine replay_u(fn, x, k, mode, expected)
    use, intrinsic :: ieee_arithmetic
    character(len=*), intent(in) :: fn
    real(c_double), intent(in) :: x(:), k(:), expected(:)
    integer, intent(in) :: mode
    real(c_double), allocatable :: out(:), sd(:), work(:)
    type(rm_complex), allocatable :: sc(:)
    type(rm_detail) :: d
    integer(c_size_t) :: nx, nk, no, ns, nw, written
    integer(c_int32_t) :: status
    real(c_double) :: zero(1) = [0d0]
    if (any(.not. ieee_is_finite(x)) .or. any(.not. ieee_is_finite(k))) return
    if (any(abs(x) > 1d100) .or. any(abs(k) > 1d100)) return
    nx = size(x,kind=c_size_t); nk = size(k,kind=c_size_t); no = size(expected,kind=c_size_t)
    ns = 16384; nw = 8*(nx+nk+no)+16
    allocate(out(no), sd(no), work(nw), sc(ns))
    select case(trim(fn))
    case("convolve")
      status = rm_conv_convolve_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          int(mode,c_int32_t), &
          sd, &
          no, &
          work, &
          nw, &
          out, &
          no, &
          written, &
          d)
    case("correlate")
      status = rm_conv_correlate_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          int(mode,c_int32_t), &
          sd, &
          no, &
          work, &
          nw, &
          out, &
          no, &
          written, &
          d)
    case("fftconvolve")
      status = rm_conv_fftconvolve_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          int(mode,c_int32_t), &
          sd, &
          no, &
          work, &
          nw, &
          sc, &
          ns, &
          out, &
          no, &
          written, &
          d)
    case("fftcorrelate")
      status = rm_conv_fftcorrelate_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          int(mode,c_int32_t), &
          sd, &
          no, &
          work, &
          nw, &
          sc, &
          ns, &
          out, &
          no, &
          written, &
          d)
    case("oaconvolve")
      status = rm_conv_oaconvolve_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          int(mode,c_int32_t), &
          sd, &
          no, &
          work, &
          nw, &
          sc, &
          ns, &
          out, &
          no, &
          written, &
          d)
    case("oacorrelate")
      status = rm_conv_oacorrelate_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          int(mode,c_int32_t), &
          sd, &
          no, &
          work, &
          nw, &
          sc, &
          ns, &
          out, &
          no, &
          written, &
          d)
    case("circular_convolve")
      status = rm_conv_circular_convolve_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          sd, &
          no, &
          work, &
          nw, &
          out, &
          no, &
          written, &
          d)
    case("circular_correlate")
      status = rm_conv_circular_correlate_u( &
          x, &
          nx, &
          k, &
          nk, &
          zero, &
          1_c_size_t, &
          zero, &
          1_c_size_t, &
          sd, &
          no, &
          work, &
          nw, &
          out, &
          no, &
          written, &
          d)
    case default
      return
    end select
    if (status /= 0) error stop "uncertainty fixture status"
    if (any(sd /= 0d0)) error stop "zero uncertainty fixture"
    if (any(transfer(out,[0_c_int64_t],int(no)) /= transfer(expected,[0_c_int64_t],int(no)))) &
        error stop "uncertainty fixture bits"
  end subroutine replay_u


  !> The bound of the row against route O, as the fixture header states it.
  logical function within(got, want, scale, tol)
    real(c_double), intent(in) :: got(:), want(:), scale(:)
    character(len=*), intent(in) :: tol
    real(c_double) :: eps, tiny_v, factor, top, nrm, rule_bound
    integer :: colon, i, count
    logical :: same_class
    eps = epsilon(1.0_c_double)
    tiny_v = tiny(1.0_c_double)
    within = size(got) == size(want)
    if (.not. within) return
    colon = index(tol, ":")
    read (tol(colon + 1:), *) factor
    same_class = .true.
    do i = 1, size(want)
      if (want(i) /= want(i)) then
        if (got(i) == got(i)) same_class = .false.
      else if (abs(want(i)) > huge(1.0_c_double)) then
        if (got(i) /= want(i)) same_class = .false.
      end if
    end do
    if (.not. same_class) then
      within = .false.
      return
    end if
    if (tol(1:colon - 1) == "elem") then
      do i = 1, size(want)
        if (abs(want(i)) > huge(1.0_c_double) .or. want(i) /= want(i)) cycle
        rule_bound = factor * (eps * scale(i) + tiny_v)
        if (abs(got(i) - want(i)) > rule_bound) within = .false.
      end do
    else
      top = 0.0_c_double
      count = 0
      do i = 1, size(want)
        if (abs(want(i)) > huge(1.0_c_double) .or. want(i) /= want(i)) cycle
        top = max(top, abs(got(i) - want(i)))
      end do
      nrm = 0.0_c_double
      if (top > 0.0_c_double) then
        do i = 1, size(want)
          if (abs(want(i)) > huge(1.0_c_double) .or. want(i) /= want(i)) cycle
          nrm = nrm + ((got(i) - want(i)) / top)**2
        end do
        nrm = top * sqrt(nrm)
      end if
      rule_bound = factor * (eps * scale(1) + tiny_v)
      within = nrm <= rule_bound
    end if
  end function within

end program check_fixtures
