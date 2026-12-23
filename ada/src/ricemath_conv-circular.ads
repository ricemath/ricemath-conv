--  Circular convolution and correlation of length n = x'Length by direct
--  sums (src/circular.rs). The kernel is zero padded to n. Each sum runs
--  over j in increasing order from zero, one product and one sum per term.
--  A non-finite sample makes only the outputs that use it non-finite.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Circular with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Formula: Output (t) = sum over j of k (j) x ((t - j) mod n).
   --  Units: those of x times those of k. Errors: Invalid_Input, in this
   --  order: x empty (name x); k empty, or longer than x (name k); Output
   --  shorter than x (name out). No output is written when a check fails.
   --  Result.Value is n; an output tail beyond n is not changed.
   procedure Circular_Convolve
     (X, K   : RT.Real_Array;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result);

   procedure Circular_Convolve
     (X, K   : RT.Complex_Array;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result);

   --  Formula: Output (t) = sum over j of conj (k (j)) x ((t + j) mod n).
   --  Errors: as Circular_Convolve.
   procedure Circular_Correlate
     (X, K   : RT.Real_Array;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result);

   procedure Circular_Correlate
     (X, K   : RT.Complex_Array;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result);

   --  Formula: row-major, Output (r, c) = sum over i, then j, of
   --  k (i, j) x ((r - i) mod rows, (c - j) mod cols), cols = nx / rows.
   --  Units: those of x times those of k. Errors: Invalid_Input, in this
   --  order: x empty; rows 0 or not a divisor of nx (name rows); k empty;
   --  k_rows 0 or not a divisor of nk (name k_rows); the kernel larger
   --  than the signal in a dimension (name k); Output shorter than x
   --  (name out). No output is written when a check fails.
   procedure Circular_Convolve_2d
     (X      : RT.Real_Array;
      Rows   : Modes.Size;
      K      : RT.Real_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result);

   procedure Circular_Convolve_2d
     (X      : RT.Complex_Array;
      Rows   : Modes.Size;
      K      : RT.Complex_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result);

   --  Formula: Output (r, c) = sum over i, then j, of
   --  conj (k (i, j)) x ((r + i) mod rows, (c + j) mod cols).
   --  Errors: as Circular_Convolve_2d.
   procedure Circular_Correlate_2d
     (X      : RT.Real_Array;
      Rows   : Modes.Size;
      K      : RT.Real_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result);

   procedure Circular_Correlate_2d
     (X      : RT.Complex_Array;
      Rows   : Modes.Size;
      K      : RT.Complex_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result);

end Ricemath_Conv.Circular;
