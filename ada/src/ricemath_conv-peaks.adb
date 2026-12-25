with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Peaks is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   Limit : constant Size := Size (Natural'Last);

   Zero_R : constant Real := 0.0;

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Bad (Name, Reason : String) return Size_Result
   is (Fail (Invalid (Name, Reason)));

   function Bad_V (Name, Reason : String) return Value_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Bad_P (Name, Reason : String) return Pair_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Good (V : Real) return Value_Result
   is (Ok => True, Value => V);

   function Get (A : Real_Array; I : Integer) return Real
   is (A (A'First + I));

   function All_Finite (V : Real_Array) return Boolean is
   begin
      for S of V loop
         if not Is_Finite (S) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   --  The checks of a curve; Failure is set when Ok is False.
   function Check_Curve (X, Y : Real_Array) return Size_Result is
   begin
      if X'Length = 0 then
         return Bad ("x", "must not be empty");
      elsif Y'Length /= X'Length then
         return Bad ("y", "must have the length of x");
      elsif not All_Finite (X) then
         return Bad ("x", "must be finite");
      elsif not All_Finite (Y) then
         return Bad ("y", "must be finite");
      end if;
      for I in 1 .. X'Length - 1 loop
         if not (Get (X, I - 1) < Get (X, I)) then
            return Bad ("x", "must be strictly increasing");
         end if;
      end loop;
      if Size (X'Length) > Limit then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => Size (X'Length));
   end Check_Curve;

   function Limit_Bad
     (Use_It : Boolean; V : Real; Not_Negative : Boolean) return Boolean
   is (Use_It
       and then (not Is_Finite (V) or else (Not_Negative and then V < 0.0)));

   function Find_Peaks_Work_Len (N : Size) return Size_Result is
   begin
      if N > Size'Last / 2 then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => N * 2);
   end Find_Peaks_Work_Len;

   procedure Plateau (Y : Real_Array; M : Natural; First, Last : out Natural)
   is
      H : constant Real := Get (Y, M);
   begin
      First := M;
      while First > 0 and then Get (Y, First - 1) = H loop
         First := First - 1;
      end loop;
      Last := M;
      while Last + 1 < Y'Length and then Get (Y, Last + 1) = H loop
         Last := Last + 1;
      end loop;
   end Plateau;

   procedure Vertex (X, Y : Real_Array; M : Natural; Pos, Fit : out Real) is
      Xm : constant Real := Get (X, M);
      H  : constant Real := Get (Y, M);
      U  : constant Real := Get (X, M - 1) - Xm;
      V  : constant Real := Get (X, M + 1) - Xm;
      D1 : constant Real := Get (Y, M - 1) - H;
      D2 : constant Real := Get (Y, M + 1) - H;
      B  : constant Real := (D1 * V * V - D2 * U * U) / (U * V * (V - U));
      C  : constant Real := (D1 - B * U) / (U * U);
   begin
      if C < 0.0 then
         Pos := Xm - B / (2.0 * C);
         Fit := H - B * B / (4.0 * C);
      else
         Pos := Xm;
         Fit := H;
      end if;
   end Vertex;

   procedure Side_Min
     (Y      : Real_Array;
      Start  : Natural;
      H      : Real;
      Left   : Boolean;
      Low    : out Real;
      At_Low : out Natural)
   is
      K : Integer := Start;
   begin
      Low := H;
      At_Low := Start;
      loop
         K := (if Left then K - 1 else K + 1);
         exit when K < 0 or else K >= Y'Length;
         exit when Get (Y, K) > H;
         if Get (Y, K) < Low then
            Low := Get (Y, K);
            At_Low := K;
         end if;
      end loop;
   end Side_Min;

   function Crossing
     (X, Y : Real_Array; Start : Natural; Level : Real; Left : Boolean)
      return Real
   is
      K : Integer := Start;
      J : Integer;
   begin
      loop
         J := (if Left then K - 1 else K + 1);
         if J < 0 or else J >= Y'Length then
            return Get (X, K);
         end if;
         if Get (Y, J) <= Level then
            return
              Get (X, J)
              + (Level - Get (Y, J))
                * (Get (X, K) - Get (X, J))
                / (Get (Y, K) - Get (Y, J));
         end if;
         K := J;
      end loop;
   end Crossing;

   function Measure
     (X, Y : Real_Array; M : Natural; Fraction : Real) return Peak
   is
      First, Last, Lb, Rb : Natural;
      H                   : constant Real := Get (Y, M);
      Lmin, Rmin, Prom    : Real;
      Level, Lx, Rx       : Real;
      Pos, Fit            : Real;
   begin
      Plateau (Y, M, First, Last);
      Side_Min (Y, First, H, True, Lmin, Lb);
      Side_Min (Y, Last, H, False, Rmin, Rb);
      Prom := H - (if Lmin > Rmin then Lmin else Rmin);
      Level := H - Fraction * Prom;
      Lx := Crossing (X, Y, First, Level, True);
      Rx := Crossing (X, Y, Last, Level, False);
      if First < Last then
         Pos := (Get (X, First) + Get (X, Last)) / 2.0;
         Fit := H;
      else
         Vertex (X, Y, M, Pos, Fit);
      end if;
      return
        (Index      => M,
         Position   => Pos,
         Height     => H,
         Fit_Height => Fit,
         Prominence => Prom,
         Left_Base  => Lb,
         Right_Base => Rb,
         Width      => Rx - Lx,
         Left_X     => Lx,
         Right_X    => Rx);
   end Measure;

   function Passes (P : Peak; Lim : Peak_Limits) return Boolean
   is ((not Lim.Use_Min_Height or else P.Height >= Lim.Min_Height)
       and then (not Lim.Use_Min_Prominence
                 or else P.Prominence >= Lim.Min_Prominence)
       and then (not Lim.Use_Min_Width or else P.Width >= Lim.Min_Width));

   function Check_Limits (Limits : Peak_Limits) return Size_Result is
      F : constant Real := Limits.Width_Fraction;
   begin
      if Limit_Bad (Limits.Use_Min_Height, Limits.Min_Height, False) then
         return Bad ("min_height", "must be finite");
      elsif Limit_Bad (Limits.Use_Min_Prominence, Limits.Min_Prominence, True)
      then
         return Bad ("min_prominence", "must be finite and not negative");
      elsif Limit_Bad (Limits.Use_Min_Distance, Limits.Min_Distance, True) then
         return Bad ("min_distance", "must be finite and not negative");
      elsif Limit_Bad (Limits.Use_Min_Width, Limits.Min_Width, True) then
         return Bad ("min_width", "must be finite and not negative");
      elsif not (F > 0.0 and then F <= 1.0) then
         return Bad ("width_fraction", "must be in (0, 1]");
      end if;
      return (Ok => True, Value => 0);
   end Check_Limits;

   --  Marks each candidate in Work (Fb ..): 0 open, 1 kept, 2 dropped.
   procedure Select_Peaks
     (X, Y   : Real_Array;
      Limits : Peak_Limits;
      Work   : in out Work_Array;
      Cb, Fb : Natural;
      Cnt    : Natural)
   is
      Best : Integer;
      Xb   : Real;
      Dist : constant Real :=
        (if Limits.Use_Min_Distance then Limits.Min_Distance else Zero_R);
   begin
      for C in 0 .. Cnt - 1 loop
         Work (Fb + C) :=
           (if Passes
                 (Measure (X, Y, Work (Cb + C), Limits.Width_Fraction), Limits)
            then 0
            else 2);
      end loop;
      loop
         Best := -1;
         for C in 0 .. Cnt - 1 loop
            if Work (Fb + C) = 0
              and then (Best < 0
                        or else Get (Y, Work (Cb + C))
                                > Get (Y, Work (Cb + Best)))
            then
               Best := C;
            end if;
         end loop;
         exit when Best < 0;
         Xb := Get (X, Work (Cb + Best));
         for C in 0 .. Cnt - 1 loop
            if Work (Fb + C) = 0 then
               if C = Best then
                  Work (Fb + C) := 1;
               elsif Ops.Abs_Of (Get (X, Work (Cb + C)) - Xb) < Dist then
                  Work (Fb + C) := 2;
               end if;
            end if;
         end loop;
      end loop;
   end Select_Peaks;

   procedure Find_Peaks
     (X, Y   : Real_Array;
      Limits : Peak_Limits;
      Peaks  : in out Peak_Array;
      Work   : in out Work_Array;
      Result : out Size_Result)
   is
      N           : Natural;
      Need        : Size_Result;
      F           : constant Real := Limits.Width_Fraction;
      Cb          : Natural;
      Fb          : Natural;
      Cnt         : Natural := 0;
      I           : Natural := 1;
      First, Last : Natural;
      Pk          : Peak;
      Slot        : Natural := 0;
   begin
      Result := Check_Curve (X, Y);
      if not Result.Ok then
         return;
      end if;
      N := X'Length;
      Result := Check_Limits (Limits);
      if not Result.Ok then
         return;
      end if;
      Need := Find_Peaks_Work_Len (Size (N));
      if not Need.Ok then
         Result := Need;
         return;
      elsif Size (Work'Length) < Need.Value then
         Result := Bad ("work", Too_Short);
         return;
      end if;
      Cb := Work'First;
      Fb := Work'First + N;
      --  The candidates: the lower middle sample of each local maximum.
      while I + 1 < N loop
         if Get (Y, I) > Get (Y, I - 1) then
            Plateau (Y, I, First, Last);
            if Last + 1 < N and then Get (Y, Last + 1) < Get (Y, I) then
               Work (Cb + Cnt) := I + (Last - I) / 2;
               Cnt := Cnt + 1;
            end if;
            I := Last + 1;
         else
            I := I + 1;
         end if;
      end loop;
      for C in 0 .. Cnt - 1 loop
         Work (Fb + C) :=
           (if Passes (Measure (X, Y, Work (Cb + C), F), Limits)
            then 0
            else 2);
      end loop;
      Select_Peaks (X, Y, Limits, Work, Cb, Fb, Cnt);
      Slot := 0;
      for C in 0 .. Cnt - 1 loop
         if Work (Fb + C) = 1 then
            Slot := Slot + 1;
         end if;
      end loop;
      if Peaks'Length < Slot then
         Result := Bad ("peaks", Too_Short);
         return;
      end if;
      Slot := 0;
      for C in 0 .. Cnt - 1 loop
         if Work (Fb + C) = 1 then
            Pk := Measure (X, Y, Work (Cb + C), F);
            Peaks (Peaks'First + Slot) := Pk;
            Slot := Slot + 1;
         end if;
      end loop;
      Result := (Ok => True, Value => Size (Slot));
   end Find_Peaks;

   function Check_Area (X, Y : Real_Array; Lo, Hi : Real) return Size_Result is
      R : constant Size_Result := Check_Curve (X, Y);
   begin
      if not R.Ok then
         return R;
      elsif not Is_Finite (Lo) or else Lo < Get (X, 0) or else Lo >= Hi then
         return Bad ("lo", "must be finite, at least x[0] and below hi");
      elsif not Is_Finite (Hi) or else Hi > Get (X, X'Length - 1) then
         return Bad ("hi", "must be finite and at most the last x");
      end if;
      return R;
   end Check_Area;

   function Alpha (Xa, Xb, P : Real) return Real
   is ((P - Xa) / (Xb - Xa));

   procedure Locate (X : Real_Array; P : Real; J : out Natural; A : out Real)
   is
   begin
      J := 0;
      A := 0.0;
      for K in 0 .. X'Length - 2 loop
         if P <= Get (X, K + 1) then
            J := K;
            A := Alpha (Get (X, K), Get (X, K + 1), P);
            return;
         end if;
      end loop;
   end Locate;

   procedure Segment_Weights
     (X : Real_Array; J : Natural; Lo, Hi : Real; Wl, Wr : out Real)
   is
      Xa, Xb, S, T, A, B, Half : Real;
   begin
      Wl := 0.0;
      Wr := 0.0;
      if J + 1 >= X'Length then
         return;
      end if;
      Xa := Get (X, J);
      Xb := Get (X, J + 1);
      S := (if Xa > Lo then Xa else Lo);
      T := (if Xb < Hi then Xb else Hi);
      if S >= T then
         return;
      end if;
      A := Alpha (Xa, Xb, S);
      B := Alpha (Xa, Xb, T);
      Half := (T - S) / 2.0;
      Wl := Half * (1.0 - A + 1.0 - B);
      Wr := Half * (A + B);
   end Segment_Weights;

   function Area_Value (X, Y : Real_Array; Lo, Hi : Real) return Real is
      Sum    : Real := 0.0;
      Wl, Wr : Real;
   begin
      for J in 0 .. Y'Length - 2 loop
         Segment_Weights (X, J, Lo, Hi, Wl, Wr);
         Sum := Sum + Wl * Get (Y, J) + Wr * Get (Y, J + 1);
      end loop;
      return Sum;
   end Area_Value;

   function Value_At (X, Y : Real_Array; P : Real) return Real is
      J : Natural;
      A : Real;
   begin
      Locate (X, P, J, A);
      return Get (Y, J) * (1.0 - A) + Get (Y, J + 1) * A;
   end Value_At;

   function Baseline_Value (X, Y : Real_Array; Lo, Hi : Real) return Real
   is ((Hi - Lo) * (Value_At (X, Y, Lo) + Value_At (X, Y, Hi)) / 2.0);

   function Peak_Area (X, Y : Real_Array; Lo, Hi : Real) return Value_Result is
      R : constant Size_Result := Check_Area (X, Y, Lo, Hi);
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      return Good (Area_Value (X, Y, Lo, Hi));
   end Peak_Area;

   function Peak_Area_Baseline
     (X, Y : Real_Array; Lo, Hi : Real) return Value_Result
   is
      R : constant Size_Result := Check_Area (X, Y, Lo, Hi);
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      return Good (Area_Value (X, Y, Lo, Hi) - Baseline_Value (X, Y, Lo, Hi));
   end Peak_Area_Baseline;

   function Std_Ok (S : Real_Array; N : Natural) return Boolean is
   begin
      if S'Length /= 1 and then S'Length /= N then
         return False;
      end if;
      for V of S loop
         if not (Is_Finite (V) and then V >= 0.0) then
            return False;
         end if;
      end loop;
      return True;
   end Std_Ok;

   function Area_Std
     (X, Std_Y : Real_Array; Lo, Hi : Real; Baseline : Boolean) return Real
   is
      Jl, Jh               : Natural;
      Al, Ah               : Real;
      Half                 : constant Real := (Hi - Lo) / 2.0;
      Var                  : Real := 0.0;
      W, S, Wl, Wr, Unused : Real;

      function Point (K, J : Natural; A : Real) return Real
      is (if K = J then 1.0 - A elsif K = J + 1 then A else 0.0);
   begin
      Locate (X, Lo, Jl, Al);
      Locate (X, Hi, Jh, Ah);
      for K in 0 .. X'Length - 1 loop
         Wr := 0.0;
         if K >= 1 then
            Segment_Weights (X, K - 1, Lo, Hi, Unused, Wr);
         end if;
         Segment_Weights (X, K, Lo, Hi, Wl, Unused);
         W := Wr + Wl;
         if Baseline then
            W := W - Half * (Point (K, Jl, Al) + Point (K, Jh, Ah));
         end if;
         S := (if Std_Y'Length = 1 then Get (Std_Y, 0) else Get (Std_Y, K));
         Var := Var + (W * S) * (W * S);
      end loop;
      return Ops.Sqrt (Var);
   end Area_Std;

   function Area_U
     (X, Y, Std_Y : Real_Array; Lo, Hi : Real; Baseline : Boolean)
      return Pair_Result
   is
      R    : constant Size_Result := Check_Area (X, Y, Lo, Hi);
      Area : Real;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      elsif not Std_Ok (Std_Y, X'Length) then
         return
           Bad_P
             ("std_y", "must hold 1 or y.len() finite values, not negative");
      end if;
      Area := Area_Value (X, Y, Lo, Hi);
      if Baseline then
         Area := Area - Baseline_Value (X, Y, Lo, Hi);
      end if;
      return
        (Ok      => True,
         Value   => Area,
         Std_Dev => Area_Std (X, Std_Y, Lo, Hi, Baseline));
   end Area_U;

   function Peak_Area_U
     (X, Y, Std_Y : Real_Array; Lo, Hi : Real) return Pair_Result
   is (Area_U (X, Y, Std_Y, Lo, Hi, False));

   function Peak_Area_Baseline_U
     (X, Y, Std_Y : Real_Array; Lo, Hi : Real) return Pair_Result
   is (Area_U (X, Y, Std_Y, Lo, Hi, True));

   function Pair_Name (A, B : Peak) return String is
   begin
      if A.Width <= 0.0
        or else not Is_Finite (A.Width)
        or else not Is_Finite (A.Position)
      then
         return "a";
      elsif B.Width <= 0.0
        or else not Is_Finite (B.Width)
        or else not Is_Finite (B.Position)
      then
         return "b";
      end if;
      return "";
   end Pair_Name;

   Pair_Reason : constant String :=
     "must have a finite position and a width above 0";

   function Resolution (A, B : Peak) return Real
   is (Ops.Abs_Of (B.Position - A.Position) / ((A.Width + B.Width) / 2.0));

   function Peak_Resolution (A, B : Peak) return Value_Result is
      Name : constant String := Pair_Name (A, B);
   begin
      if Name /= "" then
         return Bad_V (Name, Pair_Reason);
      end if;
      return Good (Resolution (A, B));
   end Peak_Resolution;

   function Peak_Resolution_U
     (A, B : Peak; Std_Position, Std_Width : Pair) return Pair_Result
   is
      Name              : constant String := Pair_Name (A, B);
      R, W, Dx, Dw, Var : Real;
   begin
      if Name /= "" then
         return Bad_P (Name, Pair_Reason);
      end if;
      for V of Std_Position loop
         if not (Is_Finite (V) and then V >= 0.0) then
            return Bad_P ("std_position", "must be finite and not negative");
         end if;
      end loop;
      for V of Std_Width loop
         if not (Is_Finite (V) and then V >= 0.0) then
            return Bad_P ("std_width", "must be finite and not negative");
         end if;
      end loop;
      R := Resolution (A, B);
      W := A.Width + B.Width;
      Dx := 2.0 / W;
      Dw := R / W;
      Var :=
        Dx
        * Dx
        * (Std_Position (0)
           * Std_Position (0)
           + Std_Position (1) * Std_Position (1))
        + Dw
          * Dw
          * (Std_Width (0) * Std_Width (0) + Std_Width (1) * Std_Width (1));
      return (Ok => True, Value => R, Std_Dev => Ops.Sqrt (Var));
   end Peak_Resolution_U;

   function Noise_Std (Y : Real_Array) return Value_Result is
      N             : Real;
      Sum, Mean, Ss : Real := 0.0;
   begin
      if Y'Length < 2 then
         return Bad_V ("y", "needs at least 2 samples");
      elsif not All_Finite (Y) then
         return Bad_V ("y", "must be finite");
      end if;
      N := Real (Y'Length);
      for V of Y loop
         Sum := Sum + V;
      end loop;
      Mean := Sum / N;
      for V of Y loop
         Ss := Ss + (V - Mean) * (V - Mean);
      end loop;
      return Good (Ops.Sqrt (Ss / (N - 1.0)));
   end Noise_Std;

   function Noise_Ok (Noise : Real) return Boolean
   is (Is_Finite (Noise) and then Noise > 0.0);

   function Peak_Snr (P : Peak; Noise : Real) return Value_Result is
   begin
      if not Noise_Ok (Noise) then
         return Bad_V ("noise", "must be finite and above 0");
      end if;
      return Good (P.Prominence / Noise);
   end Peak_Snr;

   function Peak_Snr_U
     (P : Peak; Noise, Std_Prominence, Std_Noise : Real) return Pair_Result
   is
      R, A, B : Real;
   begin
      if not Noise_Ok (Noise) then
         return Bad_P ("noise", "must be finite and above 0");
      elsif not (Is_Finite (Std_Prominence) and then Std_Prominence >= 0.0)
      then
         return Bad_P ("std_prominence", "must be finite and not negative");
      elsif not (Is_Finite (Std_Noise) and then Std_Noise >= 0.0) then
         return Bad_P ("std_noise", "must be finite and not negative");
      end if;
      R := P.Prominence / Noise;
      A := Std_Prominence / Noise;
      B := R * Std_Noise / Noise;
      return (Ok => True, Value => R, Std_Dev => Ops.Sqrt (A * A + B * B));
   end Peak_Snr_U;

end Ricemath_Conv.Peaks;
