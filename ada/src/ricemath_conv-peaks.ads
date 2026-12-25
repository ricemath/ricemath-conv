--  Peak finding and areas (src/peaks.rs). Real samples only.
--
--  Positions, widths and distances have the unit of x; heights and
--  prominences have the unit of y; areas have the x unit times the y unit;
--  resolution and signal-to-noise ratio have no unit. X must increase
--  strictly. Lengths are Modes.Size values; a value above 2**31 - 1 gives
--  a No_Value error. Std_Y holds one value for all samples (length 1) or
--  one for each sample, finite and not negative.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Peaks with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  One peak. Index, Left_Base and Right_Base count from the first
   --  sample of x (0 up).
   type Peak is record
      Index      : Natural  := 0;
      Position   : RT.Real  := 0.0;
      Height     : RT.Real  := 0.0;
      Fit_Height : RT.Real  := 0.0;
      Prominence : RT.Real  := 0.0;
      Left_Base  : Natural  := 0;
      Right_Base : Natural  := 0;
      Width      : RT.Real  := 0.0;
      Left_X     : RT.Real  := 0.0;
      Right_X    : RT.Real  := 0.0;
   end record;

   type Peak_Array is array (Natural range <>) of Peak;

   --  A limit applies when its Use_ flag is True. Width_Fraction is the
   --  fraction of the prominence below the top at which the width is
   --  measured (0.5 is the half height).
   type Peak_Limits is record
      Use_Min_Height     : Boolean := False;
      Min_Height         : RT.Real := 0.0;
      Use_Min_Prominence : Boolean := False;
      Min_Prominence     : RT.Real := 0.0;
      Use_Min_Distance   : Boolean := False;
      Min_Distance       : RT.Real := 0.0;
      Use_Min_Width      : Boolean := False;
      Min_Width          : RT.Real := 0.0;
      Width_Fraction     : RT.Real := 0.5;
   end record;

   --  Work space of Find_Peaks.
   type Work_Array is array (Natural range <>) of Natural;

   --  A value and its standard uncertainty, or the error.
   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value   : RT.Real := 0.0;
            Std_Dev : RT.Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Formula: 2 n. Errors: No_Value when it does not fit.
   function Find_Peaks_Work_Len (N : Modes.Size) return Modes.Size_Result;

   --  Formula: the local maxima of y(x), measured by parabola, prominence
   --  and width. Result.Value is the number of peaks written. Errors:
   --  Invalid_Input x, y, min_height, min_prominence, min_distance,
   --  min_width, width_fraction, work, peaks.
   procedure Find_Peaks
     (X, Y   : RT.Real_Array;
      Limits : Peak_Limits;
      Peaks  : in out Peak_Array;
      Work   : in out Work_Array;
      Result : out Modes.Size_Result);

   --  Formula: trapezoid rule on the piecewise-linear curve from Lo to Hi.
   --  Errors: Invalid_Input x, y, lo, hi.
   function Peak_Area
     (X, Y : RT.Real_Array; Lo, Hi : RT.Real) return RT.Value_Result;

   --  Formula: Peak_Area minus the chord between the curve values at Lo
   --  and Hi.
   function Peak_Area_Baseline
     (X, Y : RT.Real_Array; Lo, Hi : RT.Real) return RT.Value_Result;

   --  Errors: those of Peak_Area, then std_y.
   function Peak_Area_U
     (X, Y, Std_Y : RT.Real_Array; Lo, Hi : RT.Real) return Pair_Result;

   function Peak_Area_Baseline_U
     (X, Y, Std_Y : RT.Real_Array; Lo, Hi : RT.Real) return Pair_Result;

   --  Formula: |x_b - x_a| / ((w_a + w_b) / 2). Errors: Invalid_Input a, b
   --  (width not above 0 or position not finite).
   function Peak_Resolution (A, B : Peak) return RT.Value_Result;

   --  Std_Position and Std_Width hold the errors of a and b (Low is a).
   type Pair is array (0 .. 1) of RT.Real;

   function Peak_Resolution_U
     (A, B : Peak; Std_Position, Std_Width : Pair) return Pair_Result;

   --  Formula: the sample standard deviation (divisor n - 1) of a stretch
   --  with no peak. Errors: Invalid_Input y.
   function Noise_Std (Y : RT.Real_Array) return RT.Value_Result;

   --  Formula: prominence / noise. Errors: Invalid_Input noise.
   function Peak_Snr (P : Peak; Noise : RT.Real) return RT.Value_Result;

   function Peak_Snr_U
     (P                         : Peak;
      Noise, Std_Prominence, Std_Noise : RT.Real) return Pair_Result;

end Ricemath_Conv.Peaks;
