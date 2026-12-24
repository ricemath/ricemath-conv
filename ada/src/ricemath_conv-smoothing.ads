--  Smoothing filters (src/smoothing.rs): Savitzky-Golay smoothing and
--  derivatives, and Gaussian filters in 1, 2 and 3 dimensions. Real
--  samples only.
--
--  Edge says how a filter reads outside the signal: Reflect is
--  d c b a | a b c d | d c b a; Nearest repeats the end sample;
--  Constant_Edge reads Cval; Periodic repeats the signal; Polynomial (for
--  Savitzky-Golay only) fits a polynomial to the end windows.
--
--  Lengths and counts are Modes.Size values; a value above 2**31 - 1
--  gives a No_Value error. Std_Dev holds one value for all samples
--  (length 1) or one for each sample; each is finite and not negative.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Smoothing with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   type Edge is (Reflect, Nearest, Constant_Edge, Periodic, Polynomial);

   --  Work space of the Savitzky-Golay functions, in Long_Float.
   type Work_Array is array (Natural range <>) of Long_Float;

   type Order_Array is array (Positive range <>) of Modes.Size;

   type Savgol_Spec is record
      Window : Modes.Size := 5;
      Degree : Modes.Size := 2;
      Deriv  : Modes.Size := 0;
      Spacing  : RT.Real := 1.0;
   end record;

   --  Dims is 1, 2 or 3: one Sigma and one Order for each axis.
   type Gaussian_Spec (Dims : Positive) is record
      Sigma    : RT.Real_Array (1 .. Dims) := [others => 1.0];
      Order    : Order_Array (1 .. Dims) := [others => 0];
      Truncate : RT.Real := 4.0;
   end record;

   --  Formula: window + 6 (degree + 1). Errors: Invalid_Input window,
   --  degree (window odd and >= 1, degree < window).
   function Savgol_Coeffs_Work_Len
     (Window, Degree : Modes.Size) return Modes.Size_Result;

   --  Formula: 2 window + 6 (degree + 1).
   function Savgol_Filter_Work_Len
     (Window, Degree : Modes.Size) return Modes.Size_Result;

   --  Formula: Coeffs (t) is the weight of offset t - window / 2. Spacing
   --  divides the derivative by delta ** deriv. Result.Value is Window.
   --  Errors: Invalid_Input window, degree, deriv, delta, coeffs, work.
   procedure Savgol_Coeffs
     (Window, Degree, Deriv : Modes.Size;
      Spacing                 : RT.Real;
      Coeffs                : in out RT.Real_Array;
      Work                  : in out Work_Array;
      Result                : out Modes.Size_Result);

   --  Formula: y (n) = sum over t of Coeffs (t) x (n + t - window / 2).
   --  Polynomial needs x'Length >= Window. Result.Value is x'Length.
   procedure Savgol_Filter
     (X      : RT.Real_Array;
      Spec   : Savgol_Spec;
      Mode   : Edge;
      Cval   : RT.Real;
      Output : in out RT.Real_Array;
      Work   : in out Work_Array;
      Result : out Modes.Size_Result);

   procedure Savgol_Filter_U
     (X                : RT.Real_Array;
      Spec             : Savgol_Spec;
      Mode             : Edge;
      Cval             : RT.Real;
      Std_Dev          : RT.Real_Array;
      Output, Out_Std  : in out RT.Real_Array;
      Work             : in out Work_Array;
      Result           : out Modes.Size_Result);

   --  Formula: 2 ceil (truncate sigma) + 1.
   function Gaussian_Kernel_Len
     (Sigma, Truncate : RT.Real) return Modes.Size_Result;

   --  Formula: taps g/S, -(i / sigma^2) g/S, (i^2 / sigma^4 - 1 / sigma^2)
   --  g/S for order 0, 1, 2; S is the sum of the Gaussian g.
   procedure Gaussian_Kernel
     (Sigma    : RT.Real;
      Order    : Modes.Size;
      Truncate : RT.Real;
      Kernel   : in out RT.Real_Array;
      Result   : out Modes.Size_Result);

   --  Formula: y (n) = sum over i of k (i) x (n - i). Kernel holds
   --  Gaussian_Kernel_Len values. Edge Polynomial is invalid (edge).
   procedure Gaussian_Filter_1d
     (X        : RT.Real_Array;
      Sigma    : RT.Real;
      Order    : Modes.Size;
      Truncate : RT.Real;
      Mode     : Edge;
      Cval     : RT.Real;
      Kernel   : in out RT.Real_Array;
      Output   : in out RT.Real_Array;
      Result   : out Modes.Size_Result);

   --  Spec.Dims is 1.
   procedure Gaussian_Filter_1d_U
     (X                : RT.Real_Array;
      Spec             : Gaussian_Spec;
      Mode             : Edge;
      Cval             : RT.Real;
      Std_Dev          : RT.Real_Array;
      Kernel           : in out RT.Real_Array;
      Output, Out_Std  : in out RT.Real_Array;
      Result           : out Modes.Size_Result);

   --  Row-major data of Rows x Cols values; one 1-D pass for each axis,
   --  last axis first. Spec.Dims is 2. Work and Output hold the data.
   procedure Gaussian_Filter_2d
     (X          : RT.Real_Array;
      Rows, Cols : Modes.Size;
      Spec       : Gaussian_Spec;
      Mode       : Edge;
      Cval       : RT.Real;
      Kernel     : in out RT.Real_Array;
      Work       : in out RT.Real_Array;
      Output     : in out RT.Real_Array;
      Result     : out Modes.Size_Result);

   --  Spec.Dims is 3; the shape is (D0, D1, D2).
   procedure Gaussian_Filter_3d
     (X          : RT.Real_Array;
      D0, D1, D2 : Modes.Size;
      Spec       : Gaussian_Spec;
      Mode       : Edge;
      Cval       : RT.Real;
      Kernel     : in out RT.Real_Array;
      Work       : in out RT.Real_Array;
      Output     : in out RT.Real_Array;
      Result     : out Modes.Size_Result);

end Ricemath_Conv.Smoothing;
