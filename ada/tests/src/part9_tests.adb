with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Conv.Float_Ops;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Uncertainty;
with Ricemath_Conv.Volume;
with Ricemath_Conv.Wiener;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Fftconv;

--  Part 9 tests: ports of tests/uncertainty.rs and tests/volume.rs, for
--  f64 and f32. The fixture files hold no row of the functions of
--  src/uncertainty.rs or src/volume.rs, so there is no fixture replay for
--  them. The Monte Carlo part of the Rust Wiener test is not ported: the
--  exact column check covers the same formula. Each f32 run uses inputs
--  that are rounded to f32 and a stated relative bound.

package body Part9_Tests is

   use AUnit.Assertions;
   use Ricemath_Conv;
   use Ricemath_Conv.Modes;

   package LF renames Ada.Numerics.Long_Elementary_Functions;

   type LV is array (Natural range <>) of Long_Float;

   --  Test numbers made by a formula.
   function Signal (N : Natural; A : Long_Float) return LV is
      V : LV (0 .. N - 1);
   begin
      for I in V'Range loop
         declare
            T : constant Long_Float := Long_Float (I);
         begin
            V (I) := LF.Sin (A * T) + 0.3 * LF.Cos (1.7 * A * T) + 0.1;
         end;
      end loop;
      return V;
   end Signal;

   --  The tests of src/uncertainty.rs for one float type. Tol_D is the
   --  relative bound of the direct sums, Tol_F that of the FFT forms.
   generic
      type Real is digits <>;
      Tol_D, Tol_F : Long_Float;
   procedure Uncertainty_Cases;

   procedure Uncertainty_Cases is
      package RT is new Ricemath_Conv.Real_Types (Real);
      package U is new Ricemath_Conv.Uncertainty (RT);
      package Ops is new Ricemath_Conv.Float_Ops (Real);
      package W is new Ricemath_Conv.Wiener (RT);
      package D is new Ricemath_Conv.Direct_Sums (RT);
      package F is new Ricemath_Conv.Fftconv (RT);

      use RT;

      function To_R (V : LV) return Real_Array is
         R : Real_Array (V'Range);
      begin
         for I in V'Range loop
            R (I) := Real (V (I));
         end loop;
         return R;
      end To_R;

      --  The value as the f32 or f64 number that the tests use.
      function Back (V : Real_Array) return LV is
         R : LV (V'Range);
      begin
         for I in V'Range loop
            R (I) := Long_Float (V (I));
         end loop;
         return R;
      end Back;

      procedure Close (A : Real_Array; B : LV; Tol : Long_Float; What : String)
      is
      begin
         Assert (A'Length = B'Length, What & ": length");
         for I in 0 .. A'Length - 1 loop
            Assert
              (abs (Long_Float (A (A'First + I)) - B (B'First + I))
               <= Tol * (1.0 + abs B (B'First + I)),
               What & ": value" & Integer'Image (I));
         end loop;
      end Close;

      --  The definition: variance of the full convolution (or of the
      --  full correlation, with the reversed kernel).
      function Full_Sqrt (X, K, Sx, Sk : LV) return LV is
         V : LV (0 .. X'Length + K'Length - 2) := [others => 0.0];
      begin
         for I in 0 .. X'Length - 1 loop
            for J in 0 .. K'Length - 1 loop
               V (I + J) :=
                 V (I + J)
                 + Sx (I) * Sx (I) * K (J) * K (J)
                 + X (I) * X (I) * Sk (J) * Sk (J)
                 + Sx (I) * Sx (I) * Sk (J) * Sk (J);
            end loop;
         end loop;
         for E of V loop
            E := LF.Sqrt (E);
         end loop;
         return V;
      end Full_Sqrt;

      Nx : constant := 37;
      Nk : constant := 6;

      function Sx_Of return LV is
         V : LV (0 .. Nx - 1);
      begin
         for I in V'Range loop
            V (I) := Long_Float (Real (0.05 + 0.01 * Long_Float (I mod 5)));
         end loop;
         return V;
      end Sx_Of;

      function Sk_Of return LV is
         V : LV (0 .. Nk - 1);
      begin
         for I in V'Range loop
            V (I) := Long_Float (Real (0.02 * Long_Float (I)));
         end loop;
         return V;
      end Sk_Of;

      Sxl : constant LV := Sx_Of;
      Skl : constant LV := Sk_Of;
      Xr  : constant Real_Array := To_R (Signal (Nx, 0.31));
      Kr  : constant Real_Array := To_R (Signal (Nk, 0.9));
      Sxr : constant Real_Array := To_R (Sxl);
      Skr : constant Real_Array := To_R (Skl);
      Xl  : constant LV := Back (Xr);
      Kl  : constant LV := Back (Kr);

      function Same_Bits (A, B : Real_Array) return Boolean is
      begin
         for I in 0 .. A'Length - 1 loop
            if A (A'First + I) /= B (B'First + I) then
               return False;
            end if;
         end loop;
         return A'Length = B'Length;
      end Same_Bits;

      function Name_Of (R : Size_Result) return String
      is (if not R.Ok and then R.Failure.Kind = Invalid_Input
          then Image (R.Failure.Name)
          else "none");

      procedure Forms_Agree is
         N                             : constant Natural := Nx + Nk - 1;
         Want                          : constant LV :=
           Full_Sqrt (Xl, Kl, Sxl, Skl);
         Work                          :
           Real_Array (0 .. 2 * Nx + 2 * Nk + N - 1);
         Sc                            :
           Complex_Array (0 .. Natural (Fft_Scratch_Len (Nx, Nk).Value) - 1);
         Sc2                           :
           Complex_Array (0 .. Natural (Oa_Scratch_Len (Nx, Nk).Value) - 1);
         O1, S1, O2, S2, O3, S3, Plain : Real_Array (0 .. N - 1) :=
           [others => 0.0];
         R                             : Size_Result;
      begin
         Assert
           (U.U_Work_Len (Nx, Nk, Full).Value = Size (Work'Length),
            "u_work_len");
         U.Convolve_U (Xr, Kr, Sxr, Skr, Full, O1, S1, Work, R);
         Assert (R.Ok and then R.Value = Size (N), "convolve_u ok");
         U.Fftconvolve_U (Xr, Kr, Sxr, Skr, Full, O2, S2, Work, Sc, R);
         Assert (R.Ok, "fftconvolve_u ok");
         U.Oaconvolve_U (Xr, Kr, Sxr, Skr, Full, O3, S3, Work, Sc2, R);
         Assert (R.Ok, "oaconvolve_u ok");
         Close (S1, Want, Tol_D, "direct std");
         Close (S2, Want, Tol_F, "fft std");
         Close (S3, Want, Tol_F, "oa std");
         D.Convolve (Xr, Kr, Full, Plain, R);
         Assert (Same_Bits (Plain, O1), "direct value bits");
         F.Fftconvolve (Xr, Kr, Full, Plain, Sc, R);
         Assert (Same_Bits (Plain, O2), "fft value bits");
      end Forms_Agree;

      procedure Modes_And_Correlation is
         Sc  :
           Complex_Array (0 .. Natural (Fft_Scratch_Len (Nx, Nk).Value) - 1);
         Sc2 :
           Complex_Array (0 .. Natural (Oa_Scratch_Len (Nx, Nk).Value) - 1);
         R   : Size_Result;
      begin
         for M in Mode loop
            declare
               N             : constant Natural :=
                 Natural (Output_Len (Nx, Nk, M).Value);
               Work          :
                 Real_Array
                   (0 .. Natural (U.U_Work_Len (Nx, Nk, M).Value) - 1);
               O, S1, S2, S3 : Real_Array (0 .. N - 1) := [others => 0.0];
            begin
               U.Correlate_U (Xr, Kr, Sxr, Skr, M, O, S1, Work, R);
               Assert (R.Ok, "correlate_u ok");
               U.Fftcorrelate_U (Xr, Kr, Sxr, Skr, M, O, S2, Work, Sc, R);
               Assert (R.Ok, "fftcorrelate_u ok");
               Close (S2, Back (S1), Tol_F, "fft correlate");
               U.Oacorrelate_U (Xr, Kr, Sxr, Skr, M, O, S3, Work, Sc2, R);
               Assert (R.Ok, "oacorrelate_u ok");
               Close (S3, Back (S1), Tol_F, "oa correlate");
            end;
         end loop;
         --  Full correlation = full convolution with the reversed kernel.
         declare
            Rk, Rsk : LV (0 .. Nk - 1);
            N       : constant Natural := Nx + Nk - 1;
            Work    : Real_Array (0 .. 2 * Nx + 2 * Nk + N - 1);
            O, S    : Real_Array (0 .. N - 1) := [others => 0.0];
         begin
            for I in 0 .. Nk - 1 loop
               Rk (I) := Kl (Nk - 1 - I);
               Rsk (I) := Skl (Nk - 1 - I);
            end loop;
            U.Correlate_U (Xr, Kr, Sxr, Skr, Full, O, S, Work, R);
            Close (S, Full_Sqrt (Xl, Rk, Sxl, Rsk), Tol_D, "full correlate");
         end;
      end Modes_And_Correlation;

      procedure Circular_Case is
         N    : constant := 16;
         Xc   : constant Real_Array := To_R (Signal (N, 0.4));
         Kc   : constant Real_Array := To_R (Signal (3, 0.8));
         Xcl  : constant LV := Back (Xc);
         Kcl  : constant LV := Back (Kc);
         Sx   : constant Real_Array := [Real (0.1)];
         Sk   : constant Real_Array := [Real (0.05), Real (0.0), Real (0.02)];
         Want : LV (0 .. N - 1) := [others => 0.0];
         Work : Real_Array (0 .. 3 * N + 6 - 1);
         O, S : Real_Array (0 .. N - 1) := [others => 1.0];
         R    : Size_Result;
         Sx_L : constant Long_Float := Long_Float (Sx (0));
         Sk_L : constant LV := Back (Sk);
      begin
         for M in 0 .. N - 1 loop
            for I in 0 .. N - 1 loop
               declare
                  J : constant Natural := (M + N - I) mod N;
               begin
                  if J < 3 then
                     Want (M) :=
                       Want (M)
                       + Sx_L * Sx_L * Kcl (J) * Kcl (J)
                       + Xcl (I) * Xcl (I) * Sk_L (J) * Sk_L (J)
                       + Sx_L * Sx_L * Sk_L (J) * Sk_L (J);
                  end if;
               end;
            end loop;
            Want (M) := LF.Sqrt (Want (M));
         end loop;
         U.Circular_Convolve_U (Xc, Kc, Sx, Sk, O, S, Work, R);
         Assert (R.Ok and then R.Value = N, "circular_convolve_u ok");
         Close (S, Want, Tol_D, "circular std");
         U.Circular_Convolve_U (Xc, Kc, [0.0], [0.0], O, S, Work, R);
         Assert (R.Ok, "circular zero ok");
         for V of S loop
            Assert (V = 0.0, "zero std_dev gives zero");
         end loop;
         U.Circular_Correlate_U (Xc, Kc, [0.0], [0.0], O, S, Work, R);
         Assert (R.Ok, "circular_correlate_u ok");
         for V of S loop
            Assert (V = 0.0, "zero std_dev gives zero (correlate)");
         end loop;
      end Circular_Case;

      procedure Bad_Std_Dev is
         Work : Real_Array (0 .. 199);
         O, S : Real_Array (0 .. 49) := [others => 0.0];
         R    : Size_Result;
         Nan  : constant Real := Ops.NaN;

         function Call (A, B : Real_Array) return String is
         begin
            U.Convolve_U (Xr, Kr, A, B, Full, O, S, Work, R);
            return Name_Of (R);
         end Call;
      begin
         Assert (Call ([-1.0], Skr) = "std_dev", "negative");
         Assert (Call ([Nan], Skr) = "std_dev", "nan");
         Assert (Call ([Ops.Infinity], Skr) = "std_dev", "inf");
         Assert (Call (Sxr (0 .. 4), Skr) = "std_dev", "count");
         Assert (Call (Sxr, [1.0, 2.0]) = "std_dev_k", "k count");
         Assert (Call (Sxr, [-0.5]) = "std_dev_k", "k negative");
         U.Convolve_U (Xr, Kr, Sxr, Skr, Full, O, S, Work (0 .. 9), R);
         Assert (Name_Of (R) = "work", "work short");
         U.Convolve_U (Xr, Kr, Sxr, Skr, Full, O, S (0 .. 3), Work, R);
         Assert (Name_Of (R) = "out_std", "out_std short");
      end Bad_Std_Dev;

      procedure Wiener_Case is
         N                       : constant := 16;
         Y                       : constant Real_Array :=
           To_R (Signal (N, 0.5));
         Yl                      : constant LV := Back (Y);
         K                       : constant Real_Array := [1.0, 0.5, 0.25];
         Snr                     : constant Real := 50.0;
         Sy                      : Real_Array (0 .. N - 1);
         Sc                      :
           Complex_Array (0 .. Natural (Wiener_Scratch_Len (N).Value) - 1);
         Work                    : Real_Array (0 .. 2 * N - 1);
         O, S, S2, Plain, E, Col : Real_Array (0 .. N - 1) := [others => 0.0];
         Var                     : LV (0 .. N - 1) := [others => 0.0];
         Nsr                     : constant Real_Array (0 .. N - 1) :=
           [others => 1.0 / Snr];
         R                       : Size_Result;
         Tr                      : Value_Result;
         pragma Unreferenced (Yl);
      begin
         for I in 0 .. N - 1 loop
            Sy (I) := Real (0.05 + 0.02 * Long_Float (I mod 3));
         end loop;
         U.Wiener_Deconvolve_U (Y, K, Snr, Sy, O, S, Work, Sc, R);
         Assert (R.Ok and then R.Value = N, "wiener_u ok");
         W.Wiener_Deconvolve (Y, K, Snr, Plain, Sc, R);
         Assert (Same_Bits (Plain, O), "wiener value bits");
         for J in 0 .. N - 1 loop
            E := [others => 0.0];
            E (J) := 1.0;
            W.Wiener_Deconvolve (E, K, Snr, Col, Sc, R);
            for M in 0 .. N - 1 loop
               Var (M) :=
                 Var (M) + (Long_Float (Col (M)) * Long_Float (Sy (J)))**2;
            end loop;
         end loop;
         for M in Var'Range loop
            Var (M) := LF.Sqrt (Var (M));
         end loop;
         Close (S, Var, Tol_F, "wiener columns");
         U.Wiener_Deconvolve_Nsr_U (Y, K, Nsr, Sy, O, S2, Work, Sc, R);
         Assert (R.Ok, "nsr_u ok");
         Close (S2, Back (S), Tol_F, "nsr equals snr");
         U.Wiener_Deconvolve_U (Y, K, Snr, [-1.0], O, S, Work, Sc, R);
         Assert (Name_Of (R) = "std_dev", "wiener bad std_dev");
         U.Wiener_Deconvolve_U (Y, K, Snr, Sy, O, S, Work (0 .. 5), Sc, R);
         Assert (Name_Of (R) = "work", "wiener work short");
         W.Tikhonov_Gcv (Y, K, 0.01, Sc, Tr);
         Assert (Tr.Ok, "gcv ok");
      end Wiener_Case;

      procedure Tikhonov_Case is
         N      : constant := 16;
         Y      : constant Real_Array := To_R (Signal (N, 0.5));
         K      : constant Real_Array := [1.0, 0.5, 0.25];
         Sy     : constant Real_Array (0 .. N - 1) := [others => 0.03];
         Lambda : constant Real := 0.01;
         Sc     :
           Complex_Array (0 .. Natural (Wiener_Scratch_Len (N).Value) - 1);
         Work   : Real_Array (0 .. 2 * N - 1);
         G      : U.Gcv_Result;
         V      : Value_Result;
         Var    : Long_Float := 0.0;
         H      : constant Real := 1.0E-5;
      begin
         U.Tikhonov_Gcv_U (Y, K, Sy, Lambda, Work, Sc, G);
         Assert (G.Ok, "gcv_u ok");
         W.Tikhonov_Gcv (Y, K, Lambda, Sc, V);
         Assert (V.Ok and then V.Value = G.Score, "score bits");
         Assert (G.Std > 0.0, "std positive");
         if Real'Digits >= 15 then
            for I in 0 .. N - 1 loop
               declare
                  P  : Real_Array := Y;
                  M  : Real_Array := Y;
                  Vp : Value_Result;
                  Vm : Value_Result;
                  Gr : Long_Float;
               begin
                  P (I) := P (I) + H;
                  M (I) := M (I) - H;
                  W.Tikhonov_Gcv (P, K, Lambda, Sc, Vp);
                  W.Tikhonov_Gcv (M, K, Lambda, Sc, Vm);
                  Gr :=
                    Long_Float (Vp.Value - Vm.Value) / (2.0 * Long_Float (H));
                  Var := Var + (Gr * Long_Float (Sy (I)))**2;
               end;
            end loop;
            Assert
              (abs (Long_Float (G.Std) - LF.Sqrt (Var))
               <= 1.0E-6 * LF.Sqrt (Var),
               "std equals finite differences");
         end if;
         U.Tikhonov_Gcv_U (Y, K, [-1.0], Lambda, Work, Sc, G);
         Assert
           (not G.Ok and then Image (G.Failure.Name) = "std_dev",
            "gcv bad std_dev");
         U.Tikhonov_Gcv_U (Y, K, Sy, Lambda, Work (0 .. 3), Sc, G);
         Assert
           (not G.Ok and then Image (G.Failure.Name) = "work",
            "gcv work short");
      end Tikhonov_Case;
   begin
      Forms_Agree;
      Modes_And_Correlation;
      Circular_Case;
      Bad_Std_Dev;
      Wiener_Case;
      Tikhonov_Case;
   end Uncertainty_Cases;

   --  The tests of src/volume.rs for one float type.
   generic
      type Real is digits <>;
      Tol : Long_Float;
   procedure Volume_Cases;

   procedure Volume_Cases is
      package RT is new Ricemath_Conv.Real_Types (Real);
      package V is new Ricemath_Conv.Volume (RT);
      package Ops is new Ricemath_Conv.Float_Ops (Real);

      use RT;

      type Dim is array (1 .. 3) of Natural;

      function Sh (D : Dim) return V.Shape
      is [Size (D (1)), Size (D (2)), Size (D (3))];

      function Prod (D : Dim) return Natural
      is (D (1) * D (2) * D (3));

      function At_Of (I, J, L : Natural; S : Dim) return Natural
      is ((I * S (2) + J) * S (3) + L);

      function Start (M : Mode; Nk : Natural) return Natural
      is (case M is
            when Full  => 0,
            when Same  => (Nk - 1) / 2,
            when Valid => Nk - 1);

      function Olen (M : Mode; N, Nk : Natural) return Natural
      is (case M is
            when Full  => N + Nk - 1,
            when Same  => N,
            when Valid => N - Nk + 1);

      function To_R (L : LV) return Real_Array is
         R : Real_Array (L'Range);
      begin
         for I in L'Range loop
            R (I) := Real (L (I));
         end loop;
         return R;
      end To_R;

      function Back (A : Real_Array) return LV is
         R : LV (A'Range);
      begin
         for I in A'Range loop
            R (I) := Long_Float (A (I));
         end loop;
         return R;
      end Back;

      --  The definition: the full convolution by sums over all pairs,
      --  then the window of the mode. With Var the terms are variances.
      function Definition
        (X, K, Sx, Sk : LV; S, Ks : Dim; M : Mode; Var : Boolean) return LV
      is
         Full_D : constant Dim :=
           [S (1) + Ks (1) - 1, S (2) + Ks (2) - 1, S (3) + Ks (3) - 1];
         F      : LV (0 .. Prod (Full_D) - 1) := [others => 0.0];
         O      : constant Dim :=
           [Olen (M, S (1), Ks (1)),
            Olen (M, S (2), Ks (2)),
            Olen (M, S (3), Ks (3))];
         Res    : LV (0 .. Prod (O) - 1);
         P      : Natural := 0;
      begin
         for I in 0 .. S (1) - 1 loop
            for J in 0 .. S (2) - 1 loop
               for L in 0 .. S (3) - 1 loop
                  for A in 0 .. Ks (1) - 1 loop
                     for B in 0 .. Ks (2) - 1 loop
                        for C in 0 .. Ks (3) - 1 loop
                           declare
                              Xi : constant Natural := At_Of (I, J, L, S);
                              Ki : constant Natural := At_Of (A, B, C, Ks);
                              T  : constant Natural :=
                                At_Of (I + A, J + B, L + C, Full_D);
                           begin
                              if Var then
                                 F (T) :=
                                   F (T)
                                   + Sx (Xi) * Sx (Xi) * K (Ki) * K (Ki)
                                   + X (Xi) * X (Xi) * Sk (Ki) * Sk (Ki)
                                   + Sx (Xi) * Sx (Xi) * Sk (Ki) * Sk (Ki);
                              else
                                 F (T) := F (T) + K (Ki) * X (Xi);
                              end if;
                           end;
                        end loop;
                     end loop;
                  end loop;
               end loop;
            end loop;
         end loop;
         for I in 0 .. O (1) - 1 loop
            for J in 0 .. O (2) - 1 loop
               for L in 0 .. O (3) - 1 loop
                  Res (P) :=
                    F
                      (At_Of
                         (I + Start (M, Ks (1)),
                          J + Start (M, Ks (2)),
                          L + Start (M, Ks (3)),
                          Full_D));
                  P := P + 1;
               end loop;
            end loop;
         end loop;
         return Res;
      end Definition;

      type Case_Dims is record
         S, K : Dim;
      end record;

      type Case_List is array (1 .. 3) of Case_Dims;

      Cases : constant Case_List :=
        [(S => [4, 5, 6], K => [2, 3, 2]),
         (S => [3, 1, 7], K => [3, 1, 4]),
         (S => [5, 4, 3], K => [1, 4, 3])];

      procedure Close (A : Real_Array; B : LV; T : Long_Float; What : String)
      is
      begin
         Assert (A'Length = B'Length, What & ": length");
         for I in 0 .. A'Length - 1 loop
            Assert
              (abs (Long_Float (A (A'First + I)) - B (B'First + I))
               <= T * (1.0 + abs B (B'First + I)),
               What & ": value");
         end loop;
      end Close;

      function Name_Of (R : Size_Result) return String
      is (if not R.Ok and then R.Failure.Kind = Invalid_Input
          then Image (R.Failure.Name)
          else "none");

      procedure Linear is
      begin
         for C of Cases loop
            declare
               Xr : constant Real_Array := To_R (Signal (Prod (C.S), 0.37));
               Kr : constant Real_Array := To_R (Signal (Prod (C.K), 0.91));
            begin
               for M in Mode loop
                  declare
                     Want  : constant LV :=
                       Definition
                         (Back (Xr), Back (Kr), [], [], C.S, C.K, M, False);
                     L     : constant Size_Result :=
                       V.Output_Len_3d (Sh (C.S), Sh (C.K), M);
                     Out_A : Real_Array (0 .. Want'Length - 1);
                     R     : Size_Result;
                  begin
                     Assert
                       (L.Ok and then L.Value = Size (Want'Length), "len");
                     V.Convolve_3d (Xr, Sh (C.S), Kr, Sh (C.K), M, Out_A, R);
                     Assert (R.Ok and then R.Value = L.Value, "ok");
                     Close (Out_A, Want, Tol, "linear");
                  end;
               end loop;
            end;
         end loop;
      end Linear;

      procedure Circular is
         S  : constant Dim := [3, 4, 5];
         Ks : constant Dim := [2, 4, 3];
         X  : constant Real_Array := To_R (Signal (60, 0.4));
         K  : constant Real_Array := To_R (Signal (24, 0.8));
         Xl : constant LV := Back (X);
         Kl : constant LV := Back (K);
         O  : Real_Array (0 .. 59);
         R  : Size_Result;
      begin
         V.Circular_Convolve_3d (X, Sh (S), K, Sh (Ks), O, R);
         Assert (R.Ok and then R.Value = 60, "circular ok");
         for T in 0 .. 2 loop
            for U in 0 .. 3 loop
               for W in 0 .. 4 loop
                  declare
                     Sum : Long_Float := 0.0;
                  begin
                     for A in 0 .. 1 loop
                        for B in 0 .. 3 loop
                           for C in 0 .. 2 loop
                              Sum :=
                                Sum
                                + Kl (At_Of (A, B, C, Ks))
                                  * Xl
                                      (At_Of
                                         ((T + 3 - A mod 3) mod 3,
                                          (U + 4 - B mod 4) mod 4,
                                          (W + 5 - C mod 5) mod 5,
                                          S));
                           end loop;
                        end loop;
                     end loop;
                     Assert
                       (abs (Long_Float (O (At_Of (T, U, W, S))) - Sum)
                        <= Tol * (1.0 + abs Sum),
                        "circular value");
                  end;
               end loop;
            end loop;
         end loop;
      end Circular;

      procedure Errors is
         Out_A : Real_Array (0 .. 99);
         X     : constant Real_Array := [1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
         R     : Size_Result;
      begin
         V.Convolve_3d (X, [1, 2, 4], [1.0], [1, 1, 1], Full, Out_A, R);
         Assert (Name_Of (R) = "shape", "shape");
         V.Convolve_3d (X, [1, 2, 3], [1.0], [1, 1, 2], Full, Out_A, R);
         Assert (Name_Of (R) = "k_shape", "k_shape");
         V.Convolve_3d
           (X, [1, 2, 3], [1.0, 1.0, 1.0, 1.0], [1, 1, 4], Valid, Out_A, R);
         Assert (Name_Of (R) = "k", "k valid");
         V.Convolve_3d
           (X, [1, 2, 3], [1.0], [1, 1, 1], Full, Out_A (0 .. 1), R);
         Assert (Name_Of (R) = "out", "out");
         V.Circular_Convolve_3d
           (X,
            [1, 2, 3],
            [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            [2, 2, 2],
            Out_A,
            R);
         Assert (Name_Of (R) = "k_shape", "circular k_shape");
         V.Circular_Convolve_3d
           (Real_Array'(1 .. 0 => 0.0), [1, 1, 1], [1.0], [1, 1, 1], Out_A, R);
         Assert (Name_Of (R) = "x", "circular x");
         R := V.U3_Work_Len ([1, 2, 3], [1, 1, 2], Full);
         Assert (R.Ok and then R.Value = 2 * 6 + 2 * 2 + 8, "u3_work_len");
         R := V.U3_Work_Len ([1, 2, 3], [1, 1, 4], Valid);
         Assert (Name_Of (R) = "nk" or else not R.Ok, "u3_work_len error");
         R := V.Output_Len_3d ([Size'Last / 2, 3, 1], [1, 1, 1], Full);
         Assert (not R.Ok and then R.Failure.Kind = No_Value, "too large");
      end Errors;

      procedure Uncertainty is
         S   : constant Dim := [3, 4, 5];
         Ks  : constant Dim := [2, 2, 3];
         X   : constant Real_Array := To_R (Signal (60, 0.4));
         K   : constant Real_Array := To_R (Signal (12, 0.8));
         Sxl : LV := Signal (60, 1.3);
         Skl : LV := Signal (12, 2.1);
      begin
         for E of Sxl loop
            E := abs E + 0.05;
         end loop;
         for E of Skl loop
            E := abs E + 0.01;
         end loop;
         declare
            Sx : constant Real_Array := To_R (Sxl);
            Sk : constant Real_Array := To_R (Skl);
         begin
            for M in Mode loop
               declare
                  Want              : LV :=
                    Definition
                      (Back (X),
                       Back (K),
                       Back (Sx),
                       Back (Sk),
                       S,
                       Ks,
                       M,
                       True);
                  N                 : constant Natural := Want'Length;
                  Out_A, Plain, Std : Real_Array (0 .. N - 1);
                  Work              :
                    Real_Array
                      (0
                       .. Natural (V.U3_Work_Len (Sh (S), Sh (Ks), M).Value)
                          - 1);
                  R                 : Size_Result;
               begin
                  for E of Want loop
                     E := Ada.Numerics.Long_Elementary_Functions.Sqrt (E);
                  end loop;
                  V.Convolve_3d_U
                    (X, K, Sx, Sk, Sh (S), Sh (Ks), M, Out_A, Std, Work, R);
                  Assert (R.Ok and then R.Value = Size (N), "u ok");
                  V.Convolve_3d (X, Sh (S), K, Sh (Ks), M, Plain, R);
                  Assert (Plain = Out_A, "value bits");
                  Close (Std, Want, Tol, "std");
                  V.Convolve_3d_U
                    (X,
                     K,
                     [0.0],
                     [0.0],
                     Sh (S),
                     Sh (Ks),
                     M,
                     Out_A,
                     Std,
                     Work,
                     R);
                  Assert (R.Ok, "zero ok");
                  for E of Std loop
                     Assert (E = 0.0, "zero std_dev gives zero");
                  end loop;
               end;
            end loop;
         end;
      end Uncertainty;

      procedure Bad_Std_Dev is
         X    : constant Real_Array := [1.0, 2.0, 3.0];
         K    : constant Real_Array := [1.0, 1.0];
         O, S : Real_Array (0 .. 3) := [others => 0.0];
         Work : Real_Array (0 .. 19);
         R    : Size_Result;
         Nan  : constant Real := Ops.NaN;

         procedure Try (Sd : Real_Array; Sdk : Real_Array; Want : String) is
         begin
            V.Convolve_3d_U
              (X, K, Sd, Sdk, [1, 1, 3], [1, 1, 2], Full, O, S, Work, R);
            Assert (Name_Of (R) = Want, "bad std " & Want);
         end Try;
      begin
         Try ([-1.0], [0.0], "std_dev");
         Try ([Nan], [0.0], "std_dev");
         Try ([Ops.Infinity], [0.0], "std_dev");
         Try ([0.1, 0.1], [0.0], "std_dev");
         Try ([0.1], [-0.1], "std_dev_k");
      end Bad_Std_Dev;
   begin
      Linear;
      Circular;
      Errors;
      Uncertainty;
      Bad_Std_Dev;
   end Volume_Cases;

   procedure Unc_64 is new Uncertainty_Cases (Long_Float, 1.0E-12, 1.0E-9);

   procedure Unc_32 is new Uncertainty_Cases (Float, 1.0E-3, 5.0E-3);

   procedure Vol_64 is new Volume_Cases (Long_Float, 1.0E-12);

   procedure Vol_32 is new Volume_Cases (Float, 1.0E-4);

   procedure Test_Unc_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Unc_64;
   end Test_Unc_F64;

   procedure Test_Unc_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Unc_32;
   end Test_Unc_F32;

   procedure Test_Vol_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Vol_64;
   end Test_Vol_F64;

   procedure Test_Vol_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Vol_32;
   end Test_Vol_F32;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Unc_F64'Access, "uncertainty f64");
      Register_Routine (T, Test_Unc_F32'Access, "uncertainty f32");
      Register_Routine (T, Test_Vol_F64'Access, "volume f64");
      Register_Routine (T, Test_Vol_F32'Access, "volume f32");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 9: uncertainty and volume");
   end Name;

end Part9_Tests;
