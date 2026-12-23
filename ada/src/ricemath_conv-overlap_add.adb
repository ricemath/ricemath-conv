with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Overlap_Add is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   package F is new Ricemath_Conv.Fftconv (RT);

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Nan : Sample;
      with function "+" (A, B : Sample) return Sample is <>;
      with function Is_Finite (A : Sample) return Boolean is <>;
      with function From_Complex (A : Complex) return Sample is <>;
      with
        procedure Load
          (Dst : out Complex_Array; Src : Samples; Reverse_Conj : Boolean);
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
      Fs : constant Natural := Scratch'First;
      Ln : Natural;
   begin
      if not W.Ok then
         Result := (Ok => False, Failure => W.Failure);
         return;
      end if;
      L := Oa_Block_Len (Size (X'Length), Size (K'Length));
      if not L.Ok then
         Result := (Ok => False, Failure => L.Failure);
         return;
      end if;
      F.Split_Scratch (Scratch, L.Value, S);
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
         A     : Complex_Array renames Scratch (Fs .. Fs + Ln - 1);
         B     : Complex_Array renames Scratch (Fs + Ln .. Fs + 2 * Ln - 1);
         Tw    : Complex_Array renames
           Scratch (Fs + 2 * Ln .. Fs + 2 * Ln + Ln / 2 - 1);
         Inv   : constant Real := Ops.From_F64 (1.0 / Long_Float (Ln));
         P     : constant Natural := Ln - K'Length + 1;
         Start : constant Natural := Natural (W.Start);
         Count : constant Natural := Natural (W.Length);
         S0    : Natural := 0;
      begin
         Load (B, K, Correlate);
         F.Fft (B, Tw, False, S);
         for I in 0 .. Count - 1 loop
            Output (Output'First + I) := From_Complex (Zero);
         end loop;
         while S0 < X'Length loop
            declare
               Bl : constant Natural := Natural'Min (P, X'Length - S0);
            begin
               Load
                 (A, X (X'First + S0 .. X'First + S0 + Bl - 1), False);
               F.Fft (A, Tw, False, S);
               for I in A'Range loop
                  A (I) := A (I) * B (I - A'First + B'First);
               end loop;
               F.Fft (A, Tw, True, S);
               for I in 0 .. Bl + K'Length - 2 loop
                  declare
                     T : constant Natural := S0 + I;
                  begin
                     if T >= Start and then T - Start < Count then
                        Output (Output'First + T - Start) :=
                          Output (Output'First + T - Start)
                          + From_Complex (Scale (A (A'First + I), Inv));
                     end if;
                  end;
               end loop;
            end;
            S0 := S0 + P;
         end loop;
      end;
   end Run;

   procedure Run_Real is new Run (Real, Real_Array, Ops.NaN, Load => F.Load);

   procedure Run_Complex is new
     Run (Complex, Complex_Array, (Ops.NaN, Ops.NaN), Load => F.Load);

   procedure Oaconvolve
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Real (X, K, M, Output, Scratch, False, Result);
   end Oaconvolve;

   procedure Oaconvolve
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, M, Output, Scratch, False, Result);
   end Oaconvolve;

   procedure Oacorrelate
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Real (X, K, M, Output, Scratch, True, Result);
   end Oacorrelate;

   procedure Oacorrelate
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Run_Complex (X, K, M, Output, Scratch, True, Result);
   end Oacorrelate;

end Ricemath_Conv.Overlap_Add;
