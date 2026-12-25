package body Ricemath_Conv.Circular is

   use Modes;
   use RT;

   function Fail (Name, Reason : String) return Size_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   --  The checks of the 1-d functions, in the Rust order.
   function Check (Nx, Nk, Nout : Size) return Size_Result is
   begin
      if Nx = 0 then
         return Fail ("x", "must not be empty");
      elsif Nk = 0 then
         return Fail ("k", "must not be empty");
      elsif Nk > Nx then
         return Fail ("k", "must not be longer than x");
      elsif Nout < Nx then
         return Fail ("out", Too_Short);
      end if;
      return (Ok => True, Value => Nx);
   end Check;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Zero : Sample;
      with function "+" (A, B : Sample) return Sample is <>;
      with function "*" (A, B : Sample) return Sample is <>;
      with function Conj (A : Sample) return Sample is <>;
   procedure Run
     (X, K      : Samples;
      Output    : in out Samples;
      Correlate : Boolean;
      Result    : out Size_Result);

   procedure Run
     (X, K      : Samples;
      Output    : in out Samples;
      Correlate : Boolean;
      Result    : out Size_Result)
   is
      N : constant Size := Size (X'Length);
      C : constant Size_Result :=
        Check (N, Size (K'Length), Size (Output'Length));
   begin
      Result := C;
      if not C.Ok then
         return;
      end if;
      for T in 0 .. N - 1 loop
         declare
            Acc : Sample := Zero;
         begin
            for J in 0 .. Size (K'Length) - 1 loop
               if Correlate then
                  Acc :=
                    Acc
                    + Conj (K (K'First + Natural (J)))
                      * X (X'First + Natural ((T + J) mod N));
               else
                  Acc :=
                    Acc
                    + K (K'First + Natural (J))
                      * X (X'First + Natural ((T + N - J) mod N));
               end if;
            end loop;
            Output (Output'First + Natural (T)) := Acc;
         end;
      end loop;
   end Run;

   --  The index of position Pos moved by Offset on a ring of Len values.
   function Wrap (Pos, Offset, Len : Size; Forward : Boolean) return Size is
      Shift : constant Size := (if Forward then Len - Offset else Offset);
   begin
      return (if Pos >= Shift then Pos - Shift else Len - (Shift - Pos));
   end Wrap;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Zero : Sample;
      with function "+" (A, B : Sample) return Sample is <>;
      with function "*" (A, B : Sample) return Sample is <>;
      with function Conj (A : Sample) return Sample is <>;
   procedure Run_2d
     (X         : Samples;
      Rows      : Size;
      K         : Samples;
      K_Rows    : Size;
      Output    : in out Samples;
      Correlate : Boolean;
      Result    : out Size_Result);

   procedure Run_2d
     (X         : Samples;
      Rows      : Size;
      K         : Samples;
      K_Rows    : Size;
      Output    : in out Samples;
      Correlate : Boolean;
      Result    : out Size_Result)
   is
      Nx     : constant Size := Size (X'Length);
      Nk     : constant Size := Size (K'Length);
      Cols   : Size;
      K_Cols : Size;

      function Term (T, J : Size) return Sample is
         R : constant Size := Wrap (T / Cols, J / K_Cols, Rows, Correlate);
         C : constant Size := Wrap (T mod Cols, J mod K_Cols, Cols, Correlate);
         A : constant Sample := K (K'First + Natural (J));
      begin
         return
           (if Correlate then Conj (A) else A)
           * X (X'First + Natural (R * Cols + C));
      end Term;
   begin
      if Nx = 0 then
         Result := Fail ("x", "must not be empty");
      elsif Rows = 0 or else Nx mod Rows /= 0 then
         Result := Fail ("rows", "must be positive and divide x.len()");
      elsif Nk = 0 then
         Result := Fail ("k", "must not be empty");
      elsif K_Rows = 0 or else Nk mod K_Rows /= 0 then
         Result := Fail ("k_rows", "must be positive and divide k.len()");
      else
         Cols := Nx / Rows;
         K_Cols := Nk / K_Rows;
         if K_Rows > Rows or else K_Cols > Cols then
            Result := Fail ("k", "kernel exceeds signal shape");
         elsif Size (Output'Length) < Nx then
            Result := Fail ("out", Too_Short);
         else
            for T in 0 .. Nx - 1 loop
               declare
                  Acc : Sample := Zero;
               begin
                  for J in 0 .. Nk - 1 loop
                     Acc := Acc + Term (T, J);
                  end loop;
                  Output (Output'First + Natural (T)) := Acc;
               end;
            end loop;
            Result := (Ok => True, Value => Nx);
         end if;
      end if;
   end Run_2d;

   procedure Run_Real is new Run (Real, Real_Array, 0.0);

   procedure Run_Complex is new Run (Complex, Complex_Array, Zero);

   procedure Run_2d_Real is new Run_2d (Real, Real_Array, 0.0);

   procedure Run_2d_Complex is new Run_2d (Complex, Complex_Array, Zero);

   procedure Circular_Convolve
     (X, K   : RT.Real_Array;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Real (X, K, Output, False, Result);
   end Circular_Convolve;

   procedure Circular_Convolve
     (X, K   : RT.Complex_Array;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, Output, False, Result);
   end Circular_Convolve;

   procedure Circular_Correlate
     (X, K   : RT.Real_Array;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Real (X, K, Output, True, Result);
   end Circular_Correlate;

   procedure Circular_Correlate
     (X, K   : RT.Complex_Array;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, Output, True, Result);
   end Circular_Correlate;

   procedure Circular_Convolve_2d
     (X      : RT.Real_Array;
      Rows   : Modes.Size;
      K      : RT.Real_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_2d_Real (X, Rows, K, K_Rows, Output, False, Result);
   end Circular_Convolve_2d;

   procedure Circular_Convolve_2d
     (X      : RT.Complex_Array;
      Rows   : Modes.Size;
      K      : RT.Complex_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_2d_Complex (X, Rows, K, K_Rows, Output, False, Result);
   end Circular_Convolve_2d;

   procedure Circular_Correlate_2d
     (X      : RT.Real_Array;
      Rows   : Modes.Size;
      K      : RT.Real_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_2d_Real (X, Rows, K, K_Rows, Output, True, Result);
   end Circular_Correlate_2d;

   procedure Circular_Correlate_2d
     (X      : RT.Complex_Array;
      Rows   : Modes.Size;
      K      : RT.Complex_Array;
      K_Rows : Modes.Size;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_2d_Complex (X, Rows, K, K_Rows, Output, True, Result);
   end Circular_Correlate_2d;

end Ricemath_Conv.Circular;

procedure Zz_Probe is
   I : Integer := 0;
begin
   <<Top>> I := I + 1;
   if I < 3 then goto Top; end if;
end Zz_Probe;
