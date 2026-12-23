with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Conv.Exact;
with Ricemath_Conv.Float_Ops;
with Ricemath_Conv.Lcurve;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Wiener;

--  Part 8 tests: ports of tests/exact.rs and tests/lcurve.rs. The fixture
--  files hold no row of convolve_exact, exact_scratch_len or
--  tikhonov_lcurve, so there is no replay to run for these functions.

package body Part8_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Exact;
   use Ricemath_Conv.Modes;

   package LF renames Ada.Numerics.Long_Elementary_Functions;

   type U64 is mod 2**64;

   --  Test numbers made by a linear congruential formula, in [-m, m].
   function Numbers (N : Natural; Seed : U64; M : Int_64) return Int_64_Array
   is
      V    : Int_64_Array (0 .. N - 1);
      S    : U64 := Seed;
      Span : constant U64 := U64 (2 * Int_128 (M) + 1);
   begin
      for E of V loop
         S := S * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
         E := Int_64 (Int_128 ((S / 2**11) mod Span) - Int_128 (M));
      end loop;
      return V;
   end Numbers;

   function Definition (X, K : Int_64_Array) return Int_128_Array is
      V : Int_128_Array (0 .. X'Length + K'Length - 2) := [others => 0];
   begin
      for I in 0 .. X'Length - 1 loop
         for J in 0 .. K'Length - 1 loop
            V (I + J) :=
              V (I + J)
              + Int_128 (X (X'First + I)) * Int_128 (K (K'First + J));
         end loop;
      end loop;
      return V;
   end Definition;

   --  The scratch of the row (Exact_Scratch_Len) and the call.
   procedure Run
     (X, K   : Int_64_Array;
      Output : out Int_128_Array;
      Result : out Size_Result)
   is
      Need : constant Size_Result :=
        Exact_Scratch_Len (Size (X'Length), Size (K'Length));
   begin
      Output := [others => 0];
      if not Need.Ok then
         Result := Need;
         return;
      end if;
      declare
         S : Word_Array (0 .. Natural (Need.Value) - 1) := [others => 0];
      begin
         Convolve_Exact (X, K, Output, S, Result);
      end;
   end Run;

   function Equals_Definition (X, K : Int_64_Array) return Boolean is
      D : constant Int_128_Array := Definition (X, K);
      O : Int_128_Array (D'Range);
      R : Size_Result;
   begin
      Run (X, K, O, R);
      return R.Ok and then R.Value = Size (D'Length) and then O = D;
   end Equals_Definition;

   --  Given random integers of several sizes, when convolved, then the
   --  result equals the direct sum in Int_128.
   procedure Test_Exact_Random (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Row is record
         Nx, Nk : Natural;
         M      : Int_64;
         Seed   : U64;
      end record;
      Rows : constant array (1 .. 6) of Row :=
        [(5, 3, 1_000, 1),
         (100, 70, 2**40, 2),
         (33, 200, 2**20, 3),
         (300, 40, 2**58, 4),
         (64, 64, Int_64'Last / 2**6, 5),
         (1000, 33, 2**30, 6)];
   begin
      for R of Rows loop
         Assert
           (Equals_Definition
              (Numbers (R.Nx, R.Seed, R.M), Numbers (R.Nk, R.Seed + 100, R.M)),
            "row" & R.Nx'Image & R.Nk'Image);
      end loop;
   end Test_Exact_Random;

   --  Given lengths around the direct limit and the extreme values, then
   --  the result equals the direct sum.
   procedure Test_Exact_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for N in 31 .. 34 loop
         Assert
           (Equals_Definition
              (Numbers (N + 5, 9, 2**50), Numbers (N, 10, 2**50)),
            "limit" & N'Image);
      end loop;
      Assert
        (Equals_Definition ([1 .. 40 => Int_64'First], [1 .. 40 => 1]),
         "minimum");
      Assert
        (Equals_Definition ([1 .. 60 => Int_64'Last], [-1, 1]), "maximum");
   end Test_Exact_Edges;

   --  Given a result that can pass Int_128, then error x and no write.
   procedure Test_Exact_Overflow (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X : constant Int_64_Array (1 .. 4) := [others => Int_64'Last];
      O : Int_128_Array (0 .. 6) := [others => 0];
      B : constant Int_64_Array (1 .. 40) := [others => Int_64'First];
      P : Int_128_Array (0 .. 78) := [others => 0];
      S : Word_Array (1 .. 0) := [];
      R : Size_Result;
   begin
      Convolve_Exact (X, X, O, S, R);
      Assert
        (not R.Ok
         and then R.Failure.Kind = Invalid_Input
         and then Image (R.Failure.Name) = "x",
         "bound x");
      Assert ((for all V of O => V = 0), "no write 1");
      Convolve_Exact (B, B, P, S, R);
      Assert (not R.Ok, "bound big");
      Assert ((for all V of P => V = 0), "no write 2");
   end Test_Exact_Overflow;

   --  The input rules of Convolve_Exact, in order.
   procedure Test_Exact_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O    : Int_128_Array (0 .. 2) := [others => 0];
      None : constant Int_64_Array (1 .. 0) := [];
      S    : Word_Array (1 .. 0) := [];
      S10  : Word_Array (0 .. 9) := [others => 0];
      X100 : constant Int_64_Array := Numbers (100, 1, 5);
      Big  : Int_128_Array (0 .. 198) := [others => 0];
      R    : Size_Result;
      Z    : Size_Result;

      procedure Want (Name : String; Why : String) is
      begin
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then Image (R.Failure.Name) = Name,
            Why);
      end Want;
   begin
      Convolve_Exact (None, [1], O, S, R);
      Want ("x", "x empty");
      Convolve_Exact ([1], None, O, S, R);
      Want ("k", "k empty");
      Convolve_Exact ([1, 2], [1, 2], O (0 .. 1), S, R);
      Want ("out", "out short");
      Convolve_Exact (X100, X100, Big, S10, R);
      Want ("scratch", "scratch short");
      Z := Exact_Scratch_Len (3, 3);
      Assert (Z.Ok and then Z.Value = 0, "direct needs no scratch");
      Z := Exact_Scratch_Len (0, 3);
      Assert (not Z.Ok and then Image (Z.Failure.Name) = "x", "len x");
      Z := Exact_Scratch_Len (3, 0);
      Assert (not Z.Ok and then Image (Z.Failure.Name) = "k", "len k");
      Z := Exact_Scratch_Len (100, 100);
      Assert (Z.Ok and then Z.Value = 2 * 256 + 5 * 199, "len fft");
      Z := Exact_Scratch_Len (2**23, 2**23);
      Assert (not Z.Ok and then Z.Failure.Kind = No_Value, "len too large");
      Z := Exact_Scratch_Len (Size'Last, 40);
      Assert (not Z.Ok and then Z.Failure.Kind = No_Value, "len overflow");
   end Test_Exact_Inputs;

   --  The L-curve tests, for one float type. The data are the formula
   --  data of tests/lcurve.rs.
   generic
      type Real is digits <>;
      Name : String;
   procedure Lcurve_Cases;

   procedure Lcurve_Cases is
      package RT is new Ricemath_Conv.Real_Types (Real);
      package LC is new Ricemath_Conv.Lcurve (RT);
      package W is new Ricemath_Conv.Wiener (RT);
      package Ops is new Ricemath_Conv.Float_Ops (Real);

      use type RT.Real_Array;

      N : constant := 64;

      type LArray is array (0 .. N - 1) of Long_Float;

      Kernel_Len : constant := 5;

      function Kernel return LArray is
         K   : LArray := [others => 0.0];
         Sum : Long_Float := 0.0;
         D   : Long_Float;
      begin
         for I in 0 .. Kernel_Len - 1 loop
            D := Long_Float (I) - 2.0;
            K (I) := LF.Exp (-D * D / 2.0);
            Sum := Sum + K (I);
         end loop;
         for I in 0 .. Kernel_Len - 1 loop
            K (I) := K (I) / Sum;
         end loop;
         return K;
      end Kernel;

      function Blurred return LArray is
         K : constant LArray := Kernel;
         X : LArray;
         Y : LArray := [others => 0.0];
      begin
         for I in 0 .. N - 1 loop
            X (I) :=
              (if I in 20 .. 29 then 1.0 else 0.0)
              + 0.5 * LF.Sin (0.2 * Long_Float (I));
         end loop;
         for T in 0 .. N - 1 loop
            for J in 0 .. Kernel_Len - 1 loop
               Y (T) := Y (T) + K (J) * X ((T + N - J) mod N);
            end loop;
            Y (T) :=
              Y (T) + 0.02 * LF.Sin (2.9 * Long_Float (T) * Long_Float (T));
         end loop;
         return Y;
      end Blurred;

      function To_Real (A : LArray; Len : Natural) return RT.Real_Array is
         R : RT.Real_Array (0 .. Len - 1);
      begin
         for I in R'Range loop
            R (I) := Real (A (I));
         end loop;
         return R;
      end To_Real;

      --  |DFT|^2 of a real sequence by the definition.
      type Powers is array (0 .. N - 1) of Long_Float;

      function Power (V : LArray; Len : Natural) return Powers is
         P   : Powers;
         Re  : Long_Float;
         Im  : Long_Float;
         Ang : Long_Float;
      begin
         for F in 0 .. N - 1 loop
            Re := 0.0;
            Im := 0.0;
            for T in 0 .. Len - 1 loop
               Ang :=
                 -2.0
                 * Ada.Numerics.Pi
                 * Long_Float (F * T mod N)
                 / Long_Float (N);
               Re := Re + V (T) * LF.Cos (Ang);
               Im := Im + V (T) * LF.Sin (Ang);
            end loop;
            P (F) := Re * Re + Im * Im;
         end loop;
         return P;
      end Power;

      --  Curvature at t = ln lambda by the closed-form derivatives.
      function Kappa (W, S : Powers; T : Long_Float) return Long_Float is
         Lam : constant Long_Float := LF.Exp (T);
         P   : Long_Float := 0.0;
         P1  : Long_Float := 0.0;
         P2  : Long_Float := 0.0;
         Q   : Long_Float := 0.0;
         Q1  : Long_Float := 0.0;
         Q2  : Long_Float := 0.0;
         U   : Long_Float;
         V   : Long_Float;
      begin
         for F in 0 .. N - 1 loop
            U := Lam / (S (F) + Lam);
            V := 1.0 - U;
            P := P + W (F) * U * U;
            P1 := P1 + W (F) * 2.0 * U * U * V;
            P2 := P2 + W (F) * (4.0 * U - 6.0 * U * U) * U * V;
            if S (F) > 0.0 then
               Q := Q + W (F) * V * V / S (F);
               Q1 := Q1 + W (F) / S (F) * (-2.0 * U * V * V);
               Q2 :=
                 Q2
                 + W (F)
                   / S (F)
                   * (-2.0)
                   * (U * V * V * V - 2.0 * U * U * V * V);
            end if;
         end loop;
         declare
            R1 : constant Long_Float := P1 / (2.0 * P);
            R2 : constant Long_Float := (P2 * P - P1 * P1) / (2.0 * P * P);
            E1 : constant Long_Float := Q1 / (2.0 * Q);
            E2 : constant Long_Float := (Q2 * Q - Q1 * Q1) / (2.0 * Q * Q);
         begin
            return (R1 * E2 - R2 * E1) / LF."**" (R1 * R1 + E1 * E1, 1.5);
         end;
      end Kappa;

      function Reference_Corner (Y, K : LArray) return Long_Float is
         Wp   : constant Powers := Power (Y, N);
         Sp   : constant Powers := Power (K, Kernel_Len);
         Smax : Long_Float := 0.0;
         Best : Long_Float := -Long_Float'Last;
         At_T : Long_Float := 0.0;
         T    : Long_Float;
         C    : Long_Float;
      begin
         for S of Sp loop
            Smax := Long_Float'Max (Smax, S);
         end loop;
         for I in 0 .. 3999 loop
            T :=
              LF.Log (Smax)
              + (-12.0 + 12.0 * Long_Float (I) / 4000.0) * LF.Log (10.0);
            C := Kappa (Wp, Sp, T);
            if C > Best then
               Best := C;
               At_T := LF.Exp (T);
            end if;
         end loop;
         return At_T;
      end Reference_Corner;

      Y_L : constant LArray := Blurred;
      K_L : constant LArray := Kernel;
      Y   : constant RT.Real_Array := To_Real (Y_L, N);
      K   : constant RT.Real_Array := To_Real (K_L, Kernel_Len);

      function Scratch return RT.Complex_Array
      is ([0 .. Natural (Wiener_Scratch_Len (N).Value) - 1 => RT.Zero]);

      --  Given blurred data, when the strength is chosen, then it is near
      --  the closed-form corner and the output is the Wiener output.
      procedure Corner_Agrees is
         O, Same : RT.Real_Array (0 .. N - 1) := [others => 0.0];
         S       : RT.Complex_Array := Scratch;
         R       : RT.Value_Result;
         Sr      : Size_Result;
         Want    : constant Long_Float := Reference_Corner (Y_L, K_L);
      begin
         LC.Tikhonov_Lcurve (Y, K, O, S, R);
         Assert (R.Ok, Name & " lcurve ok");
         Assert
           (abs (LF.Log (Long_Float (R.Value) / Want)) < 0.3,
            Name & " corner" & Long_Float (R.Value)'Image & Want'Image);
         W.Wiener_Deconvolve (Y, K, 1.0 / R.Value, Same, S, Sr);
         Assert (Sr.Ok and then O = Same, Name & " equals wiener");
      end Corner_Agrees;

      procedure Want_Name (R : RT.Value_Result; Wanted : String) is
      begin
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then Image (R.Failure.Name) = Wanted,
            Name & " error " & Wanted);
      end Want_Name;

      --  When there is no corner or an input is wrong, then the error
      --  names the input.
      procedure No_Corner is
         O : RT.Real_Array (0 .. N - 1) := [others => 0.0];
         S : RT.Complex_Array := Scratch;
         R : RT.Value_Result;
      begin
         LC.Tikhonov_Lcurve ([0 .. N - 1 => 0.0], K, O, S, R);
         Want_Name (R, "y");
         LC.Tikhonov_Lcurve (Y, [0.0], O, S, R);
         Want_Name (R, "y");
         LC.Tikhonov_Lcurve (Y (0 .. 2), K, O, S, R);
         Want_Name (R, "y");
         LC.Tikhonov_Lcurve (Y, [0 .. N => 1.0], O, S, R);
         Want_Name (R, "k");
         LC.Tikhonov_Lcurve (Y, K, O, S (0 .. 5), R);
         Want_Name (R, "scratch");
         LC.Tikhonov_Lcurve (Y, K, O (0 .. 5), S, R);
         Want_Name (R, "out");
      end No_Corner;

      --  Given an uncertainty for each sample, then the value part equals
      --  the plain function and the uncertainty is that of the linear map.
      procedure Uncertainty is
         S      : RT.Complex_Array := Scratch;
         Plain  : RT.Real_Array (0 .. N - 1) := [others => 0.0];
         O      : RT.Real_Array (0 .. N - 1) := [others => 0.0];
         Sd_Out : RT.Real_Array (0 .. N - 1) := [others => 0.0];
         Work   : RT.Real_Array (0 .. 2 * N - 1) := [others => 0.0];
         Sd     : RT.Real_Array (0 .. N - 1);
         R      : RT.Value_Result;
         R2     : RT.Value_Result;
         Sr     : Size_Result;
         Var    : array (0 .. N - 1) of Long_Float := [others => 0.0];
         Col    : RT.Real_Array (0 .. N - 1);
         E      : RT.Real_Array (0 .. N - 1);
         Tol    : constant Long_Float :=
           (if Real'Digits > 8 then 1.0e-9 else 1.0e-3);
      begin
         for I in Sd'Range loop
            Sd (I) := Real (0.01 + 0.001 * Long_Float (I));
         end loop;
         LC.Tikhonov_Lcurve (Y, K, Plain, S, R);
         LC.Tikhonov_Lcurve_U (Y, K, Sd, O, Sd_Out, Work, S, R2);
         Assert
           (R.Ok and then R2.Ok and then R.Value = R2.Value, Name & " lambda");
         Assert (O = Plain, Name & " value part");
         for J in 0 .. N - 1 loop
            E := [others => 0.0];
            E (J) := 1.0;
            W.Wiener_Deconvolve (E, K, 1.0 / R.Value, Col, S, Sr);
            for I in 0 .. N - 1 loop
               Var (I) :=
                 Var (I)
                 + Long_Float ((Col (I) * Sd (J)) * (Col (I) * Sd (J)));
            end loop;
         end loop;
         for I in 0 .. N - 1 loop
            Assert
              (abs (Long_Float (Sd_Out (I)) - LF.Sqrt (Var (I)))
               <= Tol * (1.0 + abs (Long_Float (Sd_Out (I)))),
               Name & " std" & I'Image);
         end loop;
         LC.Tikhonov_Lcurve_U (Y, K, [0.0], O, Sd_Out, Work, S, R2);
         Assert
           (R2.Ok and then (for all V of Sd_Out => V = 0.0),
            Name & " zero sd");
         LC.Tikhonov_Lcurve_U (Y, K, [-1.0], O, Sd_Out, Work, S, R2);
         Want_Name (R2, "std_dev");
         LC.Tikhonov_Lcurve_U (Y, K, [Ops.NaN], O, Sd_Out, Work, S, R2);
         Want_Name (R2, "std_dev");
         LC.Tikhonov_Lcurve_U (Y, K, [0.1, 0.1, 0.1], O, Sd_Out, Work, S, R2);
         Want_Name (R2, "std_dev");
         LC.Tikhonov_Lcurve_U (Y, K, Sd, O, Sd_Out, Work (0 .. 5), S, R2);
         Want_Name (R2, "work");
         LC.Tikhonov_Lcurve_U (Y, K, Sd, O, Sd_Out (0 .. 5), Work, S, R2);
         Want_Name (R2, "out_std");
      end Uncertainty;

      --  A complex signal with a zero imaginary part gives the strength
      --  of the real one.
      procedure Complex_Form is
         Yc : RT.Complex_Array (0 .. N - 1);
         Kc : RT.Complex_Array (K'Range);
         Oc : RT.Complex_Array (0 .. N - 1) := [others => RT.Zero];
         O  : RT.Real_Array (0 .. N - 1) := [others => 0.0];
         S  : RT.Complex_Array := Scratch;
         R  : RT.Value_Result;
         Rc : RT.Value_Result;
      begin
         for I in Yc'Range loop
            Yc (I) := (Re => Y (I), Im => 0.0);
         end loop;
         for I in Kc'Range loop
            Kc (I) := (Re => K (I), Im => 0.0);
         end loop;
         LC.Tikhonov_Lcurve (Y, K, O, S, R);
         LC.Tikhonov_Lcurve (Yc, Kc, Oc, S, Rc);
         Assert
           (R.Ok and then Rc.Ok and then R.Value = Rc.Value,
            Name & " complex");
      end Complex_Form;

   begin
      Corner_Agrees;
      No_Corner;
      Uncertainty;
      Complex_Form;
   end Lcurve_Cases;

   procedure Cases_64 is new Lcurve_Cases (Long_Float, "f64");

   procedure Cases_32 is new Lcurve_Cases (Float, "f32");

   procedure Test_Lcurve_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Cases_64;
   end Test_Lcurve_F64;

   procedure Test_Lcurve_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Cases_32;
   end Test_Lcurve_F32;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Exact_Random'Access, "exact equals direct sum");
      Register_Routine (T, Test_Exact_Edges'Access, "exact edges");
      Register_Routine (T, Test_Exact_Overflow'Access, "exact i128 bound");
      Register_Routine (T, Test_Exact_Inputs'Access, "exact input rules");
      Register_Routine (T, Test_Lcurve_F64'Access, "lcurve f64");
      Register_Routine (T, Test_Lcurve_F32'Access, "lcurve f32");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 8: exact and lcurve");
   end Name;

end Part8_Tests;
