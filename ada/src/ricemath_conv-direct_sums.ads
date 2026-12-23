--  Linear convolution and correlation by direct sums (src/direct.rs).
--  Full output t is the sum over j of k (j) x (t - j), summed in
--  increasing j from zero, one product and one sum per term (no fused
--  multiply-add). A non-finite sample makes only the outputs that use it
--  non-finite. A sum that overflows gives an infinite output.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Direct_Sums with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Formula: Output (i) is full output Start + i, with Start of the
   --  mode (Full 0, Same (nk - 1) / 2, Valid nk - 1); full output t is
   --  the sum of k (j) x (t - j). Units: those of x times those of k.
   --  Errors: Invalid_Input, in this order: x or k empty; k longer than x
   --  with Valid (name k); Output shorter than the length (name out).
   --  No_Value when nx + nk - 1 does not fit. No output is written when
   --  a check fails; Result.Value is the number of outputs.
   procedure Convolve
     (X, K   : RT.Real_Array;
      M      : Mode;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result);

   procedure Convolve
     (X, K   : RT.Complex_Array;
      M      : Mode;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result);

   --  Formula: Convolve (x, reverse (conj (k))). Full output t is the
   --  sum of conj (k (nk - 1 - j)) x (t - j). Errors: as Convolve.
   procedure Correlate
     (X, K   : RT.Real_Array;
      M      : Mode;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result);

   procedure Correlate
     (X, K   : RT.Complex_Array;
      M      : Mode;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result);

end Ricemath_Conv.Direct_Sums;
