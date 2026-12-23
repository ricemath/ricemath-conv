program check_uncertainty
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_conv_c
  implicit none
  integer(c_int32_t) :: st
  integer(c_size_t) :: n
  type(rm_detail) :: d
  integer :: i, j
  real(c_double) :: x(3) = [1d0, 2d0, 3d0], k(2) = [1d0, 2d0]
  real(c_double) :: sx(3) = [0.125d0,0d0,0d0], sk(1) = [0d0]
  real(c_double) :: out(4), plain(4), sd(4), work(128), v(4)
  real(c_float) :: xf(3), kf(2), sxf(3), skf(1), of(4), pf(4), sf(4), wf(128)
  type(rm_complex) :: sc(64)
  type(rm_complex_f32) :: scf(64)
  integer(c_size_t) :: shape(3) = [1_c_size_t, 1_c_size_t, 3_c_size_t]
  integer(c_size_t) :: ks(3) = [1_c_size_t, 1_c_size_t, 2_c_size_t]
  integer(c_int64_t) :: ix(2) = [1_c_int64_t, -2_c_int64_t], ik(2) = [3_c_int64_t, 4_c_int64_t]
  integer(c_int64_t) :: lo(3), hi(3), isc(1024)
  xf = real(x, c_float); kf = real(k, c_float); sxf = real(sx,c_float); skf = real(sk,c_float)
  ! Given independent errors, when convolve runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_convolve( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      0_c_int32_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve status"
  st = rm_conv_convolve_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_convolve_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      0_c_int32_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_f32 status"
  st = rm_conv_convolve_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  ! Given independent errors, when correlate runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+1-j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_correlate( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      0_c_int32_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_correlate status"
  st = rm_conv_correlate_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_correlate_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_correlate_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      0_c_int32_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_correlate_f32 status"
  st = rm_conv_correlate_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_correlate_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  ! Given independent errors, when fftconvolve runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_fftconvolve( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      0_c_int32_t, &
      sc, &
      64_c_size_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftconvolve status"
  st = rm_conv_fftconvolve_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      sc, &
      64_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftconvolve_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_fftconvolve_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      0_c_int32_t, &
      scf, &
      64_c_size_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftconvolve_f32 status"
  st = rm_conv_fftconvolve_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      scf, &
      64_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftconvolve_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  ! Given independent errors, when fftcorrelate runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+1-j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_fftcorrelate( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      0_c_int32_t, &
      sc, &
      64_c_size_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftcorrelate status"
  st = rm_conv_fftcorrelate_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      sc, &
      64_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftcorrelate_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_fftcorrelate_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      0_c_int32_t, &
      scf, &
      64_c_size_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftcorrelate_f32 status"
  st = rm_conv_fftcorrelate_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      scf, &
      64_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_fftcorrelate_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  ! Given independent errors, when oaconvolve runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_oaconvolve( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      0_c_int32_t, &
      sc, &
      64_c_size_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oaconvolve status"
  st = rm_conv_oaconvolve_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      sc, &
      64_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oaconvolve_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_oaconvolve_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      0_c_int32_t, &
      scf, &
      64_c_size_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oaconvolve_f32 status"
  st = rm_conv_oaconvolve_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      scf, &
      64_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oaconvolve_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  ! Given independent errors, when oacorrelate runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+1-j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_oacorrelate( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      0_c_int32_t, &
      sc, &
      64_c_size_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oacorrelate status"
  st = rm_conv_oacorrelate_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      sc, &
      64_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oacorrelate_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_oacorrelate_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      0_c_int32_t, &
      scf, &
      64_c_size_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oacorrelate_f32 status"
  st = rm_conv_oacorrelate_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      scf, &
      64_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_oacorrelate_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  ! Given independent errors, when circular_convolve runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = modulo(i+j,3)
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_circular_convolve( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      plain, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_convolve status"
  st = rm_conv_circular_convolve_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      sd, &
      3_c_size_t, &
      work, &
      128_c_size_t, &
      out, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_convolve_u status"
  if (any(transfer(out(:3), [0_c_int64_t], 3) /= &
          transfer(plain(:3), [0_c_int64_t], 3))) error stop "value bits"
  if (any(abs(real(sd(:3),c_double)**2-v(:3)) > 1d-12)) error stop "variance"
  st = rm_conv_circular_convolve_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      pf, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_convolve_f32 status"
  st = rm_conv_circular_convolve_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      sf, &
      3_c_size_t, &
      wf, &
      128_c_size_t, &
      of, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_convolve_u_f32 status"
  if (any(transfer(of(:3), [0_c_int32_t], 3) /= &
          transfer(pf(:3), [0_c_int32_t], 3))) error stop "value bits"
  if (any(abs(real(sf(:3),c_double)**2-v(:3)) > 1d-6)) error stop "variance"
  ! Given independent errors, when circular_correlate runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = modulo(i-j,3)
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_circular_correlate( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      plain, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_correlate status"
  st = rm_conv_circular_correlate_u( &
      x, &
      3_c_size_t, &
      k, &
      2_c_size_t, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      sd, &
      3_c_size_t, &
      work, &
      128_c_size_t, &
      out, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_correlate_u status"
  if (any(transfer(out(:3), [0_c_int64_t], 3) /= &
          transfer(plain(:3), [0_c_int64_t], 3))) error stop "value bits"
  if (any(abs(real(sd(:3),c_double)**2-v(:3)) > 1d-12)) error stop "variance"
  st = rm_conv_circular_correlate_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      pf, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_correlate_f32 status"
  st = rm_conv_circular_correlate_u_f32( &
      xf, &
      3_c_size_t, &
      kf, &
      2_c_size_t, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      sf, &
      3_c_size_t, &
      wf, &
      128_c_size_t, &
      of, &
      3_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_circular_correlate_u_f32 status"
  if (any(transfer(of(:3), [0_c_int32_t], 3) /= &
          transfer(pf(:3), [0_c_int32_t], 3))) error stop "value bits"
  if (any(abs(real(sf(:3),c_double)**2-v(:3)) > 1d-6)) error stop "variance"
  ! Given independent errors, when convolve_3d runs, then bits and direct variances agree.
  v = 0
  do i = 0, 2
    do j = 0, 1
      block
        integer :: dest
        dest = i+j
        v(dest+1) = v(dest+1) + (sx(1)*k(j+1))**2
      end block
    end do
  end do
  st = rm_conv_convolve_3d( &
      x, &
      3_c_size_t, &
      shape, &
      k, &
      2_c_size_t, &
      ks, &
      0_c_int32_t, &
      plain, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_3d status"
  st = rm_conv_convolve_3d_u( &
      x, &
      3_c_size_t, &
      shape, &
      k, &
      2_c_size_t, &
      ks, &
      sx, &
      1_c_size_t, &
      sk, &
      1_c_size_t, &
      0_c_int32_t, &
      sd, &
      4_c_size_t, &
      work, &
      128_c_size_t, &
      out, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_3d_u status"
  if (any(transfer(out(:4), [0_c_int64_t], 4) /= &
          transfer(plain(:4), [0_c_int64_t], 4))) error stop "value bits"
  if (any(abs(real(sd(:4),c_double)**2-v(:4)) > 1d-12)) error stop "variance"
  st = rm_conv_convolve_3d_f32( &
      xf, &
      3_c_size_t, &
      shape, &
      kf, &
      2_c_size_t, &
      ks, &
      0_c_int32_t, &
      pf, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_3d_f32 status"
  st = rm_conv_convolve_3d_u_f32( &
      xf, &
      3_c_size_t, &
      shape, &
      kf, &
      2_c_size_t, &
      ks, &
      sxf, &
      1_c_size_t, &
      skf, &
      1_c_size_t, &
      0_c_int32_t, &
      sf, &
      4_c_size_t, &
      wf, &
      128_c_size_t, &
      of, &
      4_c_size_t, &
      n, &
      d)
  if (st /= 0) error stop "rm_conv_convolve_3d_u_f32 status"
  if (any(transfer(of(:4), [0_c_int32_t], 4) /= &
          transfer(pf(:4), [0_c_int32_t], 4))) error stop "value bits"
  if (any(abs(real(sf(:4),c_double)**2-v(:4)) > 1d-6)) error stop "variance"
  st = rm_conv_convolve_exact(ix, 2_c_size_t, ik, 2_c_size_t, isc, 1024_c_size_t, &
      lo, hi, 3_c_size_t, n, d)
  if (st /= 0 .or. any(hi /= [0_c_int64_t,-1_c_int64_t,-1_c_int64_t])) error stop "exact high"
  if (any(lo /= [3_c_int64_t,-2_c_int64_t,-8_c_int64_t])) error stop "exact low"
  sx(1) = -1
  st = rm_conv_convolve_u(x,3_c_size_t,k,2_c_size_t,sx,1_c_size_t,sk,1_c_size_t, &
      0_c_int32_t,sd,4_c_size_t,work,128_c_size_t,out,4_c_size_t,n,d)
  if (st == 0 .or. any(d%field(1:7) /= [character(c_char) :: "s","t","d","_","d","e","v"])) &
      error stop "std_dev error"
  sx(1) = ieee_value(0d0,ieee_quiet_nan)
  st = rm_conv_convolve_u(x,3_c_size_t,k,2_c_size_t,sx,1_c_size_t,sk,1_c_size_t, &
      0_c_int32_t,sd,4_c_size_t,work,128_c_size_t,out,4_c_size_t,n,d)
  if (st == 0) error stop "invalid std_dev accepted"
  sx(1) = ieee_value(0d0,ieee_positive_inf)
  st = rm_conv_convolve_u(x,3_c_size_t,k,2_c_size_t,sx,1_c_size_t,sk,1_c_size_t, &
      0_c_int32_t,sd,4_c_size_t,work,128_c_size_t,out,4_c_size_t,n,d)
  if (st == 0) error stop "invalid std_dev accepted"
  sx(1) = 0d0
  st = rm_conv_convolve_u(x,3_c_size_t,k,2_c_size_t,sx,2_c_size_t,sk,1_c_size_t, &
      0_c_int32_t,sd,4_c_size_t,work,128_c_size_t,out,4_c_size_t,n,d)
  if (st == 0) error stop "invalid std_dev accepted"
  print *, "check_uncertainty: all passed"
end program
