with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Resample is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   package LF renames Ada.Numerics.Long_Elementary_Functions;

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   Sd_Reason : constant String :=
     "needs one value or one for each sample, finite, not negative";

   Limit : constant Size := Size (Natural'Last);

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Bad (Name, Reason : String) return Size_Result
   is (Fail (Invalid (Name, Reason)));

   function Gcd (A, B : Natural) return Natural is
      X : Natural := A;
      Y : Natural := B;
      T : Natural;
   begin
      while Y /= 0 loop
         T := X mod Y;
         X := Y;
         Y := T;
      end loop;
      return X;
   end Gcd;

   function Div_Ceil (A, B : Long_Long_Integer) return Long_Long_Integer
   is ((A + B - 1) / B);

   --  The rate and length checks; Ok is False with the error in R.
   function Check_Rates (Up, Down : Size) return Size_Result is
   begin
      if Up = 0 then
         return Bad ("up", "must be at least 1");
      elsif Down = 0 then
         return Bad ("down", "must be at least 1");
      elsif Up > Limit or else Down > Limit then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => 0);
   end Check_Rates;

   function Upfirdn_Len (Nx, Nh, Up, Down : Size) return Size_Result is
      R : Size_Result;
   begin
      if Nx = 0 then
         return Bad ("x", "must not be empty");
      elsif Nh = 0 then
         return Bad ("h", "must not be empty");
      end if;
      R := Check_Rates (Up, Down);
      if not R.Ok then
         return R;
      elsif Nx > Limit or else Nh > Limit then
         return Fail (Too_Large);
      end if;
      return
        (Ok    => True,
         Value =>
           Size
             (Div_Ceil
                ((Long_Long_Integer (Nx) - 1)
                 * Long_Long_Integer (Up)
                 + Long_Long_Integer (Nh),
                 Long_Long_Integer (Down))));
   end Upfirdn_Len;

   function Resample_Poly_Len (Nx, Up, Down : Size) return Size_Result is
      R : Size_Result;
   begin
      if Nx = 0 then
         return Bad ("x", "must not be empty");
      end if;
      R := Check_Rates (Up, Down);
      if not R.Ok then
         return R;
      elsif Nx > Limit then
         return Fail (Too_Large);
      end if;
      return
        (Ok    => True,
         Value =>
           Size
             (Div_Ceil
                (Long_Long_Integer (Nx) * Long_Long_Integer (Up),
                 Long_Long_Integer (Down))));
   end Resample_Poly_Len;

   function Kaiser_Filter_Len (Up, Down, Half_Width : Size) return Size_Result
   is
      R : Size_Result := Check_Rates (Up, Down);
      G : Natural;
   begin
      if not R.Ok then
         return R;
      elsif Half_Width = 0 then
         return Bad ("half_width", "must be at least 1");
      elsif Half_Width > Limit then
         return Fail (Too_Large);
      end if;
      G := Gcd (Natural (Up), Natural (Down));
      R :=
        (Ok    => True,
         Value =>
           Size
             (Long_Long_Integer
                (Natural'Max (Natural (Up), Natural (Down)) / G))
           * Half_Width
           * 2
           + 1);
      return R;
   end Kaiser_Filter_Len;

   function Check_Sd (Sd : Real_Array; N : Natural) return Boolean is
   begin
      if Sd'Length /= 1 and then Sd'Length /= N then
         return False;
      end if;
      for V of Sd loop
         if not Is_Finite (V) or else V < 0.0 then
            return False;
         end if;
      end loop;
      return True;
   end Check_Sd;

   function Sd_At (Sd : Real_Array; I : Natural) return Real
   is (if Sd'Length = 1 then Sd (Sd'First) else Sd (Sd'First + I));

   --  The sum of the polyphase core for output n (a delay is removed).
   procedure Core
     (X, H     : Real_Array;
      Up, Down : Natural;
      Delay_N  : Natural;
      Std_Dev  : Real_Array;
      Output   : in out Real_Array;
      Out_Std  : in out Real_Array;
      N_Out    : Natural;
      With_Std : Boolean)
   is
      Nh : constant Natural := H'Length;
      Nx : constant Natural := X'Length;
   begin
      for N in 0 .. N_Out - 1 loop
         declare
            T   : constant Natural := N * Down + Delay_N;
            Lo  : constant Natural :=
              (if T >= Nh then (T - Nh) / Up + 1 else 0);
            Hi  : constant Natural := Natural'Min (T / Up + 1, Nx);
            Acc : Real := 0.0;
            Var : Real := 0.0;
         begin
            for I in Lo .. Hi - 1 loop
               declare
                  J : constant Integer := T - I * Up;
               begin
                  if J >= 0 and then J < Nh then
                     Acc := Acc + X (X'First + I) * H (H'First + J);
                     if With_Std then
                        declare
                           C : constant Real :=
                             H (H'First + J) * Sd_At (Std_Dev, I);
                        begin
                           Var := Var + C * C;
                        end;
                     end if;
                  end if;
               end;
            end loop;
            Output (Output'First + N) := Acc;
            if With_Std then
               Out_Std (Out_Std'First + N) := Ops.Sqrt (Var);
            end if;
         end;
      end loop;
   end Core;

   procedure Upfirdn
     (X, H     : Real_Array;
      Up, Down : Size;
      Output   : in out Real_Array;
      Result   : out Size_Result)
   is
      Empty : constant Real_Array (1 .. 0) := [];
      Dummy : Real_Array (1 .. 0) := [];
   begin
      Result := Upfirdn_Len (Size (X'Length), Size (H'Length), Up, Down);
      if not Result.Ok then
         return;
      elsif Size (Output'Length) < Result.Value then
         Result := Bad ("out", Too_Short);
         return;
      end if;
      Core
        (X,
         H,
         Natural (Up),
         Natural (Down),
         0,
         Empty,
         Output,
         Dummy,
         Natural (Result.Value),
         False);
   end Upfirdn;

   procedure Upfirdn_U
     (X, H, Std_Dev : Real_Array;
      Up, Down      : Size;
      Output        : in out Real_Array;
      Out_Std       : in out Real_Array;
      Result        : out Size_Result) is
   begin
      Result := Upfirdn_Len (Size (X'Length), Size (H'Length), Up, Down);
      if not Result.Ok then
         return;
      elsif not Check_Sd (Std_Dev, X'Length) then
         Result := Bad ("std_dev", Sd_Reason);
         return;
      elsif Size (Output'Length) < Result.Value then
         Result := Bad ("out", Too_Short);
         return;
      elsif Size (Out_Std'Length) < Result.Value then
         Result := Bad ("out_std", Too_Short);
         return;
      end if;
      Core
        (X,
         H,
         Natural (Up),
         Natural (Down),
         0,
         Std_Dev,
         Output,
         Out_Std,
         Natural (Result.Value),
         True);
   end Upfirdn_U;

   function Bessel_I0 (V : Long_Float) return Long_Float is
      Q    : constant Long_Float := V * V / 4.0;
      Term : Long_Float := 1.0;
      Sum  : Long_Float := 1.0;
      K    : Long_Float := 1.0;
   begin
      while K < 1000.0 loop
         Term := Term * (Q / (K * K));
         Sum := Sum + Term;
         exit when Term < Sum * 1.0e-18;
         K := K + 1.0;
      end loop;
      return Sum;
   end Bessel_I0;

   procedure Kaiser_Lowpass
     (Up, Down, Half_Width : Size;
      Beta                 : Real;
      H                    : in out Real_Array;
      Result               : out Size_Result)
   is
      B : Long_Float;
   begin
      Result := Kaiser_Filter_Len (Up, Down, Half_Width);
      if not Result.Ok then
         return;
      end if;
      B := Ops.To_F64 (Beta);
      if not Is_Finite (Beta) or else B < 0.0 or else B > 100.0 then
         Result := Bad ("beta", "must be finite and in 0..=100");
         return;
      elsif Size (H'Length) < Result.Value then
         Result := Bad ("h", Too_Short);
         return;
      end if;
      declare
         G      : constant Natural := Gcd (Natural (Up), Natural (Down));
         U      : constant Natural := Natural (Up) / G;
         D      : constant Natural := Natural (Down) / G;
         M      : constant Natural := Natural'Max (U, D);
         Centre : constant Natural := Natural (Half_Width) * M;
         Norm   : constant Long_Float := Bessel_I0 (B);
         Gain   : constant Long_Float := Long_Float (U) / Long_Float (M);
         Pi     : constant Long_Float := 3.14159_26535_89793_23846;
      begin
         for J in 0 .. Natural (Result.Value) - 1 loop
            declare
               Dist : constant Natural := abs (J - Centre);
               Off  : constant Long_Float :=
                 (if J < Centre
                  then -Long_Float (Dist)
                  else Long_Float (Dist));
               Sinc : Long_Float;
               R    : constant Long_Float := Off / Long_Float (Centre);
               A    : constant Long_Float := Pi * Off / Long_Float (M);
               W    : constant Long_Float :=
                 Bessel_I0 (B * LF.Sqrt (Long_Float'Max (1.0 - R * R, 0.0)))
                 / Norm;
            begin
               if Dist = 0 then
                  Sinc := 1.0;
               elsif Dist mod M = 0 then
                  Sinc := 0.0;
               else
                  Sinc := LF.Sin (A) / A;
               end if;
               H (H'First + J) := Ops.From_F64 (Gain * Sinc * W);
            end;
         end loop;
      end;
   end Kaiser_Lowpass;

   procedure Poly_Check
     (X        : Real_Array;
      Up, Down : Size;
      H        : Real_Array;
      Out_Len  : Natural;
      Result   : out Size_Result) is
   begin
      Result := Resample_Poly_Len (Size (X'Length), Up, Down);
      if not Result.Ok then
         return;
      elsif H'Length = 0 then
         Result := Bad ("h", "must not be empty");
      elsif H'Length mod 2 = 0 then
         Result := Bad ("h", "must have an odd length (a whole-sample delay)");
      elsif Size (Out_Len) < Result.Value then
         Result := Bad ("out", Too_Short);
      end if;
   end Poly_Check;

   procedure Resample_Poly
     (X        : Real_Array;
      Up, Down : Size;
      H        : Real_Array;
      Output   : in out Real_Array;
      Result   : out Size_Result)
   is
      Empty : constant Real_Array (1 .. 0) := [];
      Dummy : Real_Array (1 .. 0) := [];
      G     : Natural;
   begin
      Poly_Check (X, Up, Down, H, Output'Length, Result);
      if not Result.Ok then
         return;
      end if;
      G := Gcd (Natural (Up), Natural (Down));
      Core
        (X,
         H,
         Natural (Up) / G,
         Natural (Down) / G,
         (H'Length - 1) / 2,
         Empty,
         Output,
         Dummy,
         Natural (Result.Value),
         False);
   end Resample_Poly;

   procedure Resample_Poly_U
     (X               : Real_Array;
      Up, Down        : Size;
      H, Std_Dev      : Real_Array;
      Output, Out_Std : in out Real_Array;
      Result          : out Size_Result)
   is
      G : Natural;
   begin
      Poly_Check (X, Up, Down, H, Output'Length, Result);
      if not Result.Ok then
         return;
      elsif not Check_Sd (Std_Dev, X'Length) then
         Result := Bad ("std_dev", Sd_Reason);
         return;
      elsif Size (Out_Std'Length) < Result.Value then
         Result := Bad ("out_std", Too_Short);
         return;
      end if;
      G := Gcd (Natural (Up), Natural (Down));
      Core
        (X,
         H,
         Natural (Up) / G,
         Natural (Down) / G,
         (H'Length - 1) / 2,
         Std_Dev,
         Output,
         Out_Std,
         Natural (Result.Value),
         True);
   end Resample_Poly_U;

   procedure Resample_Poly_Kaiser
     (X                    : Real_Array;
      Up, Down, Half_Width : Size;
      Beta                 : Real;
      Output, Filter       : in out Real_Array;
      Result               : out Size_Result) is
   begin
      Result := Resample_Poly_Len (Size (X'Length), Up, Down);
      if not Result.Ok then
         return;
      end if;
      Kaiser_Lowpass (Up, Down, Half_Width, Beta, Filter, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         Len : constant Natural := Natural (Result.Value);
      begin
         Resample_Poly
           (X,
            Up,
            Down,
            Filter (Filter'First .. Filter'First + Len - 1),
            Output,
            Result);
      end;
   end Resample_Poly_Kaiser;

   function Fourier_Weight (N, M, T, J : Natural) return Long_Float is
      Nm     : constant Natural := Natural'Min (N, M);
      H      : constant Natural := (Nm - 1) / 2;
      Period : constant Long_Long_Integer :=
        Long_Long_Integer (N) * Long_Long_Integer (M);
      A      : constant Long_Long_Integer :=
        Long_Long_Integer (T) * Long_Long_Integer (N);
      B      : constant Long_Long_Integer :=
        Long_Long_Integer (J) * Long_Long_Integer (M);
      Q      : constant Long_Long_Integer :=
        (if A >= B
         then (A - B) mod Period
         else (Period - (B - A) mod Period) mod Period);
      Pi     : constant Long_Float := 3.14159_26535_89793_23846;
      K      : Long_Float;
      W      : Long_Float;
   begin
      if Q = 0 then
         K := Long_Float (2 * H + 1);
      else
         W := Pi * Long_Float (Q) / Long_Float (Period);
         K := LF.Sin (Long_Float (2 * H + 1) * W) / LF.Sin (W);
      end if;
      if Nm mod 2 = 0 then
         declare
            Other : constant Long_Long_Integer :=
              Long_Long_Integer (Natural'Max (N, M));
            C     : constant Long_Float :=
              LF.Cos
                (Pi * Long_Float (Q mod (2 * Other)) / Long_Float (Other));
         begin
            K := K + (if M < N then 2.0 * C else C);
         end;
      end if;
      return K;
   end Fourier_Weight;

   procedure Fourier_Check
     (X : Real_Array; Out_Len : Natural; Result : out Size_Result) is
   begin
      if X'Length = 0 then
         Result := Bad ("x", "must not be empty");
      elsif Out_Len = 0 then
         Result := Bad ("out", "must not be empty");
      else
         Result := (Ok => True, Value => Size (Out_Len));
      end if;
   end Fourier_Check;

   procedure Resample_Fourier
     (X : Real_Array; Output : in out Real_Array; Result : out Size_Result)
   is
      N : constant Natural := X'Length;
      M : constant Natural := Output'Length;
   begin
      Fourier_Check (X, M, Result);
      if not Result.Ok then
         return;
      end if;
      for T in 0 .. M - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for J in 0 .. N - 1 loop
               Acc :=
                 Acc
                 + Ops.To_F64 (X (X'First + J)) * Fourier_Weight (N, M, T, J);
            end loop;
            Output (Output'First + T) := Ops.From_F64 (Acc / Long_Float (N));
         end;
      end loop;
   end Resample_Fourier;

   procedure Resample_Fourier_U
     (X, Std_Dev      : Real_Array;
      Output, Out_Std : in out Real_Array;
      Result          : out Size_Result)
   is
      N : constant Natural := X'Length;
      M : constant Natural := Output'Length;
   begin
      Fourier_Check (X, M, Result);
      if not Result.Ok then
         return;
      elsif not Check_Sd (Std_Dev, N) then
         Result := Bad ("std_dev", Sd_Reason);
         return;
      elsif Out_Std'Length < M then
         Result := Bad ("out_std", Too_Short);
         return;
      end if;
      Resample_Fourier (X, Output, Result);
      for T in 0 .. M - 1 loop
         declare
            Acc : Long_Float := 0.0;
         begin
            for J in 0 .. N - 1 loop
               declare
                  C : constant Long_Float :=
                    Fourier_Weight (N, M, T, J)
                    * Ops.To_F64 (Sd_At (Std_Dev, J))
                    / Long_Float (N);
               begin
                  Acc := Acc + C * C;
               end;
            end loop;
            Out_Std (Out_Std'First + T) := Ops.From_F64 (LF.Sqrt (Acc));
         end;
      end loop;
   end Resample_Fourier_U;

end Ricemath_Conv.Resample;
