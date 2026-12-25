program resample_example
  use, intrinsic :: iso_c_binding
  use ricemath_conv_c
  implicit none
  real(c_double) :: x(3), h(2), out(4)
  integer(c_size_t) :: written, need
  integer(c_int32_t) :: status
  type(rm_detail) :: detail

  x = [1.0_c_double, 2.0_c_double, 3.0_c_double]
  h = [1.0_c_double, 1.0_c_double]
  status = rm_conv_upfirdn_len(3_c_size_t, 2_c_size_t, 1_c_size_t, 1_c_size_t, need, detail)
  print '(a,i0,a,i0)', "status=", status, " length=", need
  status = rm_conv_upfirdn(x, 3_c_size_t, h, 2_c_size_t, 1_c_size_t, 1_c_size_t, out, 4_c_size_t, written, detail)
  print '(a,i0,a,i0)', "status=", status, " written=", written
  print '(a,*(f4.1,1x))', "upfirdn=", out
  status = rm_conv_upfirdn(x, 3_c_size_t, h, 2_c_size_t, 0_c_size_t, 1_c_size_t, out, 4_c_size_t, written, detail)
  print '(a,i0)', "status=", status
end program resample_example
