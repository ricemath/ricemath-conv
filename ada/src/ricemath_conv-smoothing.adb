with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Smoothing is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   package LF renames Ada.Numerics.Long_Elementary_Functions;

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   Sd_Reason : constant String :=
     "needs one value or one for each sample, finite, not negative";

   Limit : constant Size := Size (Natural'Last);

   Taps_Max : constant Long_Float := 1.0e7;

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Bad (Name, Reason : String) return Size_Result
   is (Fail (Invalid (Name, Reason)));

   function Mod_Euclid (I, N : Integer) return Integer
   is (((I mod N) + N) mod N);

   --  The index read for position I, or -1 when the edge gives Cval.
   function Source (I, N : Integer; Mode : Edge) return Integer is
      R : Integer;
   begin
      case Mode is
         when Constant_Edge | Polynomial =>
            return (if I < 0 or else I >= N then -1 else I);

         when Nearest                    =>
            return Integer'Min (Integer'Max (I, 0), N - 1);

         when Periodic                   =>
            return Mod_Euclid (I, N);

         when Reflect                    =>
            R := Mod_Euclid (I, 2 * N);
            return (if R >= N then 2 * N - 1 - R else R);
      end case;
   end Source;

   function Check_Sg (Window, Degree, Deriv : Size) return Size_Result is
   begin
      if Window = 0 or else Window mod 2 = 0 then
         return Bad ("window", "must be odd and at least 1");
      elsif Degree >= Window then
         return Bad ("degree", "must be less than window");
      elsif Deriv > Degree then
         return Bad ("deriv", "must not exceed degree");
      elsif Window > Limit then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => 0);
   end Check_Sg;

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

   function Sd_At (Sd : Real_Array; I : Natural) return Long_Float
   is (Ops.To_F64
         (if Sd'Length = 1 then Sd (Sd'First) else Sd (Sd'First + I)));

   --  Savitzky-Golay weights with the polynomial evaluated at offset Q.
   --  Coef starts at Work (Work'First + C0); scratch at S0.
   procedure Sg_Weights
     (W, P, D    : Natural;
      Spacing, Q : Long_Float;
      Work       : in out Work_Array;
      C0, S0     : Natural)
   is
      F    : constant Natural := Work'First;
      Beta : constant Natural := F + S0;
      Nrm  : constant Natural := Beta + P + 1;
      Dk   : constant Natural := Nrm + P + 1;
      R0   : constant Natural := Dk + P + 1;
      R1   : constant Natural := R0 + D + 1;
      R2   : constant Natural := R1 + D + 1;
      M    : constant Natural := W / 2;

      function Poly_At (K : Natural; T : Long_Float) return Long_Float is
         P0 : Long_Float := 1.0;
         P1 : Long_Float := T;
         N  : Long_Float;
      begin
         if K = 0 then
            return 1.0;
         end if;
         for I in 1 .. K - 1 loop
            N := T * P1 - Work (Beta + I) * P0;
            P0 := P1;
            P1 := N;
         end loop;
         return P1;
      end Poly_At;

   begin
      for I in 0 .. P loop
         Work (Beta + I) := 0.0;
      end loop;
      Work (Nrm) := Long_Float (W);
      for K in 1 .. P loop
         declare
            S : Long_Float := 0.0;
            V : Long_Float;
         begin
            for T in 0 .. W - 1 loop
               V := Poly_At (K, Long_Float (T) - Long_Float (M));
               S := S + V * V;
            end loop;
            Work (Beta + K) := S / Work (Nrm + K - 1);
            Work (Nrm + K) := S;
         end;
      end loop;
      for I in 0 .. D loop
         Work (R0 + I) := 0.0;
         Work (R1 + I) := 0.0;
      end loop;
      Work (R1) := 1.0;
      for K in 0 .. P loop
         Work (Dk + K) := Work (R1 + D);
         declare
            Below : Long_Float := 0.0;
         begin
            for O in 0 .. D loop
               Work (R2 + O) :=
                 Q
                 * Work (R1 + O)
                 + Long_Float (O) * Below
                 - Work (Beta + K) * Work (R0 + O);
               Below := Work (R1 + O);
            end loop;
         end;
         for O in 0 .. D loop
            Work (R0 + O) := Work (R1 + O);
            Work (R1 + O) := Work (R2 + O);
         end loop;
      end loop;
      declare
         Scale : constant Long_Float := 1.0 / (Spacing**D);
      begin
         for T in 0 .. W - 1 loop
            declare
               J              : constant Long_Float :=
                 Long_Float (T) - Long_Float (M);
               P0, P1, Acc, N : Long_Float;
            begin
               P0 := 0.0;
               P1 := 1.0;
               Acc := 0.0;
               for K in 0 .. P loop
                  Acc := Acc + P1 * Work (Dk + K) / Work (Nrm + K);
                  N := J * P1 - Work (Beta + K) * P0;
                  P0 := P1;
                  P1 := N;
               end loop;
               Work (F + C0 + T) := Acc * Scale;
            end;
         end loop;
      end;
   end Sg_Weights;

   function Savgol_Coeffs_Work_Len (Window, Degree : Size) return Size_Result
   is
      R : constant Size_Result := Check_Sg (Window, Degree, 0);
   begin
      if not R.Ok then
         return R;
      end if;
      return (Ok => True, Value => Window + 6 * (Degree + 1));
   end Savgol_Coeffs_Work_Len;

   function Savgol_Filter_Work_Len (Window, Degree : Size) return Size_Result
   is
      R : constant Size_Result := Savgol_Coeffs_Work_Len (Window, Degree);
   begin
      if not R.Ok then
         return R;
      end if;
      return (Ok => True, Value => R.Value + Window);
   end Savgol_Filter_Work_Len;

   function Delta_Ok (Spacing : Real) return Boolean
   is (Is_Finite (Spacing) and then Spacing > 0.0);

   procedure Savgol_Coeffs
     (Window, Degree, Deriv : Size;
      Spacing               : Real;
      Coeffs                : in out Real_Array;
      Work                  : in out Work_Array;
      Result                : out Size_Result) is
   begin
      Result := Check_Sg (Window, Degree, Deriv);
      if not Result.Ok then
         return;
      elsif not Delta_Ok (Spacing) then
         Result := Bad ("delta", "must be finite and positive");
         return;
      elsif Size (Coeffs'Length) < Window then
         Result := Bad ("coeffs", Too_Short);
         return;
      end if;
      Result := Savgol_Coeffs_Work_Len (Window, Degree);
      if Size (Work'Length) < Result.Value then
         Result := Bad ("work", Too_Short);
         return;
      end if;
      Sg_Weights
        (Natural (Window),
         Natural (Degree),
         Natural (Deriv),
         Ops.To_F64 (Spacing),
         0.0,
         Work,
         0,
         Natural (Window));
      for T in 0 .. Natural (Window) - 1 loop
         Coeffs (Coeffs'First + T) := Ops.From_F64 (Work (Work'First + T));
      end loop;
      Result := (Ok => True, Value => Window);
   end Savgol_Coeffs;

   function Check_All
     (N       : Natural;
      Spec    : Savgol_Spec;
      Mode    : Edge;
      Out_Len : Natural;
      Wk_Len  : Natural) return Size_Result
   is
      R : Size_Result := Check_Sg (Spec.Window, Spec.Degree, Spec.Deriv);
   begin
      if not R.Ok then
         return R;
      elsif not Delta_Ok (Spec.Spacing) then
         return Bad ("delta", "must be finite and positive");
      elsif N = 0 then
         return Bad ("x", "must not be empty");
      elsif Mode = Polynomial and then Size (N) < Spec.Window then
         return
           Bad ("x", "must have at least window samples (polynomial edge)");
      elsif Out_Len < N then
         return Bad ("out", Too_Short);
      end if;
      R := Savgol_Filter_Work_Len (Spec.Window, Spec.Degree);
      if Size (Wk_Len) < R.Value then
         return Bad ("work", Too_Short);
      end if;
      return R;
   end Check_All;

   --  Variance of the sum of weight (t) x (src (t)), a sample used twice
   --  counts with the sum of its weights.
   procedure Sg_Core
     (X        : Real_Array;
      Spec     : Savgol_Spec;
      Mode     : Edge;
      Cval     : Real;
      Std_Dev  : Real_Array;
      With_Std : Boolean;
      Output   : in out Real_Array;
      Out_Std  : in out Real_Array;
      Work     : in out Work_Array;
      Result   : out Size_Result)
   is
      N : constant Natural := X'Length;
   begin
      Result := Check_All (N, Spec, Mode, Output'Length, Work'Length);
      if not Result.Ok then
         return;
      end if;
      declare
         W  : constant Natural := Natural (Spec.Window);
         P  : constant Natural := Natural (Spec.Degree);
         D  : constant Natural := Natural (Spec.Deriv);
         M  : constant Natural := W / 2;
         Dl : constant Long_Float := Ops.To_F64 (Spec.Spacing);
         Cv : constant Long_Float := Ops.To_F64 (Cval);
         S0 : constant Natural := 2 * W;
      begin
         Sg_Weights (W, P, D, Dl, 0.0, Work, 0, S0);
         for I in 0 .. N - 1 loop
            declare
               Poly  : constant Boolean :=
                 Mode = Polynomial and then (I < M or else I + M >= N);
               S_Beg : constant Natural :=
                 (if not Poly then 0 elsif I < M then 0 else N - W);
               First : constant Integer := (if Poly then S_Beg else I - M);
               C0    : constant Natural := (if Poly then W else 0);
               Acc   : Long_Float := 0.0;
               Var   : Long_Float := 0.0;
            begin
               if Poly then
                  Sg_Weights
                    (W,
                     P,
                     D,
                     Dl,
                     Long_Float (I) - Long_Float (S_Beg + M),
                     Work,
                     W,
                     S0);
               end if;
               for T in 0 .. W - 1 loop
                  declare
                     S : constant Integer := Source (First + T, N, Mode);
                     V : constant Long_Float :=
                       (if S < 0 then Cv else Ops.To_F64 (X (X'First + S)));
                  begin
                     Acc := Acc + Work (Work'First + C0 + T) * V;
                  end;
               end loop;
               Output (Output'First + I) := Ops.From_F64 (Acc);
               if With_Std then
                  for T in 0 .. W - 1 loop
                     declare
                        S     : constant Integer :=
                          Source (First + T, N, Mode);
                        Seen  : Boolean := False;
                        Total : Long_Float := 0.0;
                        E     : Long_Float;
                     begin
                        if S >= 0 then
                           for U in 0 .. T - 1 loop
                              if Source (First + U, N, Mode) = S then
                                 Seen := True;
                              end if;
                           end loop;
                           if not Seen then
                              for U in T .. W - 1 loop
                                 if Source (First + U, N, Mode) = S then
                                    Total :=
                                      Total + Work (Work'First + C0 + U);
                                 end if;
                              end loop;
                              E := Total * Sd_At (Std_Dev, S);
                              Var := Var + E * E;
                           end if;
                        end if;
                     end;
                  end loop;
                  Out_Std (Out_Std'First + I) := Ops.From_F64 (LF.Sqrt (Var));
               end if;
            end;
         end loop;
      end;
      Result := (Ok => True, Value => Size (N));
   end Sg_Core;

   procedure Savgol_Filter
     (X      : Real_Array;
      Spec   : Savgol_Spec;
      Mode   : Edge;
      Cval   : Real;
      Output : in out Real_Array;
      Work   : in out Work_Array;
      Result : out Size_Result)
   is
      Empty : constant Real_Array (1 .. 0) := [];
      Dummy : Real_Array (1 .. 0) := [];
   begin
      Sg_Core (X, Spec, Mode, Cval, Empty, False, Output, Dummy, Work, Result);
   end Savgol_Filter;

   procedure Savgol_Filter_U
     (X               : Real_Array;
      Spec            : Savgol_Spec;
      Mode            : Edge;
      Cval            : Real;
      Std_Dev         : Real_Array;
      Output, Out_Std : in out Real_Array;
      Work            : in out Work_Array;
      Result          : out Size_Result) is
   begin
      if not Check_Sd (Std_Dev, X'Length) then
         Result := Bad ("std_dev", Sd_Reason);
      elsif Out_Std'Length < X'Length then
         Result := Bad ("out_std", Too_Short);
      else
         Sg_Core
           (X, Spec, Mode, Cval, Std_Dev, True, Output, Out_Std, Work, Result);
      end if;
   end Savgol_Filter_U;

   function Radius (Sigma, Truncate : Real; R : out Natural) return Size_Result
   is
      V : Long_Float;
   begin
      R := 0;
      if not Is_Finite (Sigma) or else Sigma <= 0.0 then
         return Bad ("sigma", "must be finite and positive");
      elsif not Is_Finite (Truncate) or else Truncate <= 0.0 then
         return Bad ("truncate", "must be finite and positive");
      end if;
      V := Long_Float'Ceiling (Ops.To_F64 (Truncate) * Ops.To_F64 (Sigma));
      if V > Taps_Max then
         return Fail (Too_Large);
      end if;
      R := Natural (V);
      return (Ok => True, Value => 0);
   end Radius;

   function Gaussian_Kernel_Len (Sigma, Truncate : Real) return Size_Result is
      R   : Natural;
      Res : constant Size_Result := Radius (Sigma, Truncate, R);
   begin
      if not Res.Ok then
         return Res;
      end if;
      return (Ok => True, Value => Size (2 * R + 1));
   end Gaussian_Kernel_Len;

   procedure Gaussian_Kernel
     (Sigma    : Real;
      Order    : Size;
      Truncate : Real;
      Kernel   : in out Real_Array;
      Result   : out Size_Result)
   is
      R : Natural;
   begin
      Result := Radius (Sigma, Truncate, R);
      if not Result.Ok then
         return;
      elsif Order > 2 then
         Result := Bad ("order", "must be 0, 1 or 2");
         return;
      elsif Kernel'Length < 2 * R + 1 then
         Result := Bad ("kernel", Too_Short);
         return;
      end if;
      declare
         Len   : constant Natural := 2 * R + 1;
         S     : constant Long_Float := Ops.To_F64 (Sigma);
         Total : Long_Float := 0.0;

         function G (T : Natural) return Long_Float is
            I : constant Long_Float := Long_Float (T) - Long_Float (R);
         begin
            return LF.Exp (-I * I / (2.0 * S * S));
         end G;
      begin
         for T in 0 .. Len - 1 loop
            Total := Total + G (T);
         end loop;
         for T in 0 .. Len - 1 loop
            declare
               I : constant Long_Float := Long_Float (T) - Long_Float (R);
               V : constant Long_Float :=
                 (case Order is
                    when 0      => 1.0,
                    when 1      => -I / (S * S),
                    when others => I * I / (S * S * S * S) - 1.0 / (S * S));
            begin
               Kernel (Kernel'First + T) := Ops.From_F64 (V * G (T) / Total);
            end;
         end loop;
      end;
      Result := (Ok => True, Value => Size (2 * R + 1));
   end Gaussian_Kernel;

   --  One pass along axis Dim of the shape (S0, S1, S2).
   procedure Run_Axis
     (Src        : Real_Array;
      Dst        : in out Real_Array;
      S0, S1, S2 : Natural;
      Dim        : Natural;
      Sigma      : Real;
      Order      : Size;
      Truncate   : Real;
      Mode       : Edge;
      Cval       : Real;
      Kernel     : in out Real_Array;
      Result     : out Size_Result)
   is
      Len : Size_Result := Gaussian_Kernel_Len (Sigma, Truncate);
   begin
      if not Len.Ok then
         Result := Len;
         return;
      elsif Size (Kernel'Length) < Len.Value then
         Result := Bad ("kernel", Too_Short);
         return;
      end if;
      Gaussian_Kernel
        (Sigma,
         Order,
         Truncate,
         Kernel (Kernel'First .. Kernel'First + Natural (Len.Value) - 1),
         Result);
      if not Result.Ok then
         return;
      end if;
      declare
         Shape  : constant array (0 .. 2) of Natural := [S0, S1, S2];
         N_Ax   : constant Natural := Shape (Dim);
         Stride : Natural := 1;
         R      : constant Natural := Natural (Len.Value) / 2;
         Total  : constant Natural := S0 * S1 * S2;
      begin
         for D in Dim + 1 .. 2 loop
            Stride := Stride * Shape (D);
         end loop;
         for O in 0 .. Total - 1 loop
            declare
               Coord : constant Natural := (O / Stride) mod N_Ax;
               Base  : constant Natural := O - Coord * Stride;
               Acc   : Real := 0.0;
            begin
               for T in 0 .. Natural (Len.Value) - 1 loop
                  declare
                     S : constant Integer :=
                       Source (Coord + R - T, N_Ax, Mode);
                     V : constant Real :=
                       (if S < 0
                        then Cval
                        else Src (Src'First + Base + S * Stride));
                  begin
                     Acc := Acc + Kernel (Kernel'First + T) * V;
                  end;
               end loop;
               Dst (Dst'First + O) := Acc;
            end;
         end loop;
      end;
      Len := (Ok => True, Value => Size (Src'Length));
      Result := Len;
   end Run_Axis;

   procedure Gaussian_Filter_1d
     (X        : Real_Array;
      Sigma    : Real;
      Order    : Size;
      Truncate : Real;
      Mode     : Edge;
      Cval     : Real;
      Kernel   : in out Real_Array;
      Output   : in out Real_Array;
      Result   : out Size_Result) is
   begin
      if X'Length = 0 then
         Result := Bad ("x", "must not be empty");
      elsif Mode = Polynomial then
         Result := Bad ("edge", "Polynomial is for Savitzky-Golay only");
      elsif Output'Length < X'Length then
         Result := Bad ("out", Too_Short);
      else
         Run_Axis
           (X,
            Output,
            1,
            1,
            X'Length,
            2,
            Sigma,
            Order,
            Truncate,
            Mode,
            Cval,
            Kernel,
            Result);
         if Result.Ok then
            Result := (Ok => True, Value => Size (X'Length));
         end if;
      end if;
   end Gaussian_Filter_1d;

   procedure Gaussian_Filter_1d_U
     (X               : Real_Array;
      Spec            : Gaussian_Spec;
      Mode            : Edge;
      Cval            : Real;
      Std_Dev         : Real_Array;
      Kernel          : in out Real_Array;
      Output, Out_Std : in out Real_Array;
      Result          : out Size_Result) is
   begin
      if Spec.Dims /= 1 then
         Result := Bad ("spec", "needs one sigma and one order");
         return;
      elsif not Check_Sd (Std_Dev, X'Length) then
         Result := Bad ("std_dev", Sd_Reason);
         return;
      elsif Out_Std'Length < X'Length then
         Result := Bad ("out_std", Too_Short);
         return;
      end if;
      Gaussian_Filter_1d
        (X,
         Spec.Sigma (1),
         Spec.Order (1),
         Spec.Truncate,
         Mode,
         Cval,
         Kernel,
         Output,
         Result);
      if not Result.Ok then
         return;
      end if;
      declare
         N   : constant Natural := X'Length;
         Len : constant Natural :=
           Natural (Gaussian_Kernel_Len (Spec.Sigma (1), Spec.Truncate).Value);
         R   : constant Natural := Len / 2;
      begin
         for I in 0 .. N - 1 loop
            declare
               Var : Long_Float := 0.0;
            begin
               for T in 0 .. Len - 1 loop
                  declare
                     S     : constant Integer := Source (I + R - T, N, Mode);
                     Seen  : Boolean := False;
                     Total : Long_Float := 0.0;
                     E     : Long_Float;
                  begin
                     if S >= 0 then
                        for U in 0 .. T - 1 loop
                           if Source (I + R - U, N, Mode) = S then
                              Seen := True;
                           end if;
                        end loop;
                        if not Seen then
                           for U in T .. Len - 1 loop
                              if Source (I + R - U, N, Mode) = S then
                                 Total :=
                                   Total
                                   + Ops.To_F64 (Kernel (Kernel'First + U));
                              end if;
                           end loop;
                           E := Total * Sd_At (Std_Dev, S);
                           Var := Var + E * E;
                        end if;
                     end if;
                  end;
               end loop;
               Out_Std (Out_Std'First + I) := Ops.From_F64 (LF.Sqrt (Var));
            end;
         end loop;
      end;
   end Gaussian_Filter_1d_U;

   procedure Check_Nd
     (Total, Dims     : Natural;
      Spec            : Gaussian_Spec;
      Mode            : Edge;
      X, Work, Output : Real_Array;
      Result          : out Size_Result) is
   begin
      if Total = 0 then
         Result := Bad ("shape", "must not be empty");
      elsif X'Length < Total then
         Result := Bad ("x", Too_Short);
      elsif Spec.Dims /= Dims then
         Result := Bad ("spec", "needs one sigma and one order for each axis");
      elsif Mode = Polynomial then
         Result := Bad ("edge", "Polynomial is for Savitzky-Golay only");
      elsif Work'Length < Total then
         Result := Bad ("work", Too_Short);
      elsif Output'Length < Total then
         Result := Bad ("out", Too_Short);
      else
         Result := (Ok => True, Value => Size (Total));
      end if;
   end Check_Nd;

   procedure Gaussian_Filter_2d
     (X          : Real_Array;
      Rows, Cols : Size;
      Spec       : Gaussian_Spec;
      Mode       : Edge;
      Cval       : Real;
      Kernel     : in out Real_Array;
      Work       : in out Real_Array;
      Output     : in out Real_Array;
      Result     : out Size_Result) is
   begin
      if Rows = 0 or else Cols = 0 then
         Result := Bad ("shape", "must not be empty");
         return;
      elsif Rows > Limit
        or else Cols > Limit
        or else Long_Long_Integer (Rows) * Long_Long_Integer (Cols)
                > Long_Long_Integer (Limit)
      then
         Result := Fail (Too_Large);
         return;
      end if;
      declare
         R : constant Natural := Natural (Rows);
         C : constant Natural := Natural (Cols);
      begin
         Check_Nd (R * C, 2, Spec, Mode, X, Work, Output, Result);
         if not Result.Ok then
            return;
         end if;
         Run_Axis
           (X,
            Work (Work'First .. Work'First + R * C - 1),
            1,
            R,
            C,
            2,
            Spec.Sigma (2),
            Spec.Order (2),
            Spec.Truncate,
            Mode,
            Cval,
            Kernel,
            Result);
         if not Result.Ok then
            return;
         end if;
         Run_Axis
           (Work (Work'First .. Work'First + R * C - 1),
            Output (Output'First .. Output'First + R * C - 1),
            1,
            R,
            C,
            1,
            Spec.Sigma (1),
            Spec.Order (1),
            Spec.Truncate,
            Mode,
            Cval,
            Kernel,
            Result);
         if Result.Ok then
            Result := (Ok => True, Value => Size (R * C));
         end if;
      end;
   end Gaussian_Filter_2d;

   procedure Gaussian_Filter_3d
     (X          : Real_Array;
      D0, D1, D2 : Size;
      Spec       : Gaussian_Spec;
      Mode       : Edge;
      Cval       : Real;
      Kernel     : in out Real_Array;
      Work       : in out Real_Array;
      Output     : in out Real_Array;
      Result     : out Size_Result) is
   begin
      if D0 = 0 or else D1 = 0 or else D2 = 0 then
         Result := Bad ("shape", "must not be empty");
         return;
      elsif D0 > Limit
        or else D1 > Limit
        or else D2 > Limit
        or else Long_Long_Integer (D0) * Long_Long_Integer (D1)
                > Long_Long_Integer (Limit)
        or else Long_Long_Integer (D0)
                * Long_Long_Integer (D1)
                * Long_Long_Integer (D2)
                > Long_Long_Integer (Limit)
      then
         Result := Fail (Too_Large);
         return;
      end if;
      declare
         A     : constant Natural := Natural (D0);
         B     : constant Natural := Natural (D1);
         C     : constant Natural := Natural (D2);
         Total : constant Natural := A * B * C;
      begin
         Check_Nd (Total, 3, Spec, Mode, X, Work, Output, Result);
         if not Result.Ok then
            return;
         end if;
         Run_Axis
           (X,
            Output (Output'First .. Output'First + Total - 1),
            A,
            B,
            C,
            2,
            Spec.Sigma (3),
            Spec.Order (3),
            Spec.Truncate,
            Mode,
            Cval,
            Kernel,
            Result);
         if not Result.Ok then
            return;
         end if;
         Run_Axis
           (Output (Output'First .. Output'First + Total - 1),
            Work (Work'First .. Work'First + Total - 1),
            A,
            B,
            C,
            1,
            Spec.Sigma (2),
            Spec.Order (2),
            Spec.Truncate,
            Mode,
            Cval,
            Kernel,
            Result);
         if not Result.Ok then
            return;
         end if;
         Run_Axis
           (Work (Work'First .. Work'First + Total - 1),
            Output (Output'First .. Output'First + Total - 1),
            A,
            B,
            C,
            0,
            Spec.Sigma (1),
            Spec.Order (1),
            Spec.Truncate,
            Mode,
            Cval,
            Kernel,
            Result);
         if Result.Ok then
            Result := (Ok => True, Value => Size (Total));
         end if;
      end;
   end Gaussian_Filter_3d;

end Ricemath_Conv.Smoothing;
