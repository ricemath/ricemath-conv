--  Resampling (src/resample.rs): polyphase up and down sampling, Kaiser
--  low-pass design and Fourier resampling. Real samples only.
--
--  Lengths and factors are Modes.Size values. A value above 2**31 - 1
--  gives a No_Value error here. Std_Dev holds one value for all samples
--  (length 1) or one for each sample of X; each is finite and not
--  negative. The filter H is treated as exact.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Resample with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Formula: ceil (((nx - 1) up + nh) / down). Units: samples.
   --  Errors: Invalid_Input nx, nh, up, down (in this order); No_Value.
   function Upfirdn_Len
     (Nx, Nh, Up, Down : Modes.Size) return Modes.Size_Result;

   --  Formula: zeros between the samples, the filter, one value of each
   --  Down. Result.Value is the output length. Errors: those of
   --  Upfirdn_Len, then Invalid_Input out when short.
   procedure Upfirdn
     (X, H        : RT.Real_Array;
      Up, Down    : Modes.Size;
      Output      : in out RT.Real_Array;
      Result      : out Modes.Size_Result);

   --  As Upfirdn, with the standard uncertainty of each output in Out_Std.
   --  Errors: those of Upfirdn_Len, then std_dev, out, out_std.
   procedure Upfirdn_U
     (X, H, Std_Dev : RT.Real_Array;
      Up, Down      : Modes.Size;
      Output        : in out RT.Real_Array;
      Out_Std       : in out RT.Real_Array;
      Result        : out Modes.Size_Result);

   --  Formula: ceil (nx up / down). Errors: Invalid_Input nx, up, down.
   function Resample_Poly_Len
     (Nx, Up, Down : Modes.Size) return Modes.Size_Result;

   --  Formula: 2 half_width max (up, down) + 1 for the reduced ratio.
   function Kaiser_Filter_Len
     (Up, Down, Half_Width : Modes.Size) return Modes.Size_Result;

   --  Formula: Kaiser-windowed sinc with gain up; beta in 0 .. 100.
   --  Result.Value is the filter length. Errors: Invalid_Input up, down,
   --  half_width, beta, h (in this order).
   procedure Kaiser_Lowpass
     (Up, Down, Half_Width : Modes.Size;
      Beta                 : RT.Real;
      H                    : in out RT.Real_Array;
      Result               : out Modes.Size_Result);

   --  Formula: Upfirdn with the reduced ratio and the delay (nh - 1) / 2
   --  removed; H has an odd length. Result.Value is ceil (nx up / down).
   procedure Resample_Poly
     (X           : RT.Real_Array;
      Up, Down    : Modes.Size;
      H           : RT.Real_Array;
      Output      : in out RT.Real_Array;
      Result      : out Modes.Size_Result);

   procedure Resample_Poly_U
     (X                : RT.Real_Array;
      Up, Down         : Modes.Size;
      H, Std_Dev       : RT.Real_Array;
      Output, Out_Std  : in out RT.Real_Array;
      Result           : out Modes.Size_Result);

   --  Kaiser_Lowpass into Filter, then Resample_Poly.
   procedure Resample_Poly_Kaiser
     (X                    : RT.Real_Array;
      Up, Down, Half_Width : Modes.Size;
      Beta                 : RT.Real;
      Output, Filter       : in out RT.Real_Array;
      Result               : out Modes.Size_Result);

   --  Formula: trigonometric interpolation of the periodic signal to
   --  Output'Length samples. Cost nx m. Errors: Invalid_Input x, out.
   procedure Resample_Fourier
     (X       : RT.Real_Array;
      Output  : in out RT.Real_Array;
      Result  : out Modes.Size_Result);

   procedure Resample_Fourier_U
     (X, Std_Dev      : RT.Real_Array;
      Output, Out_Std : in out RT.Real_Array;
      Result          : out Modes.Size_Result);

end Ricemath_Conv.Resample;
