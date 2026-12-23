--  Tikhonov deconvolution with the strength at the corner of the L-curve
--  (src/lcurve.rs). The model is that of Wiener_Deconvolve: y is the
--  circular convolution of an unknown signal with k plus noise, with DFTs
--  of length n = y'Length, a power of two. For a strength lambda > 0 the
--  residual norm rho and the solution norm eta are, up to a constant
--  factor:
--    rho^2 = sum_f |Y|^2 (lambda / (|K|^2 + lambda))^2
--    eta^2 = sum_f |Y|^2 |K|^2 / (|K|^2 + lambda)^2
--  The corner is the point of largest curvature of (ln rho, ln eta) as
--  t = ln lambda runs over 321 equal steps from 1e-14 s to 1e2 s (s the
--  largest |K|^2), refined by the vertex of a parabola through three
--  curvatures. The norms and the search use Long_Float.

with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Lcurve with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Formula: lambda at the corner of the L-curve; Output = Wiener_
   --  Deconvolve (y, k, 1 / lambda), written to Output (first n values).
   --  Result.Value is lambda. Units: lambda has the units of k squared.
   --  Errors: Invalid_Input, in this order: y length not a nonzero power
   --  of two (name y); k empty or longer than y (name k); Scratch shorter
   --  than Wiener_Scratch_Len (n) (name scratch; No_Value when that does
   --  not fit); the curve has no corner (name y: a norm is zero or not
   --  finite, or the largest curvature is not positive or is at an end of
   --  the grid); Output shorter than n (name out); then those of Wiener_
   --  Deconvolve.
   procedure Tikhonov_Lcurve
     (Y, K    : RT.Real_Array;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out RT.Value_Result);

   procedure Tikhonov_Lcurve
     (Y, K    : RT.Complex_Array;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out RT.Value_Result);

   --  Formula: Tikhonov_Lcurve, and Out_Std (i) = sqrt (sum over j of
   --  h (i - j)^2 sd (j)^2), h = IDFT (conj (K) / (|K|^2 + lambda)), the
   --  strength lambda fixed. Std_Dev has one value or one for each
   --  sample. Work holds 2 n values, Out_Std n values. Units: those of y
   --  for Out_Std. Errors: those of Tikhonov_Lcurve, then std_dev (not
   --  one value or n values, a negative or non-finite value), out_std
   --  short, work short.
   procedure Tikhonov_Lcurve_U
     (Y, K, Std_Dev : RT.Real_Array;
      Output        : in out RT.Real_Array;
      Out_Std       : in out RT.Real_Array;
      Work          : in out RT.Real_Array;
      Scratch       : in out RT.Complex_Array;
      Result        : out RT.Value_Result);

end Ricemath_Conv.Lcurve;
