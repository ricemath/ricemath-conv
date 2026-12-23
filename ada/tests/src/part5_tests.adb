with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Fixture;
with Part5_Replay;
with Ricemath_Conv.Auto;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Float_Ops;
with Ricemath_Conv.Methods;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Overlap_Blocks;
with Ricemath_Conv.Real_Types;

package body Part5_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package O is new Ricemath_Conv.Overlap_Blocks (RT);
   package A is new Ricemath_Conv.Auto (RT);
   package D is new Ricemath_Conv.Direct_Sums (RT);
   package F is new Ricemath_Conv.Fftconv (RT);
   package Ops is new Ricemath_Conv.Float_Ops (Long_Float);

   use type RT.Complex;
   use type RT.Real_Array;
   use type RT.Complex_Array;
   use type Methods.Method_Result;

   Max : constant Size := Size'Last;

   procedure Replay64 is new
     Part5_Replay (Long_Float, Long_Float'Model_Epsilon, 2.0**(-1022));
   procedure Replay32 is new
     Part5_Replay (Float, Long_Float (Float'Model_Epsilon), 2.0**(-126));

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay64 ("tests/fixtures/values.tsv", N, B);
      Assert (B = [B'Range => ' '], "f64 row failed: " & B);
      Assert (N = 310, "f64 rows replayed:" & N'Image);
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N : Natural;
      B : String (1 .. 80);
   begin
      Replay32 ("tests/fixtures/values_f32.tsv", N, B);
      Assert (B = [B'Range => ' '], "f32 row failed: " & B);
      Assert (N = 310, "f32 rows replayed:" & N'Image);
   end Test_Replay_F32;

   function Parse (S : String) return Size is
      V : Size := 0;
   begin
      for C of S loop
         V := V * 10 + Size (Character'Pos (C) - Character'Pos ('0'));
      end loop;
      return V;
   end Parse;

   --  The N-th item of a comma list.
   function Item (Args : String; N : Positive) return String is
      First : Positive := Args'First;
      Count : Positive := 1;
   begin
      for I in Args'Range loop
         if Args (I) = ',' then
            if Count = N then
               return Args (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Args (First .. Args'Last);
   end Item;

   function Method_Of (S : String) return Method
   is (if S = "fft"
       then Fft
       elsif S = "overlap_add"
       then Overlap_Add
       else Direct);

   --  Every exact row of method_cost and choose_method: the value, or the
   --  error kind and the input name.
   procedure Test_Exact_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R     : constant Fixture.Read_Result :=
        Fixture.Read_File ("tests/fixtures/exact.tsv");
      Count : Natural := 0;
   begin
      Assert (R.Ok, "exact.tsv does not read");
      declare
         Fn : constant Natural := Fixture.Col (R.Data, "function");
         Ar : constant Natural := Fixture.Col (R.Data, "args");
         Er : constant Natural := Fixture.Col (R.Data, "error");
         Va : constant Natural := Fixture.Col (R.Data, "value");
      begin
         for Row of R.Data.Rows loop
            if Row (Fn) in "method_cost" | "choose_method" then
               declare
                  Args : constant String := Row (Ar);
                  Want : constant String := Row (Er);
                  Id   : constant String := Row (Fn) & " " & Args;
                  Cost : Size_Result;
                  Pick : Methods.Method_Result;
                  Fail : Error;
                  Ok   : Boolean;
               begin
                  Count := Count + 1;
                  if Row (Fn) = "method_cost" then
                     Cost :=
                       Methods.Method_Cost
                         (Method_Of (Item (Args, 1)),
                          Parse (Item (Args, 2)),
                          Parse (Item (Args, 3)),
                          Item (Args, 4) = "1");
                     Ok := Cost.Ok;
                     if not Ok then
                        Fail := Cost.Failure;
                     elsif Want = "-" then
                        Assert
                          (Cost.Value = Parse (Row (Va)),
                           "value differs: " & Id);
                     end if;
                  else
                     Pick :=
                       Methods.Choose_Method
                         (Parse (Item (Args, 1)),
                          Parse (Item (Args, 2)),
                          Item (Args, 3) = "1",
                          Item (Args, 4) = "1");
                     Ok := Pick.Ok;
                     if not Ok then
                        Fail := Pick.Failure;
                     elsif Want = "-" then
                        Assert
                          (Pick.Value = Method_Of (Row (Va)),
                           "choice differs: " & Id);
                     end if;
                  end if;
                  if Want = "-" then
                     Assert (Ok, "unexpected error: " & Id);
                  elsif Want = "NoValue" then
                     Assert (not Ok and then Fail.Kind = No_Value, Id);
                  else
                     Assert
                       (not Ok
                        and then Fail.Kind = Invalid_Input
                        and then "InvalidInput:" & Image (Fail.Name) = Want,
                        "InvalidInput wanted: " & Id);
                  end if;
               end;
            end if;
         end loop;
      end;
      Assert (Count = 660 + 440, "rows replayed:" & Count'Image);
   end Test_Exact_Replay;

   function Cost (M : Method; Nx, Nk : Size; Cx : Boolean) return Size
   is (Methods.Method_Cost (M, Nx, Nk, Cx).Value);

   function Block (Nx, Nk : Size) return Size
   is (Oa_Block_Len (Nx, Nk).Value);

   --  Port of the cost-order tests of tests/method.rs.
   procedure Test_Cost_Order (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Cx in Boolean loop
         for M in Method loop
            for Nx in Size range 1 .. 300 loop
               for Nk in Size range 1 .. 300 loop
                  declare
                     C : constant Size := Cost (M, Nx, Nk, Cx);
                  begin
                     if M /= Overlap_Add
                       or else Block (Nx, Nk) = Block (Nx + 1, Nk)
                     then
                        Assert (C <= Cost (M, Nx + 1, Nk, Cx), "nx rises");
                     end if;
                     if M /= Overlap_Add
                       or else Block (Nx, Nk) = Block (Nx, Nk + 1)
                     then
                        Assert (C <= Cost (M, Nx, Nk + 1, Cx), "nk rises");
                     end if;
                  end;
               end loop;
            end loop;
         end loop;
      end loop;
   end Test_Cost_Order;

   procedure Test_Oa_Cost_Falls (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      for Cx in Boolean loop
         Assert (Block (59, 4) = 32 and then Block (59, 5) = 64, "blocks");
         Assert (Cost (Overlap_Add, 59, 4, Cx) = 6176, "cost 4");
         Assert (Cost (Overlap_Add, 59, 5, Cx) = 6144, "cost 5");
      end loop;
      Assert (Cost (Direct, 3, 5, False) = 30, "direct real example");
      Assert (Cost (Direct, 3, 5, True) = 120, "direct complex example");
   end Test_Oa_Cost_Falls;

   procedure Test_Choice (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Cx in Boolean loop
         for Nx in Size range 1 .. 300 loop
            for Nk in Size range 1 .. 300 loop
               declare
                  Pick : constant Methods.Method_Result :=
                    Methods.Choose_Method (Nx, Nk, Cx, True);
                  Bad  : constant Methods.Method_Result :=
                    Methods.Choose_Method (Nx, Nk, Cx, False);
               begin
                  Assert (Bad = (Ok => True, Value => Direct), "non-finite");
                  Assert (Pick.Ok, "choice");
                  for M in Method loop
                     Assert
                       (Cost (Pick.Value, Nx, Nk, Cx) <= Cost (M, Nx, Nk, Cx),
                        "least cost");
                  end loop;
               end;
            end loop;
         end loop;
         Assert
           (Methods.Choose_Method (Max, Max, Cx, False)
            = (Ok => True, Value => Direct),
            "max non-finite");
         Assert
           (Methods.Choose_Method (Max, Max, Cx, True)
            = (Ok => True, Value => Direct),
            "saturated tie keeps direct");
         for Nk in Size'(1) .. 2 loop
            Assert (Cost (Direct, Max, Nk, Cx) = Max, "saturated direct");
            for M in Fft .. Overlap_Add loop
               Assert
                 (not Methods.Method_Cost (M, Max, Nk, Cx).Ok
                  and then Methods.Method_Cost (M, Max, Nk, Cx).Failure.Kind
                           = No_Value,
                  "unavailable length");
            end loop;
         end loop;
      end loop;
   end Test_Choice;

   procedure Test_Empty_Lengths (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      for Cx in Boolean loop
         for M in Method loop
            declare
               E1 : constant Size_Result := Methods.Method_Cost (M, 0, 0, Cx);
               E2 : constant Size_Result := Methods.Method_Cost (M, 3, 0, Cx);
            begin
               Assert
                 (not E1.Ok and then Image (E1.Failure.Name) = "nx", "nx");
               Assert
                 (not E2.Ok and then Image (E2.Failure.Name) = "nk", "nk");
            end;
         end loop;
         for Fin in Boolean loop
            declare
               E1 : constant Methods.Method_Result :=
                 Methods.Choose_Method (0, 0, Cx, Fin);
               E2 : constant Methods.Method_Result :=
                 Methods.Choose_Method (4, 0, Cx, Fin);
            begin
               Assert
                 (not E1.Ok and then Image (E1.Failure.Name) = "nx", "cx");
               Assert
                 (not E2.Ok and then Image (E2.Failure.Name) = "nk", "ck");
            end;
         end loop;
      end loop;
   end Test_Empty_Lengths;

   --  A deterministic test signal as the Rust tests: sin (a i) + 0.25 and
   --  0.5 sin (a i).
   function Sig (N : Natural; Freq : Long_Float) return RT.Complex_Array is
      R : RT.Complex_Array (0 .. N - 1);
   begin
      for I in R'Range loop
         declare
            V : constant Long_Float :=
              Ada.Numerics.Long_Elementary_Functions.Sin
                (Freq * Long_Float (I));
         begin
            R (I) := (Re => V + 0.25, Im => V * 0.5);
         end;
      end loop;
      return R;
   end Sig;

   function Reals_Of (C : RT.Complex_Array) return RT.Real_Array is
      R : RT.Real_Array (C'Range);
   begin
      for I in C'Range loop
         R (I) := C (I).Re;
      end loop;
      return R;
   end Reals_Of;

   function Norm (X : RT.Complex_Array) return Long_Float is
      S : Long_Float := 0.0;
   begin
      for V of X loop
         S := S + V.Re * V.Re + V.Im * V.Im;
      end loop;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (S);
   end Norm;

   function Diff (P, Q : RT.Complex_Array; N : Natural) return Long_Float is
      D : RT.Complex_Array (0 .. N - 1);
   begin
      for I in D'Range loop
         D (I) := (Re => P (I).Re - Q (I).Re, Im => P (I).Im - Q (I).Im);
      end loop;
      return Norm (D);
   end Diff;

   function Log2 (N : Size) return Long_Float is
      V : Size := N;
      R : Long_Float := 0.0;
   begin
      while V > 1 loop
         V := V / 2;
         R := R + 1.0;
      end loop;
      return Long_Float'Max (R, 1.0);
   end Log2;

   --  Port of equals_fft_and_direct_for_one_to_five_blocks (f64, complex
   --  and real samples): the norm of the difference is within the bound.
   procedure Test_Equality (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Sizes : constant array (1 .. 13) of Natural :=
        [10, 119, 120, 121, 239, 240, 241, 359, 360, 361, 400, 480, 481];
      K     : constant RT.Complex_Array := Sig (9, 1.1);
   begin
      for Nx of Sizes loop
         declare
            X   : constant RT.Complex_Array := Sig (Nx, 0.37);
            Blk : constant Size := Block (Size (Nx), 9);
         begin
            for M in Mode loop
               declare
                  N     : constant Natural :=
                    Natural (Output_Len (Size (Nx), 9, M).Value);
                  Bound : constant Long_Float :=
                    8.0
                    * Long_Float'Model_Epsilon
                    * Log2 (Blk)
                    * Norm (X)
                    * Norm (K);
                  Seed  : constant RT.Complex_Array (0 .. N) :=
                    [others => (Re => 7.0, Im => 0.0)];
                  Oa    : RT.Complex_Array := Seed;
                  Other : RT.Complex_Array (0 .. N - 1);
                  Sc    :
                    RT.Complex_Array
                      (0 .. Natural (Oa_Scratch_Len (Size (Nx), 9).Value) - 1);
                  Fs    :
                    RT.Complex_Array
                      (0
                       .. Natural (Fft_Scratch_Len (Size (Nx), 9).Value) - 1);
                  R     : Size_Result;
               begin
                  O.Oaconvolve (X, K, M, Oa, Sc, R);
                  Assert (R.Ok and then R.Value = Size (N), "length");
                  Assert (Oa (N) = Seed (N), "only the window is written");
                  F.Fftconvolve (X, K, M, Other, Fs, R);
                  Assert (Diff (Oa, Other, N) <= Bound, "FFT" & Nx'Image);
                  D.Convolve (X, K, M, Other, R);
                  Assert (Diff (Oa, Other, N) <= Bound, "direct" & Nx'Image);
               end;
            end loop;
         end;
      end loop;
   end Test_Equality;

   procedure Test_Real_Equality (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X  : constant RT.Real_Array := Reals_Of (Sig (241, 0.37));
      K  : constant RT.Real_Array := Reals_Of (Sig (9, 1.1));
      Oa : RT.Real_Array (0 .. 249);
      Dr : RT.Real_Array (0 .. 249);
      Sc : RT.Complex_Array (0 .. Natural (Oa_Scratch_Len (241, 9).Value) - 1);
      R  : Size_Result;
      Mx : Long_Float := 0.0;
   begin
      O.Oaconvolve (X, K, Full, Oa, Sc, R);
      D.Convolve (X, K, Full, Dr, R);
      Assert (R.Ok and then R.Value = 249, "length");
      for I in Oa'Range loop
         Mx := Long_Float'Max (Mx, abs (Oa (I) - Dr (I)));
      end loop;
      Assert (Mx <= 1.0e-12, "real overlap-add equals direct");
   end Test_Real_Equality;

   --  Port of correlation_is_reversed_conjugate_convolution_bit_for_bit.
   procedure Test_Correlation (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X  : constant RT.Complex_Array := Sig (241, 0.37);
      K  : constant RT.Complex_Array := Sig (9, 1.1);
      Kr : RT.Complex_Array (0 .. 8);
      Sc : RT.Complex_Array (0 .. Natural (Oa_Scratch_Len (241, 9).Value) - 1);
      R  : Size_Result;
   begin
      for I in Kr'Range loop
         Kr (I) := RT.Conj (K (8 - I));
      end loop;
      for M in Mode loop
         declare
            N : constant Natural := Natural (Output_Len (241, 9, M).Value);
            P : RT.Complex_Array (0 .. N - 1) := [others => RT.Zero];
            Q : RT.Complex_Array (0 .. N - 1) := [others => RT.Zero];
         begin
            O.Oacorrelate (X, K, M, P, Sc, R);
            Assert (R.Ok and then R.Value = Size (N), "correlate length");
            O.Oaconvolve (X, Kr, M, Q, Sc, R);
            Assert (P = Q, "bit for bit");
         end;
      end loop;
   end Test_Correlation;

   --  Port of the doc examples and the error order of overlap_add.rs.
   procedure Test_Oa_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X  : constant RT.Real_Array := [1.0, 2.0, 3.0];
      K  : constant RT.Real_Array := [1.0, 0.5];
      E  : constant RT.Real_Array (1 .. 0) := [others => 0.0];
      Y  : RT.Real_Array (0 .. 3) := [others => 7.0];
      Sc : RT.Complex_Array (0 .. 9) := [others => RT.Zero];
      R  : Size_Result;
      Nn : constant RT.Real_Array := [1.0, Ops.Infinity];
   begin
      O.Oaconvolve (X, K, Full, Y, Sc, R);
      Assert (R.Ok and then R.Value = 4, "doc example length");
      Assert
        (abs (Y (0) - 1.0) < 1.0e-14
         and then abs (Y (1) - 2.5) < 1.0e-14
         and then abs (Y (2) - 4.0) < 1.0e-14
         and then abs (Y (3) - 1.5) < 1.0e-14,
         "doc example values");
      Y := [others => 7.0];
      O.Oaconvolve (E, K, Full, Y, Sc, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "x", "x empty");
      O.Oaconvolve (X, E, Full, Y, Sc, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k", "k empty");
      O.Oaconvolve (K, X, Valid, Y, Sc, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "k", "k long");
      O.Oaconvolve (X, K, Full, Y (0 .. 2), Sc, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "out", "out short");
      O.Oaconvolve (X, K, Full, Y, Sc (0 .. 8), R);
      Assert
        (not R.Ok and then Image (R.Failure.Name) = "scratch",
         "scratch short");
      Assert (Y = [7.0, 7.0, 7.0, 7.0], "output untouched");
      O.Oaconvolve (Nn, K, Full, Y, Sc, R);
      Assert
        (R.Ok
         and then R.Value = 3
         and then (for all I in 0 .. 2 => Y (I) /= Y (I))
         and then Y (3) = 7.0,
         "non-finite is NaN in the window only");
   end Test_Oa_Errors;

   --  Port of equals_chosen_method_bit_for_bit and the finite rule.
   procedure Test_Auto (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Cases   : constant array (1 .. 4) of Natural := [3, 40, 300, 1024];
      Kernels : constant array (1 .. 5) of Natural := [1, 4, 9, 64, 256];
      R       : Size_Result;
   begin
      for Nx of Cases loop
         for Nk of Kernels loop
            if Nk <= Nx then
               declare
                  X  : constant RT.Real_Array := Reals_Of (Sig (Nx, 0.37));
                  K  : constant RT.Real_Array := Reals_Of (Sig (Nk, 1.1));
                  N  : constant Natural := Nx + Nk - 1;
                  P  : RT.Real_Array (0 .. N - 1) := [others => 0.0];
                  Q  : RT.Real_Array (0 .. N - 1) := [others => 1.0];
                  Sc :
                    RT.Complex_Array
                      (0
                       .. Natural
                            (Fft_Scratch_Len (Size (Nx), Size (Nk)).Value)
                          - 1);
                  Ch : constant Methods.Method_Result :=
                    Methods.Choose_Method (Size (Nx), Size (Nk), False, True);
               begin
                  A.Convolve_Auto (X, K, Full, P, Sc, R);
                  Assert (R.Ok and then R.Value = Size (N), "auto length");
                  case Ch.Value is
                     when Direct      =>
                        D.Convolve (X, K, Full, Q, R);

                     when Fft         =>
                        F.Fftconvolve (X, K, Full, Q, Sc, R);

                     when Overlap_Add =>
                        O.Oaconvolve (X, K, Full, Q, Sc, R);
                  end case;
                  Assert (P = Q, "auto equals chosen method" & Nx'Image);
                  A.Correlate_Auto (X, K, Full, P, Sc, R);
                  case Ch.Value is
                     when Direct      =>
                        D.Correlate (X, K, Full, Q, R);

                     when Fft         =>
                        F.Fftcorrelate (X, K, Full, Q, Sc, R);

                     when Overlap_Add =>
                        O.Oacorrelate (X, K, Full, Q, Sc, R);
                  end case;
                  Assert (P = Q, "correlate equals chosen method");
               end;
            end if;
         end loop;
      end loop;
   end Test_Auto;

   procedure Test_Auto_Local_Nan (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X  : RT.Real_Array (0 .. 1023) := [others => 1.0];
      K  : constant RT.Real_Array (0 .. 255) := [others => 0.5];
      Y  : RT.Real_Array (0 .. 1278) := [others => 0.0];
      Sc :
        RT.Complex_Array
          (0 .. Natural (Fft_Scratch_Len (1024, 256).Value) - 1) :=
          [others => RT.Zero];
      R  : Size_Result;
   begin
      X (512) := Ops.Infinity;
      Assert
        (Methods.Choose_Method (1024, 256, False, False).Value = Direct,
         "direct for non-finite");
      A.Convolve_Auto (X, K, Full, Y, Sc, R);
      Assert (R.Ok, "runs");
      Assert (Y (0) = Y (0) and then Y (0) < Long_Float'Last, "start local");
      Assert (not RT.Is_Finite (Y (600)), "the non-finite value spreads");
   end Test_Auto_Local_Nan;

   --  Input checks come first and leave the output unchanged.
   procedure Test_Auto_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E   : constant RT.Real_Array (1 .. 0) := [others => 0.0];
      One : constant RT.Real_Array := [1.0];
      Two : constant RT.Real_Array := [1.0, 2.0];
      Y   : RT.Real_Array (0 .. 0) := [7.0];
      Sc  : RT.Complex_Array (1 .. 0);
      R   : Size_Result;

      procedure Check (Name : String; Text : String) is
      begin
         Assert (not R.Ok and then Image (R.Failure.Name) = Name, Text);
         Assert (Y = [7.0], "output unchanged: " & Text);
      end Check;
   begin
      A.Convolve_Auto (E, E, Full, Y (1 .. 0), Sc, R);
      Check ("x", "x empty");
      A.Convolve_Auto (One, E, Full, Y (1 .. 0), Sc, R);
      Check ("k", "k empty");
      A.Correlate_Auto (One, Two, Valid, Y (1 .. 0), Sc, R);
      Check ("k", "k long");
      A.Correlate_Auto (One, One, Full, Y (1 .. 0), Sc, R);
      Check ("out", "out short");
      A.Convolve_Auto (One, One, Full, Y, Sc, R);
      Check ("scratch", "scratch short");
   end Test_Auto_Errors;

   procedure Test_Batch (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X  : constant RT.Real_Array := [1.0, 2.0, 3.0];
      K  : constant RT.Real_Array := [1.0, 1.0];
      Y  : RT.Real_Array (0 .. 4) := [others => 0.0];
      Sc : RT.Complex_Array (0 .. 9) := [others => RT.Zero];
      R  : Size_Result;
   begin
      A.Convolve_Batch (X, [1, 2], K, Full, Y, Sc, R);
      Assert (R.Ok and then R.Value = 5, "batch length");
      Assert (Y = [1.0, 1.0, 2.0, 5.0, 3.0], "batch values");
      A.Correlate_Batch (X, [1, 2], K, Full, Y, Sc, R);
      Assert (R.Ok and then R.Value = 5, "batch correlate length");
      A.Convolve_Batch (X, [1, 1], K, Full, Y, Sc, R);
      Assert
        (not R.Ok and then Image (R.Failure.Name) = "lens", "sum differs");
      A.Convolve_Batch (X, [0, 3], K, Full, Y, Sc, R);
      Assert
        (not R.Ok and then Image (R.Failure.Name) = "lens", "zero length");
      A.Convolve_Batch (X, [1, 2], K, Valid, Y, Sc, R);
      Assert
        (not R.Ok and then Image (R.Failure.Name) = "k", "valid and short");
      A.Convolve_Batch (X, [1, 2], K, Full, Y (0 .. 3), Sc, R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "out", "out short");
      A.Convolve_Batch (X, [1, 2], K, Full, Y, Sc (0 .. 3), R);
      Assert (not R.Ok and then Image (R.Failure.Name) = "scratch", "scratch");
   end Test_Batch;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "part 5 replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "part 5 replay f32");
      Register_Routine (T, Test_Exact_Replay'Access, "method exact replay");
      Register_Routine (T, Test_Cost_Order'Access, "method cost order");
      Register_Routine (T, Test_Oa_Cost_Falls'Access, "oa cost can fall");
      Register_Routine (T, Test_Choice'Access, "method choice");
      Register_Routine (T, Test_Empty_Lengths'Access, "method error order");
      Register_Routine (T, Test_Equality'Access, "oa equals fft and direct");
      Register_Routine (T, Test_Real_Equality'Access, "oa real samples");
      Register_Routine (T, Test_Correlation'Access, "oa correlation");
      Register_Routine (T, Test_Oa_Errors'Access, "oa errors");
      Register_Routine (T, Test_Auto'Access, "auto equals chosen method");
      Register_Routine (T, Test_Auto_Local_Nan'Access, "auto non-finite");
      Register_Routine (T, Test_Auto_Errors'Access, "auto error order");
      Register_Routine (T, Test_Batch'Access, "auto batch");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 5: method, overlap-add, auto");
   end Name;

end Part5_Tests;
