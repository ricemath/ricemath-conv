with AUnit.Assertions;
with Part4_Replay;
with Ricemath_Conv.Circular;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

package body Part4_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package D is new Ricemath_Conv.Direct_Sums (RT);
   package C is new Ricemath_Conv.Circular (RT);
   package F is new Ricemath_Conv.Fftconv (RT);

   use type RT.Real_Array;

   procedure Replay64 is new
     Part4_Replay (Long_Float, Long_Float'Model_Epsilon, 2.0**(-1022));
   procedure Replay32 is new
     Part4_Replay (Float, Long_Float (Float'Model_Epsilon), 2.0**(-126));

   --  Rows of the six functions in each fixture file (the same rows).
   Rows : constant := 19 + 19 + 82 + 78 + 81 + 75;

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay64 ("tests/fixtures/values.tsv", N, B);
      Assert (B = [B'Range => ' '], "f64 row failed: " & B);
      Assert (N = Rows, "f64 rows replayed:" & N'Image);
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay32 ("tests/fixtures/values_f32.tsv", N, B);
      Assert (B = [B'Range => ' '], "f32 row failed: " & B);
      Assert (N = Rows, "f32 rows replayed:" & N'Image);
   end Test_Replay_F32;

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-12);

   --  Port of the direct modes: full, same and valid of one example.
   procedure Test_Direct (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := [1.0, 2.0, 3.0];
      K : constant RT.Real_Array := [0.0, 1.0, 0.5];
      O : RT.Real_Array (0 .. 4) := [others => -9.0];
      R : Size_Result;
      E : constant RT.Real_Array := [0.0, 1.0, 2.5, 4.0, 1.5];
   begin
      D.Convolve (X, K, Full, O, R);
      Assert (R.Ok and then R.Value = 5, "full length");
      Assert (O = E, "full values");
      O := [others => -9.0];
      D.Convolve (X, K, Same, O, R);
      Assert (R.Ok and then R.Value = 3, "same length");
      Assert (O (0 .. 2) = [1.0, 2.5, 4.0] and then O (3) = -9.0, "same");
      D.Convolve (X, K, Valid, O, R);
      Assert (R.Ok and then R.Value = 1 and then O (0) = 2.5, "valid");
      D.Correlate (X, K, Full, O, R);
      Assert (R.Ok and then O = [0.5, 2.0, 3.5, 3.0, 0.0], "correlate full");
   end Test_Direct;

   procedure Test_Direct_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := [1.0, 2.0];
      K : constant RT.Real_Array := [1.0, 1.0, 1.0];
      N : constant RT.Real_Array (1 .. 0) := [others => 0.0];
      O : RT.Real_Array (0 .. 1) := [7.0, 7.0];
      R : Size_Result;
   begin
      D.Convolve (N, K, Full, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "x", "x empty");
      D.Convolve (X, N, Full, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k", "k empty");
      D.Convolve (X, K, Valid, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k", "k long");
      D.Convolve (X, X, Full, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "out", "out short");
      Assert (O = [7.0, 7.0], "output untouched");
   end Test_Direct_Errors;

   --  Ports of tests/circular.rs: identity and shift, commutation, fold of
   --  the linear output, sum of outputs, conjugate kernel and error order.
   procedure Test_Circular (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X                   : constant RT.Real_Array :=
        [1.0, -2.0, 3.0, 0.5, 4.0];
      K                   : constant RT.Real_Array := [0.25, 1.5, -1.0];
      One                 : constant RT.Real_Array := [1 => 1.0];
      Sh                  : constant RT.Real_Array := [0.0, 1.0];
      O                   : RT.Real_Array (0 .. 4) := [others => 0.0];
      P                   : RT.Real_Array (0 .. 4) := [others => 0.0];
      L                   : RT.Real_Array (0 .. 6) := [others => 0.0];
      Fold                : RT.Real_Array (0 .. 4) := [others => 0.0];
      Sum_O, Sum_X, Sum_K : Long_Float := 0.0;
      R                   : Size_Result;
   begin
      C.Circular_Convolve (X, One, O, R);
      Assert (R.Ok and then R.Value = 5 and then O = X, "delta identity");
      C.Circular_Convolve (X, Sh, O, R);
      Assert (R.Ok and then O = [4.0, 1.0, -2.0, 3.0, 0.5], "delta shift");
      C.Circular_Convolve (X, X, O, R);
      C.Circular_Convolve (X, X, P, R);
      Assert (O = P, "commutes with itself");
      C.Circular_Convolve (X, K, O, R);
      D.Convolve (X, K, Full, L, R);
      for I in L'Range loop
         Fold (I mod 5) := Fold (I mod 5) + L (I);
      end loop;
      for I in O'Range loop
         Assert (Near (O (I), Fold (I)), "linear folded modulo n");
         Sum_O := Sum_O + O (I);
         Sum_X := Sum_X + X (I);
      end loop;
      for V of K loop
         Sum_K := Sum_K + V;
      end loop;
      Assert (Near (Sum_O, Sum_X * Sum_K), "sum of outputs");
      C.Circular_Correlate (X, K, O, R);
      for T2 in 0 .. 4 loop
         declare
            S : Long_Float := 0.0;
         begin
            for J in K'Range loop
               S := S + K (J) * X ((T2 + J) mod 5);
            end loop;
            Assert (Near (O (T2), S), "correlation kernel");
         end;
      end loop;
   end Test_Circular;

   procedure Test_Circular_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := [1.0, 2.0, 3.0];
      N : constant RT.Real_Array (1 .. 0) := [others => 0.0];
      L : constant RT.Real_Array := [1.0, 1.0, 1.0, 1.0];
      O : RT.Real_Array (0 .. 1) := [7.0, 7.0];
      R : Size_Result;
   begin
      C.Circular_Convolve (N, N, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "x", "x first");
      C.Circular_Convolve (X, N, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k", "k empty");
      C.Circular_Convolve (X, L, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k", "k longer");
      C.Circular_Convolve (X, X, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "out", "out short");
      Assert (O = [7.0, 7.0], "output untouched");
   end Test_Circular_Errors;

   --  The 2-D functions: a 2 x 2 signal and a delta shifted one row.
   procedure Test_Circular_2d (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : constant RT.Real_Array := [1.0, 2.0, 3.0, 4.0];
      K : constant RT.Real_Array := [0.0, 0.0, 1.0, 0.0];
      O : RT.Real_Array (0 .. 3) := [others => 0.0];
      R : Size_Result;
   begin
      C.Circular_Convolve_2d (X, 2, K, 2, O, R);
      Assert (R.Ok and then R.Value = 4, "2d length");
      Assert (O = [3.0, 4.0, 1.0, 2.0], "2d shift by one row");
      C.Circular_Correlate_2d (X, 2, K, 2, O, R);
      Assert (R.Ok and then O = [3.0, 4.0, 1.0, 2.0], "2d correlate");
      C.Circular_Convolve_2d (X, 3, K, 2, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "rows", "rows");
      C.Circular_Convolve_2d (X, 2, K, 3, O, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k_rows", "k_rows");
   end Test_Circular_2d;

   --  The FFT: the twiddles, an inverse that undoes a forward transform,
   --  and an agreement of fftconvolve with the direct sums.
   procedure Test_Fft (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X  : constant RT.Real_Array := [1.0, 2.0, 3.0, -1.0, 0.5];
      K  : constant RT.Real_Array := [0.5, -1.0, 2.0];
      W  : RT.Complex_Array (0 .. 3);
      Dt : RT.Complex_Array (0 .. 7);
      Sv : constant RT.Complex_Array := [0 .. 7 => (1.0, 0.0)];
      S  : RT.Complex_Array (0 .. 39) := [others => RT.Zero];
      Od : RT.Real_Array (0 .. 6) := [others => 0.0];
      Ft : RT.Real_Array (0 .. 6) := [others => 0.0];
      R  : Size_Result;
      St : Status;
   begin
      F.Twiddles (W);
      Assert (Near (W (0).Re, 1.0) and then Near (W (0).Im, 0.0), "w0");
      Assert (Near (W (2).Re, 0.0) and then Near (W (2).Im, -1.0), "w2");
      Dt := Sv;
      F.Fft (Dt, W, False, St);
      Assert (St.Ok and then Near (Dt (0).Re, 8.0), "dc term");
      Assert (Near (Dt (1).Re, 0.0) and then Near (Dt (5).Im, 0.0), "rest");
      F.Fft (Dt, W, True, St);
      Assert (St.Ok and then Near (Dt (0).Re / 8.0, 1.0), "inverse");
      F.Fft (Dt (0 .. 5), W, False, St);
      Assert (not St.Ok, "not a power of two");
      D.Convolve (X, K, Full, Od, R);
      F.Fftconvolve (X, K, Full, Ft, S, R);
      Assert (R.Ok and then R.Value = 7, "fft length");
      for I in Od'Range loop
         Assert (Near (Od (I), Ft (I)), "fft agrees with direct");
      end loop;
      F.Fftcorrelate (X, K, Full, Ft, S, R);
      D.Correlate (X, K, Full, Od, R);
      for I in Od'Range loop
         Assert (Near (Od (I), Ft (I)), "fft correlate agrees");
      end loop;
      F.Fftconvolve (X, K, Full, Ft, S (0 .. 5), R);
      Assert
        (not R.Ok and then Image (R.Failure.Name) = "scratch",
         "scratch too short");
   end Test_Fft;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "part 4 replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "part 4 replay f32");
      Register_Routine (T, Test_Direct'Access, "direct modes");
      Register_Routine (T, Test_Direct_Errors'Access, "direct error order");
      Register_Routine (T, Test_Circular'Access, "circular properties");
      Register_Routine (T, Test_Circular_Errors'Access, "circular errors");
      Register_Routine (T, Test_Circular_2d'Access, "circular 2d");
      Register_Routine (T, Test_Fft'Access, "fft and fftconvolve");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_conv part 4: circular direct fftconv");
   end Name;

end Part4_Tests;
