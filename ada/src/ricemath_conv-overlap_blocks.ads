--  Linear convolution and correlation by overlap-add: blocks of the
--  signal, one FFT length N (src/overlap_add.rs). N = Oa_Block_Len
--  (nx, nk), P = N - nk + 1 signal samples per block. The scratch is
--  [a: N | b: N | w: N / 2] complex values, at least Oa_Scratch_Len.
--
--  Accuracy: a norm bound, not an elementwise one. When a sample of x or
--  k is not finite, every output is NaN, without a transform.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Overlap_Blocks with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Formula: full output t is the sum over j of k (j) x (t - j); each
   --  block of x is multiplied by the transform of k and its inverse
   --  transform, scaled by 1 / N, is added at the block start. Output (i)
   --  is full output Start + i. Units: those of x times those of k.
   --  Errors: Invalid_Input, in this order: x or k empty; k longer than x
   --  with Valid (name k); Output shorter than n (name out); scratch too
   --  short (name scratch). No_Value when a length does not fit.
   --  Result.Value is n.
   procedure Oaconvolve
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Oaconvolve
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: Oaconvolve (x, reverse (conj (k))), bit for bit. Errors:
   --  as Oaconvolve, in the same order.
   procedure Oacorrelate
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Oacorrelate
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

end Ricemath_Conv.Overlap_Blocks;
