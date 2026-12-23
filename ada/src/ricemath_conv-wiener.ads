--  Wiener deconvolution, the GCV score of circular Tikhonov smoothing and
--  Richardson-Lucy deconvolution (src/wiener.rs). The model: y is the
--  circular convolution of an unknown x with k (zero padded to n = y'Length)
--  plus noise. The DFTs have length n, a power of two. The scratch of the
--  FFT functions holds at least Wiener_Scratch_Len (n) complex values.
--  Non-finite samples of y or k are not checked: they spread to the outputs.

with Ricemath_Conv.Circular;
with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Wiener with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   package F is new Ricemath_Conv.Fftconv (RT);

   package C is new Ricemath_Conv.Circular (RT);

   --  Formula: Output = IDFT (Y conj (K) / (|K|^2 + 1 / snr)) / n, with
   --  DFTs of length n = Y'Length; a real sample returns the real part.
   --  Units: those of y divided by those of k; snr has no unit. Errors:
   --  Invalid_Input, in this order: y empty or n not a power of two (name
   --  y); k empty or longer than y (name k); snr not finite or not above 0
   --  (name snr); Output shorter than n (name out); Scratch shorter than
   --  Wiener_Scratch_Len (n) (name scratch). No_Value when that length
   --  does not fit. Result.Value is n; an output tail is not changed.
   procedure Wiener_Deconvolve
     (Y, K    : RT.Real_Array;
      Snr     : RT.Real;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Wiener_Deconvolve
     (Y, K    : RT.Complex_Array;
      Snr     : RT.Real;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: as Wiener_Deconvolve, with nsr (f) in place of 1 / snr at
   --  DFT index f. Units: nsr has no unit. Errors: as Wiener_Deconvolve,
   --  and the name nsr (third check) when Nsr'Length /= n or a value is
   --  not finite or not above 0.
   procedure Wiener_Deconvolve_Nsr
     (Y, K    : RT.Real_Array;
      Nsr     : RT.Real_Array;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Wiener_Deconvolve_Nsr
     (Y, K    : RT.Complex_Array;
      Nsr     : RT.Real_Array;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: num / (tr tr) with r = lambda / (|K|^2 + lambda), summed in
   --  DFT order: num = num + |Y|^2 r r, tr = tr + r. Units: those of y
   --  squared; lambda has the units of k squared. Errors: as
   --  Wiener_Deconvolve for y, k, lambda (name lambda) and scratch; there
   --  is no output.
   procedure Tikhonov_Gcv
     (Y, K    : RT.Real_Array;
      Lambda  : RT.Real;
      Scratch : in out RT.Complex_Array;
      Result  : out RT.Value_Result);

   procedure Tikhonov_Gcv
     (Y, K    : RT.Complex_Array;
      Lambda  : RT.Real;
      Scratch : in out RT.Complex_Array;
      Result  : out RT.Value_Result);

   --  Formula: u = y, then Iterations times: c = y / (k circular-convolved
   --  with u), 0 where the divisor is not above 0; u = u * (k
   --  circular-correlated with c). Units: those of y (k has no unit).
   --  Scratch holds c and the correlation, n values each. Errors:
   --  Invalid_Input, in this order, before any write: y empty, or with a
   --  sample not finite or below 0 (name y); k empty, longer than y, or
   --  with a sample not finite or below 0 (name k); the sum of k not above
   --  0 (name k); Iterations 0 (name iterations); Output shorter than n
   --  (name out); Scratch shorter than 2 n (name scratch). Result.Value is
   --  n.
   procedure Richardson_Lucy
     (Y, K       : RT.Real_Array;
      Iterations : Modes.Size;
      Output     : in out RT.Real_Array;
      Scratch    : in out RT.Real_Array;
      Result     : out Modes.Size_Result);

end Ricemath_Conv.Wiener;
