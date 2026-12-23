with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Fftconv is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   package Trig is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Tau : constant Long_Float := 2.0 * Ada.Numerics.Pi;

   procedure Twiddles (W : in out RT.Complex_Array) is
      N : constant Long_Float := Long_Float (W'Length) * 2.0;
   begin
      for J in W'Range loop
         declare
            T : constant Long_Float :=
              Tau * (Long_Float (J - W'First) / N);
         begin
            W (J) :=
              (Re => Ops.From_F64 (Trig.Cos (T)),
               Im => Ops.From_F64 (-Trig.Sin (T)));
         end;
      end loop;
   end Twiddles;

   --  The bit reversal of I over Bits bits.
   function Reverse_Bits (I : Natural; Bits : Natural) return Natural is
      V : Natural := I;
      R : Natural := 0;
   begin
      for B in 1 .. Bits loop
         R := R * 2 + V mod 2;
         V := V / 2;
      end loop;
      return R;
   end Reverse_Bits;

   procedure Fft
     (Data    : in out RT.Complex_Array;
      W       : RT.Complex_Array;
      Inverse : Boolean;
      Result  : out Status)
   is
      N    : constant Natural := Data'Length;
      F    : constant Natural := Data'First;
      Bits : Natural := 0;
      M    : Natural := 2;
   begin
      if N = 0 or else (Size (N) and (Size (N) - 1)) /= 0 then
         Result :=
           (Ok => False,
            Failure =>
              Invalid ("data", "the FFT length must be a power of two"));
         return;
      elsif W'Length /= N / 2 then
         Result :=
           (Ok => False,
            Failure =>
              Invalid ("w", "the twiddle table must have n / 2 values"));
         return;
      end if;
      Result := (Ok => True);
      if N = 1 then
         return;
      end if;
      while 2**Bits < N loop
         Bits := Bits + 1;
      end loop;
      for I in 0 .. N - 1 loop
         declare
            R : constant Natural := Reverse_Bits (I, Bits);
            T : Complex;
         begin
            if I < R then
               T := Data (F + I);
               Data (F + I) := Data (F + R);
               Data (F + R) := T;
            end if;
         end;
      end loop;
      while M <= N loop
         declare
            Half   : constant Natural := M / 2;
            Stride : constant Natural := N / M;
            Block  : Natural := 0;
         begin
            while Block < N loop
               for J in 0 .. Half - 1 loop
                  declare
                     Wt : constant Complex := W (W'First + J * Stride);
                     T  : constant Complex :=
                       (if Inverse then Conj (Wt) else Wt);
                     Lo : constant Natural := F + Block + J;
                     P  : constant Complex := Data (Lo + Half) * T;
                     A  : constant Complex := Data (Lo);
                  begin
                     Data (Lo) := A + P;
                     Data (Lo + Half) := A - P;
                  end;
               end loop;
               Block := Block + M;
            end loop;
         end;
         M := M * 2;
      end loop;
   end Fft;

   procedure Split_Scratch
     (Scratch : in out RT.Complex_Array;
      N       : Modes.Size;
      Result  : out Status) is
   begin
      if Size (Scratch'Length) < 2 * N + N / 2 then
         Result :=
           (Ok      => False,
            Failure =>
              Invalid
                ("scratch", "the slice is too short (see the length helper)"));
         return;
      end if;
      declare
         First : constant Natural := Scratch'First + Natural (2 * N);
      begin
         Twiddles (Scratch (First .. First + Natural (N / 2) - 1));
      end;
      Result := (Ok => True);
   end Split_Scratch;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Nan : Sample;
      with function Conj (A : Sample) return Sample is <>;
      with function Is_Finite (A : Sample) return Boolean is <>;
      with function To_Complex (A : Sample) return Complex is <>;
      with function From_Complex (A : Complex) return Sample is <>;
   procedure Load_Of
     (Dst          : out Complex_Array;
      Src          : Samples;
      Reverse_Conj : Boolean);

   procedure Load_Of
     (Dst          : out Complex_Array;
      Src          : Samples;
      Reverse_Conj : Boolean) is
   begin
      for I in Dst'Range loop
         declare
            J : constant Natural := I - Dst'First;
         begin
            if J >= Src'Length then
               Dst (I) := Zero;
            elsif Reverse_Conj then
               Dst (I) := To_Complex (Conj (Src (Src'Last - J)));
            else
               Dst (I) := To_Complex (Src (Src'First + J));
            end if;
         end;
      end loop;
   end Load_Of;

   procedure Load_Real is new Load_Of (Real, Real_Array, 0.0);

   procedure Load_Complex is new Load_Of (Complex, Complex_Array, Zero);

   procedure Load
     (Dst          : out RT.Complex_Array;
      Src          : RT.Real_Array;
      Reverse_Conj : Boolean) is
   begin
      Load_Real (Dst, Src, Reverse_Conj);
   end Load;

   procedure Load
     (Dst          : out RT.Complex_Array;
      Src          : RT.Complex_Array;
      Reverse_Conj : Boolean) is
   begin
      Load_Complex (Dst, Src, Reverse_Conj);
   end Load;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Nan : Sample;
      with function Is_Finite (A : Sample) return Boolean is <>;
      with function From_Complex (A : Complex) return Sample is <>;
      with
        procedure Load
          (Dst          : out Complex_Array;
           Src          : Samples;
           Reverse_Conj : Boolean) is <>;
   procedure Run
     (X, K      : Samples;
      M         : Mode;
      Output    : in out Samples;
      Scratch   : in out Complex_Array;
      Correlate : Boolean;
      Result    : out Size_Result);

   procedure Run
     (X, K      : Samples;
      M         : Mode;
      Output    : in out Samples;
      Scratch   : in out Complex_Array;
      Correlate : Boolean;
      Result    : out Size_Result)
   is
      W  : constant Window_Result :=
        Check_Linear
          (Size (X'Length), Size (K'Length), M, Size (Output'Length));
      L  : Size_Result;
      S  : Status;
      F  : constant Natural := Scratch'First;
      Ln : Natural;
   begin
      if not W.Ok then
         Result := (Ok => False, Failure => W.Failure);
         return;
      end if;
      L := Fft_Len (Size (X'Length), Size (K'Length));
      if not L.Ok then
         Result := (Ok => False, Failure => L.Failure);
         return;
      end if;
      Split_Scratch (Scratch, L.Value, S);
      if not S.Ok then
         Result := (Ok => False, Failure => S.Failure);
         return;
      end if;
      Ln := Natural (L.Value);
      Result := (Ok => True, Value => W.Length);
      if not (for all V of X => Is_Finite (V))
        or else not (for all V of K => Is_Finite (V))
      then
         for I in 0 .. Natural (W.Length) - 1 loop
            Output (Output'First + I) := Nan;
         end loop;
         return;
      end if;
      declare
         A   : Complex_Array renames Scratch (F .. F + Ln - 1);
         B   : Complex_Array renames Scratch (F + Ln .. F + 2 * Ln - 1);
         Tw  : Complex_Array renames
           Scratch (F + 2 * Ln .. F + 2 * Ln + Ln / 2 - 1);
         Inv : constant Real := Ops.From_F64 (1.0 / Long_Float (Ln));
      begin
         Load (A, X, False);
         Load (B, K, Correlate);
         Fft (A, Tw, False, S);
         Fft (B, Tw, False, S);
         for I in A'Range loop
            A (I) := A (I) * B (I - A'First + B'First);
         end loop;
         Fft (A, Tw, True, S);
         for I in 0 .. Natural (W.Length) - 1 loop
            Output (Output'First + I) :=
              From_Complex (Scale (A (A'First + Natural (W.Start) + I), Inv));
         end loop;
      end;
   end Run;

   procedure Run_Real is new Run (Real, Real_Array, Ops.NaN);

   procedure Run_Complex is new Run (Complex, Complex_Array, (Ops.NaN, Ops.NaN));

   procedure Fftconvolve
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Real (X, K, M, Output, Scratch, False, Result);
   end Fftconvolve;

   procedure Fftconvolve
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, M, Output, Scratch, False, Result);
   end Fftconvolve;

   procedure Fftcorrelate
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Real (X, K, M, Output, Scratch, True, Result);
   end Fftcorrelate;

   procedure Fftcorrelate
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, M, Output, Scratch, True, Result);
   end Fftcorrelate;

end Ricemath_Conv.Fftconv;
