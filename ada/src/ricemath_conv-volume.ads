--  Three-dimensional convolution by direct sums, and its output
--  uncertainty (src/volume.rs). The arrays are row-major [n0, n1, n2]
--  (the last index runs fastest). The kernel has its own shape. The mode
--  rule holds on each axis: the output length of axis a is Output_Len
--  (n_a, k_a, mode) and the first output on that axis is full output
--  Start (Full 0, Same (k_a - 1) / 2, Valid k_a - 1). Circular
--  convolution has the output shape of the signal; the kernel is zero
--  padded (k_a <= n_a on each axis).
--  Convolve_3d_U has the exact variance of a linear transform for
--  independent errors: var = conv3 (sx^2, k^2 + sk^2) + conv3 (x^2,
--  sk^2). Work holds 2 nx + 2 nk + nout values (U3_Work_Len).

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Volume with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Lengths of the three axes, as [n0, n1, n2].
   type Shape is array (1 .. 3) of Modes.Size;

   --  Formula: product of Output_Len (n_a, k_a, mode) on the three axes.
   --  Units: samples. Errors: those of Modes.Output_Len; No_Value when
   --  the product does not fit.
   function Output_Len_3d
     (S, K_Shape : Shape; M : Mode) return Modes.Size_Result;

   --  Formula: 2 nx + 2 nk + nout, nx and nk the products of the shapes,
   --  nout = Output_Len_3d. Units: samples. Errors: those of
   --  Output_Len_3d; No_Value when a product or the sum does not fit.
   function U3_Work_Len
     (S, K_Shape : Shape; M : Mode) return Modes.Size_Result;

   --  Formula: Output (t0, t1, t2) is the sum over j0, j1, j2 (in this
   --  order, increasing) of k (j) x (t - j), t the full output index
   --  plus Start of each axis; a term outside x is skipped. Units: those
   --  of x times those of k. Errors: Invalid_Input, in this order: x
   --  empty; shape (name shape) not a nonzero product equal to x length;
   --  k empty; k_shape (name k_shape) the same for k; the mode rule of
   --  an axis (name k); Output shorter than the length (name out).
   --  No_Value when the output length does not fit.
   procedure Convolve_3d
     (X       : RT.Real_Array;
      Sx      : Shape;
      K       : RT.Real_Array;
      Sk      : Shape;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Result  : out Modes.Size_Result);

   procedure Convolve_3d
     (X       : RT.Complex_Array;
      Sx      : Shape;
      K       : RT.Complex_Array;
      Sk      : Shape;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: Output (t) = sum over j of k (j) x ((t - j) mod n) on
   --  each axis. Errors: as Convolve_3d for x, shape, k, k_shape; then
   --  k_shape longer than shape on an axis (name k_shape); Output
   --  shorter than x (name out). Result.Value is the length of x.
   procedure Circular_Convolve_3d
     (X       : RT.Real_Array;
      Sx      : Shape;
      K       : RT.Real_Array;
      Sk      : Shape;
      Output  : in out RT.Real_Array;
      Result  : out Modes.Size_Result);

   procedure Circular_Convolve_3d
     (X       : RT.Complex_Array;
      Sx      : Shape;
      K       : RT.Complex_Array;
      Sk      : Shape;
      Output  : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: Output = Convolve_3d (x, k); Out_Std = sqrt (conv3 (sx^2,
   --  k^2 + sk^2) + conv3 (x^2, sk^2)), a negative value from round-off
   --  gives 0. Std_Dev and Std_Dev_K have one value or one for each
   --  sample. Units: those of Output. Errors: those of Convolve_3d, then
   --  std_dev, std_dev_k (count, negative or non-finite value), out_std
   --  short, work short.
   procedure Convolve_3d_U
     (X, K, Std_Dev, Std_Dev_K : RT.Real_Array;
      Sx, Sk                   : Shape;
      M                        : Mode;
      Output, Out_Std, Work    : in out RT.Real_Array;
      Result                   : out Modes.Size_Result);

end Ricemath_Conv.Volume;
