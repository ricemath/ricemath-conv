--  Baseline correction (src/baseline.rs): estimate the slowly changing
--  background under the peaks and subtract it. Real samples only. The
--  corrected curve is Y - Baseline. Every procedure gives the number of
--  samples written (the number of solves for Baseline_Asls) in
--  Result.Value.
--
--  A baseline choice changes the peak area. Report the method and every
--  tuning value with the area. Lengths and counts are Modes.Size values;
--  a value above 2**31 - 1 gives a No_Value error. Std_Dev holds one value
--  for all samples (length 1) or one for each sample, finite and not
--  negative.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Baseline with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  The largest polynomial degree of Baseline_Polynomial.
   Max_Degree : constant := 8;

   --  A range [Low, High] with the ends included.
   type Span is record
      Low  : RT.Real := 0.0;
      High : RT.Real := 0.0;
   end record;

   --  Work space of Baseline_Asls, in Long_Float.
   type Work_Array is array (Natural range <>) of Long_Float;

   --  Formula: the least-squares line through the points of X inside Left
   --  or Right. Errors: Invalid_Input x, y, left, right, baseline,
   --  corrected.
   procedure Baseline_Two_Ranges
     (X, Y                  : RT.Real_Array;
      Left, Right           : Span;
      Baseline, Corrected   : in out RT.Real_Array;
      Result                : out Modes.Size_Result);

   --  Formula: Chebyshev polynomial of Degree 0 .. Max_Degree, refitted
   --  Clips times to min (y, fit). Errors: Invalid_Input x, y, degree,
   --  baseline, corrected.
   procedure Baseline_Polynomial
     (X, Y                : RT.Real_Array;
      Degree, Clips       : Modes.Size;
      Baseline, Corrected : in out RT.Real_Array;
      Result              : out Modes.Size_Result);

   --  Formula: 6 n. Errors: No_Value when it does not fit.
   function Baseline_Asls_Work_Len (N : Modes.Size) return Modes.Size_Result;

   --  Formula: (W + lambda D^T D) z = W y with asymmetric weights P and 1
   --  - P until the largest change of z is at most Tol max |y|. Result.Value
   --  is the number of solves. Errors: Invalid_Input y, lambda, p,
   --  max_iter, tol, baseline, corrected, work; No_Value when the loop does
   --  not converge in Max_Iter solves (the last iterate stays in the
   --  outputs) or the matrix is not positive definite.
   procedure Baseline_Asls
     (Y                   : RT.Real_Array;
      Lambda, P           : RT.Real;
      Max_Iter            : Modes.Size;
      Tol                 : RT.Real;
      Baseline, Corrected : in out RT.Real_Array;
      Work                : in out Work_Array;
      Result              : out Modes.Size_Result);

   --  Formula: baseline = scale blank. Errors: Invalid_Input y, blank,
   --  scale, baseline, corrected.
   procedure Baseline_Blank
     (Y, Blank            : RT.Real_Array;
      Scale               : RT.Real;
      Baseline, Corrected : in out RT.Real_Array;
      Result              : out Modes.Size_Result);

   --  As Baseline_Blank, with Out_Std (i) = sqrt (std_y (i)^2 + scale^2
   --  std_blank (i)^2). Errors: those of Baseline_Blank, then std_y,
   --  std_blank, out_std.
   procedure Baseline_Blank_U
     (Y, Blank            : RT.Real_Array;
      Scale               : RT.Real;
      Std_Y, Std_Blank    : RT.Real_Array;
      Baseline, Corrected : in out RT.Real_Array;
      Out_Std             : in out RT.Real_Array;
      Result              : out Modes.Size_Result);

end Ricemath_Conv.Baseline;
