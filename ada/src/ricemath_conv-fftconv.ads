--  Linear convolution and correlation by one FFT of length L (zero
--  padding, no wrap-around), and the radix-2 FFT it uses (src/fftconv.rs,
--  src/fft.rs). L = Fft_Len (nx, nk) is a power of two. The scratch is
--  [a: L | b: L | w: L / 2] complex values.
--
--  Accuracy: a norm bound, not an elementwise one. When a sample of x or
--  k is not finite, every output is NaN, without a transform.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Fftconv with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Formula: W (j) = (cos t, -sin t), t = 2 pi (j / n) in Long_Float,
   --  n = 2 W'Length, rounded to the type. Units: radians.
   procedure Twiddles (W : in out RT.Complex_Array);

   --  Formula: the in-place radix-2 FFT of Data; forward: the sum of
   --  data (t) exp (-2 pi i t f / n); inverse: the sign +, not scaled.
   --  W holds the twiddles of n = Data'Length. Errors: Invalid_Input
   --  data when n is not a power of two; w when W'Length /= n / 2.
   procedure Fft
     (Data    : in out RT.Complex_Array;
      W       : RT.Complex_Array;
      Inverse : Boolean;
      Result  : out Status);

   --  Formula: checks Scratch'Length >= 2 n + n / 2 and fills the last
   --  n / 2 values with the twiddles of n. Errors: Invalid_Input scratch
   --  when it is too short. Units: complex values.
   procedure Split_Scratch
     (Scratch : in out RT.Complex_Array;
      N       : Modes.Size;
      Result  : out Status);

   --  Formula: Dst = Src as complex values, then zeros; with Reverse_Conj
   --  the values conj (src (len - 1 - j)), the kernel of a correlation.
   procedure Load
     (Dst          : out RT.Complex_Array;
      Src          : RT.Real_Array;
      Reverse_Conj : Boolean);

   procedure Load
     (Dst          : out RT.Complex_Array;
      Src          : RT.Complex_Array;
      Reverse_Conj : Boolean);

   --  Formula: Output (i) is full output Start + i of the convolution of
   --  x with k, by one FFT of length L = Fft_Len (nx, nk), as Direct_Sums
   --  within the norm bound. Units: those of x times those of k. Errors:
   --  Invalid_Input, in this order: x or k empty; k longer than x with
   --  Valid (name k); Output shorter than n (name out); scratch too
   --  short. No_Value when L does not fit. Result.Value is n.
   procedure Fftconvolve
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Fftconvolve
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: Fftconvolve (x, reverse (conj (k))). Errors: as
   --  Fftconvolve.
   procedure Fftcorrelate
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Fftcorrelate
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

end Ricemath_Conv.Fftconv;
