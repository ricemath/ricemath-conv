package body Ricemath_Conv.Direct_Sums is

   use Modes;
   use RT;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Zero : Sample;
      with function "+" (A, B : Sample) return Sample is <>;
      with function "*" (A, B : Sample) return Sample is <>;
      with function Conj (A : Sample) return Sample is <>;
   procedure Run
     (X, K      : Samples;
      M         : Mode;
      Output    : in out Samples;
      Correlate : Boolean;
      Result    : out Size_Result);

   --  The direct sums. Correlate uses the kernel conj (k (nk - 1 - j)).
   procedure Run
     (X, K      : Samples;
      M         : Mode;
      Output    : in out Samples;
      Correlate : Boolean;
      Result    : out Size_Result)
   is
      Nx : constant Size := Size (X'Length);
      Nk : constant Size := Size (K'Length);
      W  : constant Window_Result :=
        Check_Linear (Nx, Nk, M, Size (Output'Length));

      function Sum (T : Size) return Sample is
         Jlo : constant Size := (if T >= Nx then T - (Nx - 1) else 0);
         Jhi : constant Size := Size'Min (T, Nk - 1);
         Acc : Sample := Zero;
      begin
         for J in Jlo .. Jhi loop
            if Correlate then
               Acc :=
                 Acc
                 + Conj (K (K'First + Natural (Nk - 1 - J)))
                   * X (X'First + Natural (T - J));
            else
               Acc :=
                 Acc
                 + K (K'First + Natural (J)) * X (X'First + Natural (T - J));
            end if;
         end loop;
         return Acc;
      end Sum;
   begin
      if not W.Ok then
         Result := (Ok => False, Failure => W.Failure);
         return;
      end if;
      for I in 0 .. W.Length - 1 loop
         Output (Output'First + Natural (I)) := Sum (W.Start + I);
      end loop;
      Result := (Ok => True, Value => W.Length);
   end Run;

   procedure Run_Real is new Run (Real, Real_Array, 0.0);

   procedure Run_Complex is new Run (Complex, Complex_Array, Zero);

   procedure Convolve
     (X, K   : RT.Real_Array;
      M      : Mode;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Real (X, K, M, Output, False, Result);
   end Convolve;

   procedure Convolve
     (X, K   : RT.Complex_Array;
      M      : Mode;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, M, Output, False, Result);
   end Convolve;

   procedure Correlate
     (X, K   : RT.Real_Array;
      M      : Mode;
      Output : in out RT.Real_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Real (X, K, M, Output, True, Result);
   end Correlate;

   procedure Correlate
     (X, K   : RT.Complex_Array;
      M      : Mode;
      Output : in out RT.Complex_Array;
      Result : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, M, Output, True, Result);
   end Correlate;

end Ricemath_Conv.Direct_Sums;
