with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Baseline is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   Sd_Reason : constant String :=
     "must hold 1 or y.len() finite values, not negative";

   Not_Pd : constant String :=
     "the penalized system is not positive definite in f64";

   Limit : constant Size := Size (Natural'Last);

   M      : constant := Max_Degree + 1;
   Stride : constant := M + 1;

   type Matrix is array (0 .. M * Stride - 1) of Long_Float;
   type Coeffs is array (0 .. M - 1) of Long_Float;

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Bad (Name, Reason : String) return Size_Result
   is (Fail (Invalid (Name, Reason)));

   function Count (N : Natural) return Size_Result
   is (Ok => True, Value => Size (N));

   function All_Finite (V : Real_Array) return Boolean is
   begin
      for S of V loop
         if not Is_Finite (S) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   function Check_XY
     (X, Y, Baseline, Corrected : Real_Array) return Size_Result is
   begin
      if X'Length = 0 then
         return Bad ("x", "must not be empty");
      elsif Y'Length /= X'Length then
         return Bad ("y", "must have the length of x");
      elsif not All_Finite (X) then
         return Bad ("x", "must be finite");
      elsif not All_Finite (Y) then
         return Bad ("y", "must be finite");
      elsif Baseline'Length < X'Length then
         return Bad ("baseline", Too_Short);
      elsif Corrected'Length < X'Length then
         return Bad ("corrected", Too_Short);
      elsif Size (X'Length) > Limit then
         return Fail (Too_Large);
      end if;
      return Count (X'Length);
   end Check_XY;

   procedure Finish (Y, Baseline : Real_Array; Corrected : in out Real_Array)
   is
   begin
      for I in 0 .. Y'Length - 1 loop
         Corrected (Corrected'First + I) :=
           Y (Y'First + I) - Baseline (Baseline'First + I);
      end loop;
   end Finish;

   function In_Span (V : Real; S : Span) return Boolean
   is (V >= S.Low and then V <= S.High);

   function Valid_Span (S : Span) return Boolean
   is (Is_Finite (S.Low) and then Is_Finite (S.High) and then S.Low <= S.High);

   procedure Baseline_Two_Ranges
     (X, Y                : Real_Array;
      Left, Right         : Span;
      Baseline, Corrected : in out Real_Array;
      Result              : out Size_Result)
   is
      Cnt, Sx, Sy, Mx, My, Sxx, Sxy, Slope, Dx : Long_Float := 0.0;
   begin
      Result := Check_XY (X, Y, Baseline, Corrected);
      if not Result.Ok then
         return;
      elsif not Valid_Span (Left) then
         Result := Bad ("left", "must be finite with low <= high");
         return;
      elsif not Valid_Span (Right) then
         Result := Bad ("right", "must be finite with low <= high");
         return;
      end if;
      for I in 0 .. X'Length - 1 loop
         declare
            Xv : constant Real := X (X'First + I);
         begin
            if In_Span (Xv, Left) or else In_Span (Xv, Right) then
               Cnt := Cnt + 1.0;
               Sx := Sx + Long_Float (Xv);
               Sy := Sy + Long_Float (Y (Y'First + I));
            end if;
         end;
      end loop;
      if Cnt < 2.0 then
         Result := Bad ("x", "needs at least 2 points in the two ranges");
         return;
      end if;
      Mx := Sx / Cnt;
      My := Sy / Cnt;
      for I in 0 .. X'Length - 1 loop
         declare
            Xv : constant Real := X (X'First + I);
         begin
            if In_Span (Xv, Left) or else In_Span (Xv, Right) then
               Dx := Long_Float (Xv) - Mx;
               Sxx := Sxx + Dx * Dx;
               Sxy := Sxy + Dx * (Long_Float (Y (Y'First + I)) - My);
            end if;
         end;
      end loop;
      if Sxx <= 0.0 then
         Result := Bad ("x", "needs two different x values in the ranges");
         return;
      end if;
      Slope := Sxy / Sxx;
      for I in 0 .. X'Length - 1 loop
         Baseline (Baseline'First + I) :=
           Real (My + Slope * (Long_Float (X (X'First + I)) - Mx));
      end loop;
      Finish (Y, Baseline, Corrected);
   end Baseline_Two_Ranges;

   procedure Cheb (T : Long_Float; Degree : Natural; Out_V : out Coeffs) is
      P0 : Long_Float := 1.0;
      P1 : Long_Float := T;
      Nx : Long_Float;
   begin
      Out_V := [others => 0.0];
      for K in 0 .. Degree loop
         if K = 0 then
            Out_V (K) := 1.0;
         elsif K = 1 then
            Out_V (K) := T;
         else
            Nx := 2.0 * T * P1 - P0;
            P0 := P1;
            P1 := Nx;
            Out_V (K) := Nx;
         end if;
      end loop;
   end Cheb;

   function Abs_F (V : Long_Float) return Long_Float
   is (if V < 0.0 then -V else V);

   --  The augmented normal equations; Clip is used when Use_Clip.
   procedure Normal_Equations
     (X, Y     : Real_Array;
      Clip     : Real_Array;
      Use_Clip : Boolean;
      Degree   : Natural;
      Lo, Hi   : Long_Float;
      G        : out Matrix)
   is
      Mm : constant Natural := Degree + 1;
      Tk : Coeffs;
      T  : Long_Float;
      V  : Long_Float;
   begin
      G := [others => 0.0];
      for I in 0 .. X'Length - 1 loop
         T := (2.0 * Long_Float (X (X'First + I)) - Lo - Hi) / (Hi - Lo);
         V := Long_Float (Y (Y'First + I));
         if Use_Clip then
            V := Long_Float'Min (V, Long_Float (Clip (Clip'First + I)));
         end if;
         Cheb (T, Degree, Tk);
         for K in 0 .. Mm - 1 loop
            for L in 0 .. Mm - 1 loop
               G (K * Stride + L) := G (K * Stride + L) + Tk (K) * Tk (L);
            end loop;
            G (K * Stride + Mm) := G (K * Stride + Mm) + Tk (K) * V;
         end loop;
      end loop;
   end Normal_Equations;

   procedure Solve_Normal
     (G        : in out Matrix;
      Mm       : Natural;
      N_Points : Natural;
      Coef     : out Coeffs;
      Ok       : out Boolean)
   is
      Floor     : constant Long_Float := 1.0e-12 * Long_Float (N_Points);
      Piv       : Natural;
      F, S, Tmp : Long_Float;
   begin
      Coef := [others => 0.0];
      Ok := True;
      for Col in 0 .. Mm - 1 loop
         Piv := Col;
         for R in Col + 1 .. Mm - 1 loop
            if Abs_F (G (R * Stride + Col)) > Abs_F (G (Piv * Stride + Col))
            then
               Piv := R;
            end if;
         end loop;
         if Abs_F (G (Piv * Stride + Col)) <= Floor then
            Ok := False;
            return;
         end if;
         for C in 0 .. Mm loop
            Tmp := G (Col * Stride + C);
            G (Col * Stride + C) := G (Piv * Stride + C);
            G (Piv * Stride + C) := Tmp;
         end loop;
         for R in Col + 1 .. Mm - 1 loop
            F := G (R * Stride + Col) / G (Col * Stride + Col);
            for C in Col .. Mm loop
               G (R * Stride + C) :=
                 G (R * Stride + C) + (-F * G (Col * Stride + C));
            end loop;
         end loop;
      end loop;
      for K in reverse 0 .. Mm - 1 loop
         S := G (K * Stride + Mm);
         for L in K + 1 .. Mm - 1 loop
            S := S - G (K * Stride + L) * Coef (L);
         end loop;
         Coef (K) := S / G (K * Stride + K);
      end loop;
   end Solve_Normal;

   procedure Baseline_Polynomial
     (X, Y                : Real_Array;
      Degree, Clips       : Size;
      Baseline, Corrected : in out Real_Array;
      Result              : out Size_Result)
   is
      Lo, Hi, S : Long_Float;
      G         : Matrix;
      Coef, Tk  : Coeffs;
      Ok        : Boolean;
      N, D      : Natural;
      Clip_Copy : Real_Array (0 .. X'Length - 1);
   begin
      Result := Check_XY (X, Y, Baseline, Corrected);
      if not Result.Ok then
         return;
      end if;
      N := X'Length;
      if Degree > Max_Degree or else Degree >= Size (N) then
         Result := Bad ("degree", "must be at most 8 and less than x.len()");
         return;
      elsif Clips > Limit then
         Result := Fail (Too_Large);
         return;
      end if;
      D := Natural (Degree);
      Lo := Long_Float (X (X'First));
      Hi := Lo;
      for V of X loop
         Lo := Long_Float'Min (Lo, Long_Float (V));
         Hi := Long_Float'Max (Hi, Long_Float (V));
      end loop;
      if Hi <= Lo then
         Result := Bad ("x", "needs at least two different values");
         return;
      end if;
      for Round in 0 .. Natural (Clips) loop
         if Round > 0 then
            for I in 0 .. N - 1 loop
               Clip_Copy (I) := Baseline (Baseline'First + I);
            end loop;
         end if;
         Normal_Equations (X, Y, Clip_Copy, Round > 0, D, Lo, Hi, G);
         Solve_Normal (G, D + 1, N, Coef, Ok);
         if not Ok then
            Result := Bad ("x", "too few different x values for the degree");
            return;
         end if;
         for I in 0 .. N - 1 loop
            Cheb
              ((2.0 * Long_Float (X (X'First + I)) - Lo - Hi) / (Hi - Lo),
               D,
               Tk);
            S := 0.0;
            for K in 0 .. D loop
               S := S + Coef (K) * Tk (K);
            end loop;
            Baseline (Baseline'First + I) := Real (S);
         end loop;
      end loop;
      Finish (Y, Baseline, Corrected);
   end Baseline_Polynomial;

   function Baseline_Asls_Work_Len (N : Size) return Size_Result is
   begin
      if N > Size'Last / 6 then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => N * 6);
   end Baseline_Asls_Work_Len;

   function Check_Asls
     (Y                   : Real_Array;
      Lambda, P           : Real;
      Max_Iter            : Size;
      Tol                 : Real;
      Baseline, Corrected : Real_Array;
      Work                : Work_Array) return Size_Result
   is
      N    : constant Natural := Y'Length;
      Need : Size_Result;
   begin
      if N < 3 then
         return Bad ("y", "needs at least 3 points");
      elsif not All_Finite (Y) then
         return Bad ("y", "must be finite");
      elsif not (Is_Finite (Lambda) and then Lambda > 0.0) then
         return Bad ("lambda", "must be finite and positive");
      elsif not (P > 0.0 and then P < 1.0) then
         return Bad ("p", "must be between 0 and 1, ends not included");
      elsif Max_Iter = 0 then
         return Bad ("max_iter", "must be at least 1");
      elsif not (Is_Finite (Tol) and then Tol >= 0.0) then
         return Bad ("tol", "must be finite and not negative");
      elsif Baseline'Length < N then
         return Bad ("baseline", Too_Short);
      elsif Corrected'Length < N then
         return Bad ("corrected", Too_Short);
      end if;
      Need := Baseline_Asls_Work_Len (Size (N));
      if not Need.Ok then
         return Need;
      elsif Size (Work'Length) < Need.Value then
         return Bad ("work", Too_Short);
      end if;
      return (Ok => True, Value => 0);
   end Check_Asls;

   procedure Asls_Solve
     (Y    : Real_Array;
      Lam  : Long_Float;
      Work : in out Work_Array;
      Ok   : out Boolean)
   is
      N                                          : constant Natural := Y'Length;
      D1, D2, L1, L2, Prev, D, A, C              : Long_Float;
      W                                          : constant Natural := Work'First;
      Dg                                         : constant Natural := Work'First + N;
      M1                                         : constant Natural := Work'First + 2 * N;
      M2                                         : constant Natural := Work'First + 3 * N;
      Z                                          : constant Natural := Work'First + 4 * N;
   begin
      Ok := True;
      --  The system W + lambda D^T D (lower bands) and W y.
      for I in 0 .. N - 1 loop
         Work (Dg + I) := 0.0;
         Work (M1 + I) := 0.0;
         Work (M2 + I) := 0.0;
      end loop;
      for R in 0 .. N - 3 loop
         Work (Dg + R) := Work (Dg + R) + 1.0;
         Work (Dg + R + 1) := Work (Dg + R + 1) + 4.0;
         Work (Dg + R + 2) := Work (Dg + R + 2) + 1.0;
         Work (M1 + R + 1) := Work (M1 + R + 1) + (-2.0);
         Work (M1 + R + 2) := Work (M1 + R + 2) + (-2.0);
         Work (M2 + R + 2) := Work (M2 + R + 2) + 1.0;
      end loop;
      for I in 0 .. N - 1 loop
         Work (Dg + I) := Work (Dg + I) * Lam + Work (W + I);
         Work (M1 + I) := Work (M1 + I) * Lam;
         Work (M2 + I) := Work (M2 + I) * Lam;
         Work (Z + I) := Work (W + I) * Long_Float (Y (Y'First + I));
      end loop;
      --  L D L^T factorization.
      for I in 0 .. N - 1 loop
         D1 := 0.0;
         D2 := 0.0;
         L1 := 0.0;
         L2 := 0.0;
         Prev := 0.0;
         if I >= 1 then
            D1 := Work (Dg + I - 1);
            Prev := Work (M1 + I - 1);
         end if;
         if I >= 2 then
            D2 := Work (Dg + I - 2);
            L2 := Work (M2 + I) / D2;
         end if;
         if I >= 1 then
            L1 := (Work (M1 + I) - L2 * D2 * Prev) / D1;
         end if;
         D := Work (Dg + I) - L1 * L1 * D1 - L2 * L2 * D2;
         if D <= 0.0 or else D /= D or else D > Long_Float'Last then
            Ok := False;
            return;
         end if;
         Work (M1 + I) := L1;
         Work (M2 + I) := L2;
         Work (Dg + I) := D;
      end loop;
      for I in 0 .. N - 1 loop
         A := 0.0;
         C := 0.0;
         if I >= 1 then
            A := Work (M1 + I) * Work (Z + I - 1);
         end if;
         if I >= 2 then
            C := Work (M2 + I) * Work (Z + I - 2);
         end if;
         Work (Z + I) := Work (Z + I) + (-(A + C));
      end loop;
      for I in 0 .. N - 1 loop
         Work (Z + I) := Work (Z + I) / Work (Dg + I);
      end loop;
      for I in reverse 0 .. N - 1 loop
         A := 0.0;
         C := 0.0;
         if I + 1 < N then
            A := Work (M1 + I + 1) * Work (Z + I + 1);
         end if;
         if I + 2 < N then
            C := Work (M2 + I + 2) * Work (Z + I + 2);
         end if;
         Work (Z + I) := Work (Z + I) + (-(A + C));
      end loop;
   end Asls_Solve;

   procedure Baseline_Asls
     (Y                   : Real_Array;
      Lambda, P           : Real;
      Max_Iter            : Size;
      Tol                 : Real;
      Baseline, Corrected : in out Real_Array;
      Work                : in out Work_Array;
      Result              : out Size_Result)
   is
      N                                                       :
        constant Natural := Y'Length;
      Pw                                                      :
        constant Long_Float := Long_Float (P);
      Lam                                                     :
        constant Long_Float := Long_Float (Lambda);
      Limit_V, Max_Abs, Change : Long_Float;
      Ok                       : Boolean;
      Done                                                    : Natural := 0;
      Converged                                               : Boolean :=
        False;
      --  Work layout: w, dg, m1, m2, z, zp (n values each).
      W                                                       :
        constant Natural := Work'First;
      Dg                                                      :
        constant Natural := Work'First + N;
      M1                                                      :
        constant Natural := Work'First + 2 * N;
      M2                                                      :
        constant Natural := Work'First + 3 * N;
      Z                                                       :
        constant Natural := Work'First + 4 * N;
      Zp                                                      :
        constant Natural := Work'First + 5 * N;
   begin
      Result := Check_Asls (Y, Lambda, P, Max_Iter, Tol, Baseline, Corrected, Work);
      if not Result.Ok then
         return;
      end if;
      Max_Abs := 0.0;
      for V of Y loop
         Max_Abs := Long_Float'Max (Max_Abs, Abs_F (Long_Float (V)));
      end loop;
      Limit_V := Long_Float (Tol) * Max_Abs;
      for I in 0 .. N - 1 loop
         Work (W + I) := 1.0;
         Work (Zp + I) := 0.0;
      end loop;
      while Size (Done) < Max_Iter and then not Converged loop
         Asls_Solve (Y, Lam, Work, Ok);
         if not Ok then
            Result :=
              (Ok      => False,
               Failure => (Kind => No_Value, Reason => To_Text (Not_Pd)));
            return;
         end if;
         Done := Done + 1;
         Change := 0.0;
         for I in 0 .. N - 1 loop
            Change :=
              Long_Float'Max (Change, Abs_F (Work (Z + I) - Work (Zp + I)));
         end loop;
         Converged := Done > 1 and then Change <= Limit_V;
         for I in 0 .. N - 1 loop
            Work (Zp + I) := Work (Z + I);
            if Long_Float (Y (Y'First + I)) > Work (Zp + I) then
               Work (W + I) := Pw;
            else
               Work (W + I) := 1.0 - Pw;
            end if;
         end loop;
      end loop;
      for I in 0 .. N - 1 loop
         Baseline (Baseline'First + I) := Real (Work (Zp + I));
      end loop;
      Finish (Y, Baseline, Corrected);
      if Converged then
         Result := Count (Done);
      else
         Result :=
           (Ok      => False,
            Failure =>
              (Kind   => No_Value,
               Reason => To_Text ("the weight iteration did not converge")));
      end if;
   end Baseline_Asls;

   function Check_Blank
     (Y, Blank : Real_Array; Scale : Real; Baseline, Corrected : Real_Array)
      return Size_Result is
   begin
      if Y'Length = 0 then
         return Bad ("y", "must not be empty");
      elsif Blank'Length /= Y'Length then
         return Bad ("blank", "must have the length of y");
      elsif not All_Finite (Y) then
         return Bad ("y", "must be finite");
      elsif not All_Finite (Blank) then
         return Bad ("blank", "must be finite");
      elsif not Is_Finite (Scale) then
         return Bad ("scale", "must be finite");
      elsif Baseline'Length < Y'Length then
         return Bad ("baseline", Too_Short);
      elsif Corrected'Length < Y'Length then
         return Bad ("corrected", Too_Short);
      elsif Size (Y'Length) > Limit then
         return Fail (Too_Large);
      end if;
      return Count (Y'Length);
   end Check_Blank;

   procedure Baseline_Blank
     (Y, Blank            : Real_Array;
      Scale               : Real;
      Baseline, Corrected : in out Real_Array;
      Result              : out Size_Result) is
   begin
      Result := Check_Blank (Y, Blank, Scale, Baseline, Corrected);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. Y'Length - 1 loop
         Baseline (Baseline'First + I) := Scale * Blank (Blank'First + I);
      end loop;
      Finish (Y, Baseline, Corrected);
   end Baseline_Blank;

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

   procedure Baseline_Blank_U
     (Y, Blank            : Real_Array;
      Scale               : Real;
      Std_Y, Std_Blank    : Real_Array;
      Baseline, Corrected : in out Real_Array;
      Out_Std             : in out Real_Array;
      Result              : out Size_Result)
   is
      function Pick (S : Real_Array; I : Natural) return Real
      is (if S'Length = 1 then S (S'First) else S (S'First + I));
   begin
      Result := Check_Blank (Y, Blank, Scale, Baseline, Corrected);
      if not Result.Ok then
         return;
      elsif not Std_Ok (Std_Y, Y'Length) then
         Result := Bad ("std_y", Sd_Reason);
         return;
      elsif not Std_Ok (Std_Blank, Y'Length) then
         Result := Bad ("std_blank", Sd_Reason);
         return;
      elsif Out_Std'Length < Y'Length then
         Result := Bad ("out_std", Too_Short);
         return;
      end if;
      Baseline_Blank (Y, Blank, Scale, Baseline, Corrected, Result);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. Y'Length - 1 loop
         Out_Std (Out_Std'First + I) :=
           Ops.Hypot (Pick (Std_Y, I), Scale * Pick (Std_Blank, I));
      end loop;
   end Baseline_Blank_U;

end Ricemath_Conv.Baseline;
