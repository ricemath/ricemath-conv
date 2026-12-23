with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Volume is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   --  A * B, with Ok False when the product does not fit in 64 bits.
   function Mul (A, B : Size; Ok : out Boolean) return Size is
      P : constant Size := A * B;
   begin
      Ok := A = 0 or else P / A = B;
      return P;
   end Mul;

   function Product (S : Shape; Ok : out Boolean) return Size is
      Ok1, Ok2 : Boolean;
      P        : constant Size := Mul (S (1), S (2), Ok1);
      Q        : constant Size := Mul (P, S (3), Ok2);
   begin
      Ok := Ok1 and then Ok2;
      return Q;
   end Product;

   --  The shape must be nonzero on each axis and multiply to the length.
   function Check_Shape (Name : String; S : Shape; Len : Size) return Status is
      Ok : Boolean;
      P  : constant Size := Product (S, Ok);
   begin
      if S (1) = 0
        or else S (2) = 0
        or else S (3) = 0
        or else not Ok
        or else P /= Len
      then
         return
           (Ok      => False,
            Failure =>
              Invalid (Name, "dimensions must multiply to the slice length"));
      end if;
      return (Ok => True);
   end Check_Shape;

   --  The first output on an axis for a kernel of nk samples.
   function Start (M : Mode; Nk : Size) return Size
   is (case M is
         when Full  => 0,
         when Same  => (Nk - 1) / 2,
         when Valid => Nk - 1);

   function Source
     (T, J, N : Size; Wrap : Boolean; Ok : out Boolean) return Size is
   begin
      Ok := True;
      if Wrap then
         return (T + N - J mod N) mod N;
      elsif T >= J and then T - J < N then
         return T - J;
      end if;
      Ok := False;
      return 0;
   end Source;

   type Axis_Lens is array (1 .. 3) of Size;

   --  The output length of each axis. The reason of an error of the
   --  mode rule is reported for the argument k.
   procedure Out_Shape
     (S, K_Shape : Shape; M : Mode; O : out Axis_Lens; St : out Status) is
   begin
      O := [others => 0];
      St := (Ok => True);
      for A in 1 .. 3 loop
         declare
            R : constant Size_Result := Output_Len (S (A), K_Shape (A), M);
         begin
            if not R.Ok then
               St :=
                 (Ok      => False,
                  Failure =>
                    (if R.Failure.Kind = Invalid_Input
                     then Invalid ("k", Image (R.Failure.Reason))
                     else R.Failure));
               return;
            end if;
            O (A) := R.Value;
         end;
      end loop;
   end Out_Shape;

   function Output_Len_3d (S, K_Shape : Shape; M : Mode) return Size_Result is
      O  : Axis_Lens;
      Ok : Boolean;
      P  : Size;
   begin
      for A in 1 .. 3 loop
         declare
            R : constant Size_Result := Output_Len (S (A), K_Shape (A), M);
         begin
            if not R.Ok then
               return R;
            end if;
            O (A) := R.Value;
         end;
      end loop;
      P := Product (Shape (O), Ok);
      if not Ok then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => P);
   end Output_Len_3d;

   function U3_Work_Len (S, K_Shape : Shape; M : Mode) return Size_Result is
      Ok1, Ok2 : Boolean;
      Nx       : constant Size := Product (S, Ok1);
      Nk       : constant Size := Product (K_Shape, Ok2);
      R        : constant Size_Result := Output_Len_3d (S, K_Shape, M);
   begin
      if not R.Ok then
         return R;
      elsif not (Ok1 and then Ok2)
        or else Nx > Size'Last / 4
        or else Nk > Size'Last / 4
        or else R.Value > Size'Last / 2
      then
         return Fail (Too_Large);
      end if;
      return (Ok => True, Value => 2 * Nx + 2 * Nk + R.Value);
   end U3_Work_Len;

   --  Both directions for real and complex samples.
   generic
      type Elem is private;
      type Elem_Array is array (Natural range <>) of Elem;
      Zero : Elem;
      with function "+" (A, B : Elem) return Elem is <>;
      with function "*" (A, B : Elem) return Elem is <>;
   procedure Run_Volume
     (X      : Elem_Array;
      Sx     : Shape;
      K      : Elem_Array;
      Sk     : Shape;
      M      : Mode;
      Wrap   : Boolean;
      Output : in out Elem_Array;
      Result : out Size_Result);

   procedure Run_Volume
     (X      : Elem_Array;
      Sx     : Shape;
      K      : Elem_Array;
      Sk     : Shape;
      M      : Mode;
      Wrap   : Boolean;
      Output : in out Elem_Array;
      Result : out Size_Result)
   is
      O     : Axis_Lens := [others => 0];
      Total : Size;
      St    : Status;

      function Flat (I, J, L : Size; S : Shape) return Natural
      is (Natural ((I * S (2) + J) * S (3) + L));

      --  The sum at output index T (full-output coordinates).
      function Point (T : Axis_Lens) return Elem is
         Acc           : Elem := Zero;
         Ok0, Ok1, Ok2 : Boolean;
         I0, I1, I2    : Size;
      begin
         for J0 in 0 .. Sk (1) - 1 loop
            I0 := Source (T (1), J0, Sx (1), Wrap, Ok0);
            if Ok0 then
               for J1 in 0 .. Sk (2) - 1 loop
                  I1 := Source (T (2), J1, Sx (2), Wrap, Ok1);
                  if Ok1 then
                     for J2 in 0 .. Sk (3) - 1 loop
                        I2 := Source (T (3), J2, Sx (3), Wrap, Ok2);
                        if Ok2 then
                           Acc :=
                             Acc
                             + K (K'First + Flat (J0, J1, J2, Sk))
                               * X (X'First + Flat (I0, I1, I2, Sx));
                        end if;
                     end loop;
                  end if;
               end loop;
            end if;
         end loop;
         return Acc;
      end Point;
   begin
      if X'Length = 0 then
         Result := Fail (Invalid ("x", "must not be empty"));
         return;
      end if;
      St := Check_Shape ("shape", Sx, Size (X'Length));
      if St.Ok and then K'Length = 0 then
         St := (Ok => False, Failure => Invalid ("k", "must not be empty"));
      end if;
      if St.Ok then
         St := Check_Shape ("k_shape", Sk, Size (K'Length));
      end if;
      if not St.Ok then
         Result := Fail (St.Failure);
         return;
      end if;
      if Wrap then
         if Sk (1) > Sx (1) or else Sk (2) > Sx (2) or else Sk (3) > Sx (3)
         then
            Result :=
              Fail
                (Invalid
                   ("k_shape", "must not be longer than shape on any axis"));
            return;
         end if;
         O := Axis_Lens (Sx);
         Total := Size (X'Length);
      else
         Out_Shape (Sx, Sk, M, O, St);
         if not St.Ok then
            Result := Fail (St.Failure);
            return;
         end if;
         Result := Output_Len_3d (Sx, Sk, M);
         if not Result.Ok then
            return;
         end if;
         Total := Result.Value;
      end if;
      if Size (Output'Length) < Total then
         Result := Fail (Invalid ("out", Too_Short));
         return;
      end if;
      for Idx in 0 .. Total - 1 loop
         declare
            T : constant Axis_Lens :=
              [Idx / (O (2) * O (3)) + (if Wrap then 0 else Start (M, Sk (1))),
               Idx / O (3) mod O (2) + (if Wrap then 0 else Start (M, Sk (2))),
               Idx mod O (3) + (if Wrap then 0 else Start (M, Sk (3)))];
         begin
            Output (Output'First + Natural (Idx)) := Point (T);
         end;
      end loop;
      Result := (Ok => True, Value => Total);
   end Run_Volume;

   procedure Run_Real is new Run_Volume (Real, Real_Array, 0.0);

   procedure Run_Complex is new Run_Volume (Complex, Complex_Array, Zero);

   procedure Convolve_3d
     (X      : Real_Array;
      Sx     : Shape;
      K      : Real_Array;
      Sk     : Shape;
      M      : Mode;
      Output : in out Real_Array;
      Result : out Size_Result) is
   begin
      Run_Real (X, Sx, K, Sk, M, False, Output, Result);
   end Convolve_3d;

   procedure Convolve_3d
     (X      : Complex_Array;
      Sx     : Shape;
      K      : Complex_Array;
      Sk     : Shape;
      M      : Mode;
      Output : in out Complex_Array;
      Result : out Size_Result) is
   begin
      Run_Complex (X, Sx, K, Sk, M, False, Output, Result);
   end Convolve_3d;

   procedure Circular_Convolve_3d
     (X      : Real_Array;
      Sx     : Shape;
      K      : Real_Array;
      Sk     : Shape;
      Output : in out Real_Array;
      Result : out Size_Result) is
   begin
      Run_Real (X, Sx, K, Sk, Full, True, Output, Result);
   end Circular_Convolve_3d;

   procedure Circular_Convolve_3d
     (X      : Complex_Array;
      Sx     : Shape;
      K      : Complex_Array;
      Sk     : Shape;
      Output : in out Complex_Array;
      Result : out Size_Result) is
   begin
      Run_Complex (X, Sx, K, Sk, Full, True, Output, Result);
   end Circular_Convolve_3d;

   function Check_Sd
     (Name : String; Sd : Real_Array; N : Natural) return Status is
   begin
      if Sd'Length /= 1 and then Sd'Length /= N then
         return
           (Ok      => False,
            Failure =>
              Invalid (Name, "needs one value or one value for each sample"));
      end if;
      for V of Sd loop
         if not Is_Finite (V) or else V < 0.0 then
            return
              (Ok      => False,
               Failure =>
                 Invalid (Name, "values must be finite and not negative"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Sd;

   function Sd_At (Sd : Real_Array; I : Natural) return Real
   is (if Sd'Length = 1 then Sd (Sd'First) else Sd (Sd'First + I));

   function Clamp_Sqrt (V : Real) return Real
   is (if V > 0.0 then Ops.Sqrt (V) else 0.0);

   procedure Convolve_3d_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      Sx, Sk                   : Shape;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Result                   : out Size_Result)
   is
      Nx : constant Natural := X'Length;
      Nk : constant Natural := K'Length;
      F  : constant Natural := Work'First;
      St : Status;
      N  : Natural;
   begin
      Convolve_3d (X, Sx, K, Sk, M, Output, Result);
      if not Result.Ok then
         return;
      end if;
      N := Natural (Result.Value);
      St := Check_Sd ("std_dev", Std_Dev, Nx);
      if St.Ok then
         St := Check_Sd ("std_dev_k", Std_Dev_K, Nk);
      end if;
      if not St.Ok then
         Result := Fail (St.Failure);
         return;
      elsif Out_Std'Length < N then
         Result := Fail (Invalid ("out_std", Too_Short));
         return;
      elsif Work'Length < 2 * Nx + 2 * Nk + N then
         Result := Fail (Invalid ("work", Too_Short));
         return;
      end if;
      declare
         A1 : Real_Array renames Work (F .. F + Nx - 1);
         A2 : Real_Array renames Work (F + Nx .. F + 2 * Nx - 1);
         B1 : Real_Array renames Work (F + 2 * Nx .. F + 2 * Nx + Nk - 1);
         B2 : Real_Array renames
           Work (F + 2 * Nx + Nk .. F + 2 * Nx + 2 * Nk - 1);
         T  : Real_Array renames
           Work (F + 2 * Nx + 2 * Nk .. F + 2 * Nx + 2 * Nk + N - 1);
      begin
         for I in 0 .. Nx - 1 loop
            A1 (A1'First + I) := Sd_At (Std_Dev, I) * Sd_At (Std_Dev, I);
            A2 (A2'First + I) := X (X'First + I) * X (X'First + I);
         end loop;
         for I in 0 .. Nk - 1 loop
            B2 (B2'First + I) := Sd_At (Std_Dev_K, I) * Sd_At (Std_Dev_K, I);
            B1 (B1'First + I) :=
              K (K'First + I)
              * K (K'First + I)
              + Sd_At (Std_Dev_K, I) * Sd_At (Std_Dev_K, I);
         end loop;
         Convolve_3d (A1, Sx, B1, Sk, M, T, Result);
         if not Result.Ok then
            return;
         end if;
         Convolve_3d (A2, Sx, B2, Sk, M, Out_Std, Result);
         if not Result.Ok then
            return;
         end if;
         for I in 0 .. N - 1 loop
            Out_Std (Out_Std'First + I) :=
              Clamp_Sqrt (Out_Std (Out_Std'First + I) + T (T'First + I));
         end loop;
      end;
      Result := (Ok => True, Value => Size (N));
   end Convolve_3d_U;

end Ricemath_Conv.Volume;
