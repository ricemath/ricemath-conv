with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Part7_Replay;
with Ricemath_Conv.Float_Ops;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Wiener;

package body Part7_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package W is new Ricemath_Conv.Wiener (RT);

   use type RT.Complex;
   use type RT.Real_Array;

   package Ops is new Ricemath_Conv.Float_Ops (Long_Float);

   package LF renames Ada.Numerics.Long_Elementary_Functions;

   procedure Replay64 is new
     Part7_Replay (Long_Float, Long_Float'Model_Epsilon, 2.0**(-1022));
   procedure Replay32 is new
     Part7_Replay (Float, Long_Float (Float'Model_Epsilon), 2.0**(-126));

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay64 ("tests/fixtures/values.tsv", N, B);
      Assert (B = [B'Range => ' '], "f64 row failed: " & B);
      Assert (N = 18, "f64 rows replayed:" & N'Image);
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay32 ("tests/fixtures/values_f32.tsv", N, B);
      Assert (B = [B'Range => ' '], "f32 row failed: " & B);
      Assert (N = 18, "f32 rows replayed:" & N'Image);
   end Test_Replay_F32;

   --  Test numbers: the signal x, the kernel k, and y = x circularly
   --  convolved with k by direct sums.
   Kernel : constant RT.Real_Array (0 .. 2) := [1.0, 0.5, 0.25];

   function Signal return RT.Real_Array is
      V : RT.Real_Array (0 .. 63);
   begin
      for I in V'Range loop
         V (I) :=
           LF.Sin (0.31 * Long_Float (I))
           + 0.25 * LF.Cos (1.7 * Long_Float (I));
      end loop;
      return V;
   end Signal;

   function Observe (X : RT.Real_Array) return RT.Real_Array is
      Y : RT.Real_Array (X'Range) := [others => 0.0];
   begin
      for I in X'Range loop
         for J in Kernel'Range loop
            Y (I) := Y (I) + Kernel (J) * X ((I + X'Length - J) mod X'Length);
         end loop;
      end loop;
      return Y;
   end Observe;

   function Dist2 (A, B : RT.Real_Array) return Long_Float is
      Sum : Long_Float := 0.0;
   begin
      for I in A'Range loop
         Sum := Sum + (A (I) - B (I)) * (A (I) - B (I));
      end loop;
      return Sum;
   end Dist2;

   function Scratch_For (N : Natural) return RT.Complex_Array
   is ([0 .. Natural (Wiener_Scratch_Len (Size (N)).Value) - 1 => RT.Zero]);

   --  Given a blurred known signal, when snr is huge, then x is recovered.
   procedure Test_Recovers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := Signal;
      Y : constant RT.Real_Array := Observe (X);
      O : RT.Real_Array (0 .. 63) := [others => 0.0];
      S : RT.Complex_Array := Scratch_For (64);
      R : Size_Result;
   begin
      W.Wiener_Deconvolve (Y, Kernel, 1.0e12, O, S, R);
      Assert (R.Ok and then R.Value = 64, "returns n");
      Assert
        (LF.Sqrt (Dist2 (O, X))
         <= 1.0e-6 * LF.Sqrt (Dist2 (X, [X'Range => 0.0])),
         "recovery");
   end Test_Recovers;

   --  When snr grows, then the squared error does not grow.
   procedure Test_Snr_Order (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X    : constant RT.Real_Array := Signal;
      Y    : constant RT.Real_Array := Observe (X);
      O    : RT.Real_Array (0 .. 63) := [others => 0.0];
      S    : RT.Complex_Array := Scratch_For (64);
      R    : Size_Result;
      Prev : Long_Float := Long_Float'Last;
      Snrs : constant array (1 .. 4) of Long_Float :=
        [1.0, 10.0, 100.0, 1.0e4];
   begin
      for Snr of Snrs loop
         W.Wiener_Deconvolve (Y, Kernel, Snr, O, S, R);
         Assert (R.Ok, "ok");
         Assert (Dist2 (O, X) <= Prev, "error grows at snr" & Snr'Image);
         Prev := Dist2 (O, X);
      end loop;
   end Test_Snr_Order;

   --  Given a zero kernel, then the output is zero and its tail stays.
   procedure Test_Zero_Kernel (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Y : constant RT.Real_Array := Observe (Signal);
      O : RT.Real_Array (0 .. 64) := [others => 7.0];
      S : RT.Complex_Array := Scratch_For (64);
      R : Size_Result;
   begin
      W.Wiener_Deconvolve (Y, [0.0, 0.0, 0.0], 100.0, O, S, R);
      Assert (R.Ok and then R.Value = 64, "returns n");
      Assert ((for all I in 0 .. 63 => O (I) = 0.0), "zero output");
      Assert (O (64) = 7.0, "tail kept");
   end Test_Zero_Kernel;

   --  The input rules, in order; no write before a check fails.
   procedure Test_Input_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V    : constant RT.Real_Array (0 .. 3) := [others => 1.0];
      None : constant RT.Real_Array (1 .. 0) := [];
      type Rule is record
         Y        : Natural;
         K        : Natural;
         Snr      : Long_Float;
         Out_Len  : Natural;
         Scr_Len  : Natural;
         Expected : String (1 .. 7);
      end record;
      Nan  : constant Long_Float := Ops.NaN;
      Inf  : constant Long_Float := Ops.Infinity;
      Rows : constant array (Positive range <>) of Rule :=
        [(0, 0, 0.0, 0, 0, "y      "),
         (3, 0, 0.0, 0, 0, "y      "),
         (4, 0, 0.0, 0, 0, "k      "),
         (1, 4, 0.0, 0, 0, "k      "),
         (4, 4, 0.0, 0, 0, "snr    "),
         (4, 4, -1.0, 0, 0, "snr    "),
         (4, 4, Nan, 0, 0, "snr    "),
         (4, 4, Inf, 0, 0, "snr    "),
         (4, 4, -Inf, 0, 0, "snr    "),
         (4, 4, 1.0, 3, 0, "out    "),
         (4, 4, 1.0, 4, 9, "scratch")];
   begin
      for Row of Rows loop
         declare
            O : RT.Real_Array (0 .. Row.Out_Len - 1) := [others => 7.0];
            S : RT.Complex_Array (0 .. Row.Scr_Len - 1) :=
              [others => (Re => 9.0, Im => -2.0)];
            R : Size_Result;
            Y : constant RT.Real_Array :=
              (if Row.Y = 0 then None else V (0 .. Row.Y - 1));
            K : constant RT.Real_Array :=
              (if Row.K = 0 then None else V (0 .. Row.K - 1));
         begin
            W.Wiener_Deconvolve (Y, K, Row.Snr, O, S, R);
            Assert
              (not R.Ok
               and then R.Failure.Kind = Invalid_Input
               and then Image (R.Failure.Name)
                        = Ada.Strings.Fixed.Trim
                            (Row.Expected, Ada.Strings.Both),
               "rule " & Row.Expected);
            Assert ((for all V of O => V = 7.0), "no output write");
            Assert
              ((for all V of S => V = (Re => 9.0, Im => -2.0)),
               "no scratch write");
         end;
      end loop;
   end Test_Input_Rules;

   --  The doc example of each other function (n = 1).
   procedure Test_Others (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O  : RT.Real_Array (0 .. 0) := [0.0];
      S  : RT.Complex_Array (0 .. 1) := [others => RT.Zero];
      R  : Size_Result;
      G  : RT.Value_Result;
      O2 : RT.Real_Array (0 .. 1) := [0.0, 0.0];
      S2 : RT.Real_Array (0 .. 3) := [others => 0.0];
   begin
      W.Wiener_Deconvolve_Nsr ([4.0], [1.0], [1.0], O, S, R);
      Assert (R.Ok and then abs (O (0) - 2.0) < 1.0e-14, "nsr example");
      W.Wiener_Deconvolve_Nsr ([4.0], [1.0], [1.0, 1.0], O, S, R);
      Assert
        (not R.Ok and then Image (R.Failure.Name) = "nsr", "nsr length");
      W.Wiener_Deconvolve_Nsr ([4.0], [1.0], [0.0], O, S, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "nsr", "nsr zero");
      W.Tikhonov_Gcv (RT.Real_Array'[4.0], RT.Real_Array'[1.0], 1.0, S, G);
      Assert (G.Ok and then abs (G.Value - 16.0) < 1.0e-14, "gcv example");
      W.Tikhonov_Gcv (RT.Real_Array'[4.0], RT.Real_Array'[1.0], 0.0, S, G);
      Assert
        (not G.Ok and then Image (G.Failure.Name) = "lambda", "gcv lambda");
      W.Richardson_Lucy ([1.0, 2.0], [1.0], 3, O2, S2, R);
      Assert (R.Ok and then R.Value = 2, "rl length");
      Assert (O2 = [1.0, 2.0], "rl identity");
   end Test_Others;

   --  The checks of Richardson_Lucy, in order.
   procedure Test_Rl_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O : RT.Real_Array (0 .. 1) := [0.0, 0.0];
      S : RT.Real_Array (0 .. 3) := [others => 0.0];
      R : Size_Result;

      procedure Check (Want : String; Why : String) is
      begin
         Assert
           (not R.Ok and then Image (R.Failure.Name) = Want,
            "rl " & Why);
      end Check;
   begin
      W.Richardson_Lucy ([-1.0, 2.0], [1.0], 1, O, S, R);
      Check ("y", "negative y");
      W.Richardson_Lucy ([1.0, 2.0], [0.0], 1, O, S, R);
      Check ("k", "zero sum");
      W.Richardson_Lucy ([1.0, 2.0], [1.0], 0, O, S, R);
      Check ("iterations", "zero iterations");
      W.Richardson_Lucy ([1.0, 2.0], [1.0], 1, O (0 .. 0), S, R);
      Check ("out", "short out");
      W.Richardson_Lucy ([1.0, 2.0], [1.0], 1, O, S (0 .. 2), R);
      Check ("scratch", "short scratch");
   end Test_Rl_Errors;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "part 7 replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "part 7 replay f32");
      Register_Routine (T, Test_Recovers'Access, "wiener recovers a signal");
      Register_Routine (T, Test_Snr_Order'Access, "wiener error and snr");
      Register_Routine (T, Test_Zero_Kernel'Access, "wiener zero kernel");
      Register_Routine (T, Test_Input_Rules'Access, "wiener input rules");
      Register_Routine (T, Test_Others'Access, "wiener other functions");
      Register_Routine (T, Test_Rl_Errors'Access, "richardson errors");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 7: wiener");
   end Name;

end Part7_Tests;
