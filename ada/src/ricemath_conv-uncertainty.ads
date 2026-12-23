--  Output uncertainties of convolution, correlation and Wiener
--  deconvolution (src/uncertainty.rs). Real samples only.
--
--  Std_Dev is the standard uncertainty of each sample of the signal, in
--  the unit of the sample: one value for all samples (length 1) or one
--  value for each sample. Std_Dev_K is the same for the kernel. Each
--  value is finite and not negative, else the error names the parameter.
--  The errors of two samples are independent.
--
--  For y = x * k with both inputs uncertain:
--    var = conv (sx^2, k^2 + sk^2) + conv (x^2, sk^2)
--  A correlation uses the same sums with the correlation of the squares.
--  A small negative variance from round-off becomes zero. The output is
--  the standard uncertainty (the square root). The value part has the
--  same bits as the function without uncertainty.
--
--  Work holds the squares: 2 nx + 2 nk + nout values (U_Work_Len).

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Uncertainty with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  The score of Tikhonov_Gcv_U and its standard uncertainty.
   type Gcv_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Score : RT.Real := 0.0;
            Std   : RT.Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Formula: 2 nx + 2 nk + nout, nout = Output_Len (nx, nk, mode).
   --  Units: samples (values of Real). Errors: those of Modes.Output_Len.
   function U_Work_Len
     (Nx, Nk : Modes.Size; M : Mode) return Modes.Size_Result;

   --  Formula: Output = Convolve (x, k); Out_Std (i) = sqrt (conv (sx^2,
   --  k^2 + sk^2) (i) + conv (x^2, sk^2) (i)). Units: Output has the
   --  units of x times k; Out_Std the same. Result.Value is the output
   --  length. Errors: those of Direct_Sums.Convolve, then Invalid_Input
   --  for std_dev, std_dev_k (not one value or n values, a negative or
   --  non-finite value), out_std short, work short (in this order).
   procedure Convolve_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Convolve_U, with the correlation. Errors: those of
   --  Direct_Sums.Correlate, then as Convolve_U.
   procedure Correlate_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Convolve_U, the three sums by FFT. Errors: those of
   --  Fftconv.Fftconvolve, then as Convolve_U.
   procedure Fftconvolve_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Scratch                  : in out RT.Complex_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Correlate_U, by FFT. Errors: those of Fftcorrelate,
   --  then as Convolve_U.
   procedure Fftcorrelate_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Scratch                  : in out RT.Complex_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Convolve_U, by overlap-add. Errors: those of
   --  Oaconvolve, then as Convolve_U.
   procedure Oaconvolve_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Scratch                  : in out RT.Complex_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Correlate_U, by overlap-add. Errors: those of
   --  Oacorrelate, then as Convolve_U.
   procedure Oacorrelate_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Scratch                  : in out RT.Complex_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Convolve_U with the circular convolution; Work holds
   --  3 nx + 2 nk values. Errors: those of Circular_Convolve, then as
   --  Convolve_U.
   procedure Circular_Convolve_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: as Convolve_U with the circular correlation. Errors:
   --  those of Circular_Correlate, then as Convolve_U.
   procedure Circular_Correlate_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Result                   : out Modes.Size_Result);

   --  Formula: Output = Wiener_Deconvolve (y, k, snr); h = IDFT (conj (K)
   --  / (|K|^2 + 1 / snr)); Out_Std = sqrt (circular conv (sy^2, h^2)).
   --  Work holds 2 n values, Out_Std n values. The kernel and snr have no
   --  uncertainty. Units: those of y. Errors: those of Wiener_Deconvolve,
   --  then std_dev, out_std short, work short.
   procedure Wiener_Deconvolve_U
     (Y, K                  : RT.Real_Array;
      Snr                   : RT.Real;
      Std_Dev               : RT.Real_Array;
      Output, Out_Std, Work : in out RT.Real_Array;
      Scratch               : in out RT.Complex_Array;
      Result                : out Modes.Size_Result);

   --  Formula: as Wiener_Deconvolve_U with the noise-to-signal ratio
   --  Nsr (f) for each bin instead of 1 / snr (1 for a bin past Nsr).
   --  Errors: those of Wiener_Deconvolve_Nsr, then as Wiener_Deconvolve_U.
   procedure Wiener_Deconvolve_Nsr_U
     (Y, K, Nsr, Std_Dev    : RT.Real_Array;
      Output, Out_Std, Work : in out RT.Real_Array;
      Scratch               : in out RT.Complex_Array;
      Result                : out Modes.Size_Result);

   --  Formula: score = num / tr^2 (Tikhonov_Gcv); the gradient is
   --  2 n M y / tr^2, M circulant with the symbol r_f^2, r_f = lambda /
   --  (|K_f|^2 + lambda); Std = sqrt (sum (grad_i sy_i)^2). Work holds
   --  2 n values. Units: the score and Std are in units of y squared
   --  over the squared trace. Errors: those of Tikhonov_Gcv, then
   --  std_dev, work short.
   procedure Tikhonov_Gcv_U
     (Y, K, Std_Dev : RT.Real_Array;
      Lambda        : RT.Real;
      Work          : in out RT.Real_Array;
      Scratch       : in out RT.Complex_Array;
      Result        : out Gcv_Result);

end Ricemath_Conv.Uncertainty;
