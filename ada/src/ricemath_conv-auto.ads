--  Linear convolution and correlation with the method of the cost model
--  (src/auto.rs), and the batch and axis forms. The checks come first, in
--  this order: the linear input rules; Scratch'Length >= Fft_Scratch_Len
--  (also when the choice is Direct, so that the buffer of the caller does
--  not depend on the choice); then Choose_Method; then the chosen
--  function. A non-finite input always takes the direct method.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Auto with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  Lengths of the signals of a batch.
   type Length_Array is array (Natural range <>) of Natural;

   --  Formula: the result of Direct, Fft or Overlap_Add convolve as
   --  chosen by Choose_Method (nx, nk, complex, finite); accuracy of that
   --  method. Units: those of x times those of k. Errors: Invalid_Input,
   --  in this order: x or k empty; k longer than x with Valid (name k);
   --  Output shorter than n (name out); Scratch too short (name scratch).
   --  No_Value when a length does not fit. Result.Value is n.
   procedure Convolve_Auto
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Convolve_Auto
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: as Convolve_Auto with reverse (conj (k)). Errors: as
   --  Convolve_Auto.
   procedure Correlate_Auto
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Correlate_Auto
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: X holds the signals one after the other, Lens their
   --  lengths; each signal is convolved with K by Convolve_Auto and the
   --  outputs follow each other in Output. Units: as Convolve_Auto.
   --  Errors: Invalid_Input, in this order: x empty; lens empty or a
   --  length 0 or the sum overflows or differs from x (name lens); k
   --  empty; Valid with a signal shorter than k (name k); No_Value when
   --  the total does not fit; Output too short (name out); Scratch too
   --  short for the longest signal (name scratch). Result.Value is the
   --  total output length.
   procedure Convolve_Batch
     (X       : RT.Real_Array;
      Lens    : Length_Array;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Convolve_Batch
     (X       : RT.Complex_Array;
      Lens    : Length_Array;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: as Convolve_Batch with Correlate_Auto. Errors: as
   --  Convolve_Batch.
   procedure Correlate_Batch
     (X       : RT.Real_Array;
      Lens    : Length_Array;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   procedure Correlate_Batch
     (X       : RT.Complex_Array;
      Lens    : Length_Array;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: Convolve_Auto of each row (Axis 1) or column (Axis 0) of
   --  the row-major grid X of Rows x Cols values (src/auto.rs
   --  convolve_axis). Output holds Rows x M (axis 1) or M x Cols (axis 0)
   --  values, M = Output_Len (length of the axis, K, mode). Lane is the
   --  work space of axis 0: Rows + M values (it is not read for axis 1).
   --  Errors: Invalid_Input, in this order: x empty (name x); Rows or
   --  Cols 0, or Rows * Cols differs from x (name shape); Axis above 1
   --  (name axis); k empty; Valid with k longer than the axis (name k);
   --  Output too short (name out); Scratch too short (name scratch); Lane
   --  too short for axis 0 (name lane). No_Value when a length does not
   --  fit. Result.Value is the total output length.
   procedure Convolve_Axis
     (X       : RT.Real_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Real_Array;
      Result  : out Modes.Size_Result);

   procedure Convolve_Axis
     (X       : RT.Complex_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

   --  Formula: as Convolve_Axis with Correlate_Auto. Errors: as
   --  Convolve_Axis.
   procedure Correlate_Axis
     (X       : RT.Real_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Real_Array;
      Result  : out Modes.Size_Result);

   procedure Correlate_Axis
     (X       : RT.Complex_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Complex_Array;
      Result  : out Modes.Size_Result);

end Ricemath_Conv.Auto;
