with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Part6_Replay;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Stream;

package body Part6_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package S is new Ricemath_Conv.Stream (RT);
   package D is new Ricemath_Conv.Direct_Sums (RT);
   package F is new Ricemath_Conv.Fftconv (RT);

   Blocks : constant array (1 .. 6) of Natural := [1, 2, 3, 7, 16, 64];

   use type RT.Real_Array;
   use type RT.Complex_Array;

   procedure Replay64 is new
     Part6_Replay (Long_Float, Long_Float'Model_Epsilon, 2.0**(-1022));
   procedure Replay32 is new
     Part6_Replay (Float, Long_Float (Float'Model_Epsilon), 2.0**(-126));

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay64 ("tests/fixtures/values.tsv", N, B);
      Assert (B = [B'Range => ' '], "f64 row failed: " & B);
      Assert (N = 20, "f64 rows replayed:" & N'Image);
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay32 ("tests/fixtures/values_f32.tsv", N, B);
      Assert (B = [B'Range => ' '], "f32 row failed: " & B);
      Assert (N = 20, "f32 rows replayed:" & N'Image);
   end Test_Replay_F32;

   --  Test numbers: a smooth signal.
   function Signal (N : Natural; A : Long_Float) return RT.Real_Array is
      V : RT.Real_Array (0 .. N - 1);
   begin
      for I in V'Range loop
         V (I) :=
           Ada.Numerics.Long_Elementary_Functions.Sin (A * Long_Float (I))
           + 0.25;
      end loop;
      return V;
   end Signal;

   function Dist (A, B : RT.Real_Array) return Long_Float is
      Sum : Long_Float := 0.0;
   begin
      for I in A'Range loop
         Sum := Sum + (A (I) - B (I)) * (A (I) - B (I));
      end loop;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (Sum);
   end Dist;

   function Norm (A : RT.Real_Array) return Long_Float
   is (Dist (A, [A'Range => 0.0]));

   function Scratch_Of (Nk, Block : Natural) return Natural
   is (Natural (Stream_Scratch_Len (Size (Nk), Size (Block)).Value));

   --  The one-shot overlap-save.
   function One_Shot
     (X, K : RT.Real_Array; Block : Natural) return RT.Real_Array
   is
      Y : RT.Real_Array (0 .. X'Length + K'Length - 2);
      C : aliased RT.Complex_Array :=
        [0 .. Scratch_Of (K'Length, Block) - 1 => RT.Zero];
      H : aliased RT.Real_Array := [0 .. K'Length - 2 => 0.0];
      E : Size_Result;
   begin
      S.Real_Samples.Overlap_Save_All (X, K, Size (Block), Y, C, H, E);
      Assert (E.Ok and then E.Value = Y'Length, "one shot length");
      return Y;
   end One_Shot;

   --  The streaming form; Splits are the sizes of the groups, cut at Block.
   procedure Run_Stream
     (St     : in out S.Real_Samples.Overlap_Save;
      X      : RT.Real_Array;
      Splits : RT.Real_Array;
      Nk     : Natural;
      Y      : out RT.Real_Array)
   is
      Pos : Natural := 0;
      I   : Natural := 0;
      E   : Size_Result;
   begin
      while Pos < X'Length loop
         declare
            M : constant Natural :=
              Natural'Min
                (Natural (Splits (Splits'First + I mod Splits'Length)),
                 X'Length - Pos);
         begin
            I := I + 1;
            S.Real_Samples.Process
              (St, X (Pos .. Pos + M - 1), Y (Pos .. Pos + M - 1), E);
            Assert (E.Ok and then E.Value = Size (M), "process");
            Pos := Pos + M;
         end;
      end loop;
      S.Real_Samples.Flush (St, Y (Pos .. Y'Last), E);
      Assert (E.Ok and then E.Value = Size (Nk - 1), "flush");
   end Run_Stream;

   function Streamed
     (X, K : RT.Real_Array; Block : Natural; Splits : RT.Real_Array)
      return RT.Real_Array
   is
      Y  : RT.Real_Array (0 .. X'Length + K'Length - 2);
      C  : aliased RT.Complex_Array :=
        [0 .. Scratch_Of (K'Length, Block) - 1 => RT.Zero];
      H  : aliased RT.Real_Array := [0 .. K'Length - 2 => 0.0];
      St : S.Real_Samples.Overlap_Save (C'Access, H'Access);
      E  : Status;
      Cl : RT.Real_Array := Splits;
   begin
      for V of Cl loop
         V := Long_Float'Min (V, Long_Float (Block));
      end loop;
      S.Real_Samples.Start (St, K, Size (Block), E);
      Assert (E.Ok, "start");
      Run_Stream (St, X, Cl, K'Length, Y);
      return Y;
   end Streamed;

   procedure Test_Block_Splits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := Signal (100, 0.37);
      K : constant RT.Real_Array := Signal (9, 1.1);
   begin
      for Block of Blocks loop
         declare
            Want  : constant RT.Real_Array := One_Shot (X, K, Block);
            Got   : constant RT.Real_Array :=
              Streamed (X, K, Block, [Long_Float (Block)]);
            Other : constant RT.Real_Array :=
              Streamed (X, K, Block, [1.0, Long_Float (Block), 2.0]);
         begin
            Assert
              (Got = Want, "same windows give the same bits" & Block'Image);
            Assert (Dist (Other, Want) <= 1.0e-13, "uneven" & Block'Image);
         end;
      end loop;
   end Test_Block_Splits;

   procedure Test_Equals_Fft (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := Signal (100, 0.37);
      K : constant RT.Real_Array := Signal (9, 1.1);
      W : RT.Real_Array (0 .. 107);
      C : RT.Complex_Array (0 .. Natural (Fft_Scratch_Len (100, 9).Value) - 1);
      E : Size_Result;
   begin
      F.Fftconvolve (X, K, Full, W, C, E);
      Assert (E.Ok, "fftconvolve");
      for Block of Blocks loop
         declare
            Got : constant RT.Real_Array := One_Shot (X, K, Block);
            Len : Natural := 1;
            Lg  : Natural := 0;
         begin
            while Len < Block + 8 loop
               Len := Len * 2;
               Lg := Lg + 1;
            end loop;
            Assert
              (Dist (Got, W)
               <= 8.0
                  * Long_Float'Epsilon
                  * Long_Float (Natural'Max (Lg, 1))
                  * Norm (X)
                  * Norm (K),
               "norm bound" & Block'Image);
         end;
      end loop;
   end Test_Equals_Fft;

   procedure Test_Second_Stream (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X  : constant RT.Real_Array := Signal (50, 0.5);
      K  : constant RT.Real_Array := Signal (5, 0.9);
      C  : aliased RT.Complex_Array := [0 .. Scratch_Of (5, 7) - 1 => RT.Zero];
      H  : aliased RT.Real_Array := [0 .. 3 => 0.0];
      St : S.Real_Samples.Overlap_Save (C'Access, H'Access);
      E  : Status;
      A  : RT.Real_Array (0 .. 53);
      B  : RT.Real_Array (0 .. 53);
   begin
      S.Real_Samples.Start (St, K, 7, E);
      Run_Stream (St, X, [7.0], 5, A);
      Run_Stream (St, X, [7.0], 5, B);
      Assert (A = B, "the second stream repeats the first");
   end Test_Second_Stream;

   procedure Test_Long_Kernel (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X    : constant RT.Real_Array := Signal (40, 0.3);
      K    : constant RT.Real_Array := Signal (20, 0.8);
      Got  : constant RT.Real_Array := Streamed (X, K, 3, [3.0]);
      Want : RT.Real_Array (0 .. 58);
      E    : Size_Result;
   begin
      D.Convolve (X, K, Full, Want, E);
      Assert (Dist (Got, Want) < 1.0e-11, "kernel longer than the block");
   end Test_Long_Kernel;

   procedure Test_Input_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      K   : constant RT.Real_Array := [1.0, 2.0, 3.0];
      Em  : constant RT.Real_Array (1 .. 0) := [];
      C   : aliased RT.Complex_Array :=
        [0 .. Scratch_Of (3, 4) - 1 => RT.Zero];
      Sh  : aliased RT.Complex_Array := [0 .. 2 => RT.Zero];
      H   : aliased RT.Real_Array := [0 .. 1 => 0.0];
      Bad : aliased RT.Real_Array := [0 .. 2 => 0.0];
      H0  : aliased RT.Real_Array := [0 .. -1 => 0.0];
      St  : S.Real_Samples.Overlap_Save (C'Access, H'Access);
      Ss  : S.Real_Samples.Overlap_Save (Sh'Access, H'Access);
      Sb  : S.Real_Samples.Overlap_Save (C'Access, Bad'Access);
      Se  : S.Real_Samples.Overlap_Save (C'Access, H0'Access);
      E   : Status;
      R   : Size_Result;
      Y   : RT.Real_Array (0 .. 4);
      One : constant RT.Real_Array := [1.0, 1.0, 1.0, 1.0, 1.0];

      procedure Names (Got : Status; Want : String; What : String) is
      begin
         Assert
           (not Got.Ok
            and then Got.Failure.Kind = Invalid_Input
            and then Image (Got.Failure.Name) = Want,
            What);
      end Names;

      procedure Names (Got : Size_Result; Want : String; What : String) is
      begin
         Assert
           (not Got.Ok
            and then Got.Failure.Kind = Invalid_Input
            and then Image (Got.Failure.Name) = Want,
            What);
      end Names;
   begin
      S.Real_Samples.Start (Se, Em, 4, E);
      Names (E, "k", "k empty");
      S.Real_Samples.Start (St, K, 0, E);
      Names (E, "block", "block 0");
      S.Real_Samples.Start (Ss, K, 4, E);
      Names (E, "scratch", "scratch short");
      S.Real_Samples.Start (Sb, K, 4, E);
      Names (E, "history", "history length");
      S.Real_Samples.Start (St, K, 4, E);
      Assert (E.Ok, "start");
      S.Real_Samples.Process (St, Em, Y, R);
      Names (R, "input", "input empty");
      S.Real_Samples.Process (St, One, Y, R);
      Names (R, "input", "input longer than block");
      S.Real_Samples.Process (St, One (1 .. 3), Y (0 .. 1), R);
      Names (R, "output", "output short");
      S.Real_Samples.Flush (St, Y (0 .. 0), R);
      Names (R, "output", "flush output short");
   end Test_Input_Rules;

   procedure Test_One_Shot_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Em : constant RT.Real_Array (1 .. 0) := [];
      X  : constant RT.Real_Array := [1.0, 2.0, 3.0];
      K  : constant RT.Real_Array := [0.0, 1.0, 0.5];
      Y  : RT.Real_Array (0 .. 4);
      C  : aliased RT.Complex_Array := [0 .. 19 => RT.Zero];
      Sc : aliased RT.Complex_Array := [0 .. 2 => RT.Zero];
      H  : aliased RT.Real_Array := [0 .. 1 => 0.0];
      Hb : aliased RT.Real_Array := [0 .. 2 => 0.0];
      R  : Size_Result;

      procedure Names (Want : String) is
      begin
         Assert
           (not R.Ok and then Image (R.Failure.Name) = Want,
            "expected " & Want);
      end Names;
   begin
      S.Real_Samples.Overlap_Save_All (Em, Em, 2, Y, C, H, R);
      Names ("x");
      S.Real_Samples.Overlap_Save_All (X, Em, 2, Y, C, H, R);
      Names ("k");
      S.Real_Samples.Overlap_Save_All (X, K, 0, Y, C, H, R);
      Names ("block");
      S.Real_Samples.Overlap_Save_All (X, K, 2, Y, Sc, H, R);
      Names ("scratch");
      S.Real_Samples.Overlap_Save_All (X, K, 2, Y, C, Hb, R);
      Names ("history");
      S.Real_Samples.Overlap_Save_All (X, K, 2, Y (0 .. 3), C, H, R);
      Names ("out");
      S.Real_Samples.Overlap_Save_All (X, K, Size'Last, Y, C, H, R);
      Assert (not R.Ok and then R.Failure.Kind = No_Value, "block too large");
      S.Real_Samples.Overlap_Save_All (X, K, 2, Y, C, H, R);
      Assert (R.Ok and then R.Value = 5, "length");
      Assert (abs (Y (3) - 4.0) < 1.0e-14, "value");
   end Test_One_Shot_Errors;

   procedure Test_Direct_Fir (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := Signal (30, 0.4);
   begin
      for Nk in 1 .. 7 loop
         declare
            K    : aliased constant RT.Real_Array := Signal (Nk, 0.9);
            Want : RT.Real_Array (0 .. 30 + Nk - 2);
            Got  : RT.Real_Array (0 .. 30 + Nk - 2);
            H    : aliased RT.Real_Array := [0 .. Nk - 2 => 9.0];
            R    : Size_Result;
            St   : Status;
            Fir  : S.Real_Samples.Direct_Fir (K'Access, H'Access);
            Pos  : Natural := 0;
         begin
            D.Convolve (X, K, Full, Want, R);
            S.Real_Samples.Direct_Fir_All (X, K, Got, H, R);
            Assert (R.Ok and then R.Value = Want'Length, "length");
            Assert (Got = Want, "bit for bit as the direct sums" & Nk'Image);
            --  Groups of 4 samples give the same bits.
            S.Real_Samples.Start (Fir, St);
            Assert (St.Ok, "start");
            Got := [others => 0.0];
            while Pos < X'Length loop
               declare
                  M : constant Natural := Natural'Min (4, X'Length - Pos);
               begin
                  S.Real_Samples.Process
                    (Fir, X (Pos .. Pos + M - 1), Got (Pos .. Pos + M - 1), R);
                  Assert (R.Ok and then R.Value = Size (M), "process");
                  Pos := Pos + M;
               end;
            end loop;
            S.Real_Samples.Flush (Fir, Got (Pos .. Got'Last), R);
            Assert (R.Ok and then R.Value = Size (Nk - 1), "flush");
            Assert (Got = Want, "groups give the same bits" & Nk'Image);
            Assert (H = [H'Range => 0.0], "history reset");
         end;
      end loop;
   end Test_Direct_Fir;

   procedure Test_Direct_Fir_Complex
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X    : constant RT.Complex_Array :=
        [(1.0, 2.0), (-1.0, 0.5), (0.0, 3.0)];
      K    : aliased constant RT.Complex_Array := [(0.5, 1.0), (2.0, -1.0)];
      Want : RT.Complex_Array (0 .. 3);
      Got  : RT.Complex_Array (0 .. 3);
      H    : aliased RT.Complex_Array := [0 .. 0 => RT.Zero];
      R    : Size_Result;
   begin
      D.Convolve (X, K, Full, Want, R);
      S.Complex_Samples.Direct_Fir_All (X, K, Got, H, R);
      Assert (R.Ok and then Got = Want, "complex direct FIR");
   end Test_Direct_Fir_Complex;

   procedure Test_Direct_Fir_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Em  : aliased constant RT.Real_Array := [];
      X   : constant RT.Real_Array := [1.0, 2.0];
      K   : aliased constant RT.Real_Array := [1.0, 2.0];
      Y   : RT.Real_Array (0 .. 2) := [7.0, 7.0, 7.0];
      H   : aliased RT.Real_Array := [5.0];
      Hb  : aliased RT.Real_Array := [5.0, 5.0];
      Fir : S.Real_Samples.Direct_Fir (K'Access, H'Access);
      R   : Size_Result;
      St  : Status;

      procedure Names (Want : String) is
      begin
         Assert
           (not R.Ok and then Image (R.Failure.Name) = Want,
            "expected " & Want);
      end Names;
   begin
      S.Real_Samples.Direct_Fir_All (Em, K, Y, H, R);
      Names ("x");
      S.Real_Samples.Direct_Fir_All (X, Em, Y, H, R);
      Names ("k");
      S.Real_Samples.Direct_Fir_All (X, K, Y, Hb, R);
      Names ("history");
      S.Real_Samples.Direct_Fir_All (X, K, Y (0 .. 1), H, R);
      Names ("out");
      Assert (Y = [7.0, 7.0, 7.0] and then H = [5.0], "buffers unchanged");
      S.Real_Samples.Start (Fir, St);
      Assert (St.Ok, "start");
      S.Real_Samples.Process (Fir, Em, Y, R);
      Names ("input");
      S.Real_Samples.Process (Fir, X, Y (0 .. 0), R);
      Names ("output");
      S.Real_Samples.Process (Fir, X, Y, R);
      Assert (R.Ok and then R.Value = 2, "process");
      S.Real_Samples.Flush (Fir, Y (1 .. 0), R);
      Names ("output");
      Assert (H = [2.0], "a short flush output keeps the state");
   end Test_Direct_Fir_Errors;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "part 6 replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "part 6 replay f32");
      Register_Routine (T, Test_Block_Splits'Access, "stream block splits");
      Register_Routine (T, Test_Equals_Fft'Access, "stream equals fft");
      Register_Routine (T, Test_Second_Stream'Access, "stream restarts");
      Register_Routine (T, Test_Long_Kernel'Access, "stream long kernel");
      Register_Routine (T, Test_Input_Rules'Access, "stream input rules");
      Register_Routine (T, Test_One_Shot_Errors'Access, "stream errors");
      Register_Routine (T, Test_Direct_Fir'Access, "direct fir equals sums");
      Register_Routine
        (T, Test_Direct_Fir_Complex'Access, "direct fir complex");
      Register_Routine (T, Test_Direct_Fir_Errors'Access, "direct fir errors");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 6: stream");
   end Name;

end Part6_Tests;
