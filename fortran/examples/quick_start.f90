program quick_start
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_conv
  implicit none
  real(c_double) :: signal(3), kernel(2)
  real(c_double), allocatable :: out(:)
  integer :: stat
  character(len=120) :: message

  signal = [1.0_c_double, 2.0_c_double, 3.0_c_double]
  kernel = [1.0_c_double, 1.0_c_double]
  call rm_convolve(signal, kernel, rm_full, out, stat, message)
  print '(a,i0)', "status=", stat
  print '(a,*(f4.1,1x))', "convolve=", out
  call rm_convolve(signal, [real(c_double) ::], rm_full, out, stat, message)
  print '(a,i0)', "status=", stat
  print '(a)', trim(message)
end program quick_start
