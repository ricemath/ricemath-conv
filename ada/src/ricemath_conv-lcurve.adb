with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Conv.Float_Ops;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Wiener;

package body Ricemath_Conv.Lcurve is

   use Modes;
   use RT;

   package LF renames Ada.Numerics.Long_Elementary_Functions;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   package LOps is new Ricemath_Conv.Float_Ops (Long_Float);

   package W is new Ricemath_Conv.Wiener (RT);

   Grid : constant := 321;

   Log10_Lo : constant Long_Float := -14.0;

   Log10_Hi : constant Long_Float := 2.0;

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   type Point is record
      L : Long_Float := 0.0;
      E : Long_Float := 0.0;
   end record;

   type Points is array (1 .. 3) of Point;

   type Curvatures is array (1 .. 3) of Long_Float;

   No_Corner_Reason : constant String := "the L-curve has no corner";

   function No_Corner return Status
   is (Ok => False, Failure => Invalid ("y", No_Corner_Reason));

   --  (ln rho, ln eta) at lambda; Ok is False when a norm is zero or not
   --  finite.
   procedure Log_Norms
     (A, B   : Complex_Array;
      Lambda : Long_Float;
      P      : out Point;
      Ok     : out Boolean)
   is
      Rho2 : Long_Float := 0.0;
      Eta2 : Long_Float := 0.0;
   begin
      for I in 0 .. A'Length - 1 loop
         declare
            Yr : constant Long_Float := Ops.To_F64 (A (A'First + I).Re);
            Yi : constant Long_Float := Ops.To_F64 (A (A'First + I).Im);
            Kr : constant Long_Float := Ops.To_F64 (B (B'First + I).Re);
            Ki : constant Long_Float := Ops.To_F64 (B (B'First + I).Im);
            Y2 : constant Long_Float := Yr * Yr + Yi * Yi;
            S  : constant Long_Float := Kr * Kr + Ki * Ki;
            D  : constant Long_Float := S + Lambda;
            R  : constant Long_Float := Lambda / D;
         begin
            Rho2 := Rho2 + Y2 * R * R;
            Eta2 := Eta2 + Y2 * S / (D * D);
         end;
      end loop;
      P := (0.0, 0.0);
      Ok :=
        Rho2 > 0.0
        and then Eta2 > 0.0
        and then LOps.Is_Finite (Rho2)
        and then LOps.Is_Finite (Eta2);
      if Ok then
         P := (0.5 * LF.Log (Rho2), 0.5 * LF.Log (Eta2));
      end if;
   end Log_Norms;

   function Curvature (P : Points; H : Long_Float) return Long_Float is
      Dl  : constant Long_Float := (P (3).L - P (1).L) / (2.0 * H);
      De  : constant Long_Float := (P (3).E - P (1).E) / (2.0 * H);
      Ddl : constant Long_Float :=
        (P (3).L - 2.0 * P (2).L + P (1).L) / (H * H);
      Dde : constant Long_Float :=
        (P (3).E - 2.0 * P (2).E + P (1).E) / (H * H);
      Den : constant Long_Float := Dl * Dl + De * De;
   begin
      return (Dl * Dde - Ddl * De) / (Den * LF.Sqrt (Den));
   end Curvature;

   --  The largest |K|^2, as the Rust fold with max (NaN does not count).
   function Largest_Power (B : Complex_Array) return Long_Float is
      M : Long_Float := 0.0;
   begin
      for Q of B loop
         declare
            Kr : constant Long_Float := Ops.To_F64 (Q.Re);
            Ki : constant Long_Float := Ops.To_F64 (Q.Im);
            S  : constant Long_Float := Kr * Kr + Ki * Ki;
         begin
            if S > M then
               M := S;
            end if;
         end;
      end loop;
      return M;
   end Largest_Power;

   --  The strength at the corner, from the DFTs A of y and B of k.
   procedure Corner
     (A, B   : Complex_Array;
      Lambda : out Long_Float;
      St     : out Status)
   is
      Smax    : constant Long_Float := Largest_Power (B);
      Ln10    : constant Long_Float := LF.Log (10.0);
      T_Lo    : Long_Float;
      H       : Long_Float;
      Pts     : Points := [others => (0.0, 0.0)];
      Ks      : Curvatures := [others => Long_Float'Last];
      Best    : Long_Float := -Long_Float'Last * 2.0;
      Best_Ks : Curvatures := [others => 0.0];
      Best_At : Natural := 0;
      Max_All : Long_Float := -Long_Float'Last * 2.0;
      Kappa   : Long_Float;
      P       : Point;
      Ok      : Boolean;
      Den     : Long_Float;
      Delta_T : Long_Float := 0.0;
   begin
      Lambda := 0.0;
      St := (Ok => True);
      if not (Smax > 0.0 and then LOps.Is_Finite (Smax)) then
         St := No_Corner;
         return;
      end if;
      T_Lo := LF.Log (Smax) + Log10_Lo * Ln10;
      H := (Log10_Hi - Log10_Lo) * Ln10 / Long_Float (Grid - 1);
      for I in 0 .. Grid - 1 loop
         Log_Norms (A, B, LF.Exp (T_Lo + H * Long_Float (I)), P, Ok);
         if not Ok then
            St := No_Corner;
            return;
         end if;
         Pts := [Pts (2), Pts (3), P];
         if I >= 2 then
            Kappa := Curvature (Pts, H);
            if not LOps.Is_Finite (Kappa) then
               St := No_Corner;
               return;
            end if;
            Ks := [Ks (2), Ks (3), Kappa];
            Max_All := Long_Float'Max (Max_All, Kappa);
            if I >= 3 and then Ks (2) > Best then
               Best := Ks (2);
               Best_Ks := Ks;
               Best_At := I - 1;
            end if;
         end if;
      end loop;
      if not (Best > 0.0) or else Best < Max_All then
         St := No_Corner;
         return;
      end if;
      Den := Best_Ks (1) - 2.0 * Best_Ks (2) + Best_Ks (3);
      if Den < 0.0 then
         Delta_T :=
           Long_Float'Min
             (1.0,
              Long_Float'Max
                (-1.0, 0.5 * (Best_Ks (1) - Best_Ks (3)) / Den));
      end if;
      Lambda := LF.Exp (T_Lo + H * (Long_Float (Best_At) + Delta_T));
   end Corner;

   --  The checks and the choice of the strength, as the Rust function
   --  choose: no output is written.
   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      with
        procedure Load
          (Dst : out Complex_Array; Src : Samples; Reverse_Conj : Boolean);
   procedure Choose_Of
     (Y, K    : Samples;
      Scratch : in out Complex_Array;
      Lambda  : out Long_Float;
      St      : out Status);

   procedure Choose_Of
     (Y, K    : Samples;
      Scratch : in out Complex_Array;
      Lambda  : out Long_Float;
      St      : out Status)
   is
      N    : constant Size := Size (Y'Length);
      Need : Size_Result;
   begin
      Lambda := 0.0;
      St := (Ok => True);
      if N = 0 or else (N and (N - 1)) /= 0 then
         St :=
           (Ok      => False,
            Failure => Invalid ("y", "length must be a nonzero power of two"));
         return;
      elsif K'Length = 0 or else K'Length > Y'Length then
         St :=
           (Ok      => False,
            Failure => Invalid ("k", "must be nonempty and no longer than y"));
         return;
      end if;
      Need := Wiener_Scratch_Len (N);
      if not Need.Ok then
         St := (Ok => False, Failure => Need.Failure);
         return;
      elsif Size (Scratch'Length) < Need.Value then
         St := (Ok => False, Failure => Invalid ("scratch", Too_Short));
         return;
      end if;
      W.F.Split_Scratch (Scratch, N, St);
      if not St.Ok then
         return;
      end if;
      declare
         First : constant Natural := Scratch'First;
         Ln    : constant Natural := Natural (N);
         A     : Complex_Array renames Scratch (First .. First + Ln - 1);
         B     : Complex_Array renames
           Scratch (First + Ln .. First + 2 * Ln - 1);
         Tw    : Complex_Array renames
           Scratch (First + 2 * Ln .. First + 2 * Ln + Ln / 2 - 1);
      begin
         Load (A, Y, False);
         Load (B, K, False);
         W.F.Fft (A, Tw, False, St);
         if St.Ok then
            W.F.Fft (B, Tw, False, St);
         end if;
         if St.Ok then
            Corner (A, B, Lambda, St);
         end if;
      end;
   end Choose_Of;

   procedure Choose_Real is new Choose_Of (Real, Real_Array, W.F.Load);

   procedure Choose_Complex is new Choose_Of (Complex, Complex_Array, W.F.Load);

   function Failed (E : Error) return Value_Result
   is (Ok => False, Failure => E);

   function To_Value (R : Size_Result; Lambda : Real) return Value_Result
   is (if R.Ok then (Ok => True, Value => Lambda) else Failed (R.Failure));

   procedure Tikhonov_Lcurve
     (Y, K    : Real_Array;
      Output  : in out Real_Array;
      Scratch : in out Complex_Array;
      Result  : out Value_Result)
   is
      Lam : Long_Float;
      St  : Status;
      Sr  : Size_Result;
      L   : Real;
   begin
      Choose_Real (Y, K, Scratch, Lam, St);
      if not St.Ok then
         Result := Failed (St.Failure);
         return;
      elsif Output'Length < Y'Length then
         Result := Failed (Invalid ("out", Too_Short));
         return;
      end if;
      L := Ops.From_F64 (Lam);
      W.Wiener_Deconvolve (Y, K, 1.0 / L, Output, Scratch, Sr);
      Result := To_Value (Sr, L);
   end Tikhonov_Lcurve;

   procedure Tikhonov_Lcurve
     (Y, K    : Complex_Array;
      Output  : in out Complex_Array;
      Scratch : in out Complex_Array;
      Result  : out Value_Result)
   is
      Lam : Long_Float;
      St  : Status;
      Sr  : Size_Result;
      L   : Real;
   begin
      Choose_Complex (Y, K, Scratch, Lam, St);
      if not St.Ok then
         Result := Failed (St.Failure);
         return;
      elsif Output'Length < Y'Length then
         Result := Failed (Invalid ("out", Too_Short));
         return;
      end if;
      L := Ops.From_F64 (Lam);
      W.Wiener_Deconvolve (Y, K, 1.0 / L, Output, Scratch, Sr);
      Result := To_Value (Sr, L);
   end Tikhonov_Lcurve;

   --  The check of an uncertainty slice: one value, or n values, each
   --  finite and not negative.
   function Check_Sd (Sd : Real_Array; N : Natural) return Status is
   begin
      if Sd'Length /= 1 and then Sd'Length /= N then
         return
           (Ok      => False,
            Failure =>
              Invalid
                ("std_dev", "needs one value or one value for each sample"));
      end if;
      for V of Sd loop
         if not Is_Finite (V) or else V < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid
                   ("std_dev", "values must be finite and not negative"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Sd;

   --  Formula of the variance: h = IDFT (conj (K) / (|K|^2 + lambda)),
   --  then the circular convolution of sd^2 with h^2, and its square root
   --  (0 for a value not above 0).
   procedure Filter_Variance
     (K, Sd   : Real_Array;
      Lambda  : Real;
      Out_Std : in out Real_Array;
      Work    : in out Real_Array;
      Scratch : in out Complex_Array;
      St      : out Status)
   is
      N     : constant Natural := Out_Std'Length;
      First : constant Natural := Scratch'First;
      A     : Complex_Array renames Scratch (First .. First + N - 1);
      B     : Complex_Array renames
        Scratch (First + N .. First + 2 * N - 1);
      Tw    : Complex_Array renames
        Scratch (First + 2 * N .. First + 2 * N + N / 2 - 1);
      Inv   : constant Real := Ops.From_F64 (1.0 / Long_Float (N));
      S2    : Real_Array renames Work (Work'First .. Work'First + N - 1);
      H2    : Real_Array renames
        Work (Work'First + N .. Work'First + 2 * N - 1);
      Cr    : Size_Result;
   begin
      W.F.Split_Scratch (Scratch, Size (N), St);
      if not St.Ok then
         return;
      end if;
      W.F.Load (B, K, False);
      W.F.Fft (B, Tw, False, St);
      for I in 0 .. N - 1 loop
         declare
            Q : constant Complex := B (B'First + I);
            D : constant Real := Q.Re * Q.Re + Q.Im * Q.Im + Lambda;
         begin
            A (A'First + I) := (Re => Q.Re / D, Im => -Q.Im / D);
         end;
      end loop;
      W.F.Fft (A, Tw, True, St);
      for I in 0 .. N - 1 loop
         declare
            S : constant Real :=
              (if Sd'Length = 1 then Sd (Sd'First) else Sd (Sd'First + I));
            H : constant Real := A (A'First + I).Re * Inv;
         begin
            S2 (S2'First + I) := S * S;
            H2 (H2'First + I) := H * H;
         end;
      end loop;
      W.C.Circular_Convolve (S2, H2, Out_Std, Cr);
      if not Cr.Ok then
         St := (Ok => False, Failure => Cr.Failure);
         return;
      end if;
      for I in 0 .. N - 1 loop
         Out_Std (Out_Std'First + I) :=
           (if Out_Std (Out_Std'First + I) > 0.0
            then Ops.Sqrt (Out_Std (Out_Std'First + I))
            else 0.0);
      end loop;
   end Filter_Variance;

   procedure Tikhonov_Lcurve_U
     (Y, K, Std_Dev : Real_Array;
      Output        : in out Real_Array;
      Out_Std       : in out Real_Array;
      Work          : in out Real_Array;
      Scratch       : in out Complex_Array;
      Result        : out Value_Result)
   is
      Lam : Long_Float;
      St  : Status;
      Sr  : Size_Result;
      L   : Real;
      N   : constant Natural := Y'Length;
   begin
      Choose_Real (Y, K, Scratch, Lam, St);
      if not St.Ok then
         Result := Failed (St.Failure);
         return;
      end if;
      L := Ops.From_F64 (Lam);
      W.Wiener_Deconvolve (Y, K, 1.0 / L, Output, Scratch, Sr);
      if not Sr.Ok then
         Result := Failed (Sr.Failure);
         return;
      end if;
      St := Check_Sd (Std_Dev, N);
      if not St.Ok then
         Result := Failed (St.Failure);
      elsif Out_Std'Length < N then
         Result := Failed (Invalid ("out_std", Too_Short));
      elsif Work'Length < 2 * N then
         Result := Failed (Invalid ("work", Too_Short));
      else
         Filter_Variance
           (K,
            Std_Dev,
            1.0 / (1.0 / L),
            Out_Std (Out_Std'First .. Out_Std'First + N - 1),
            Work (Work'First .. Work'First + 2 * N - 1),
            Scratch,
            St);
         Result := (if St.Ok then (Ok => True, Value => L) else Failed (St.Failure));
      end if;
   end Tikhonov_Lcurve_U;

end Ricemath_Conv.Lcurve;
