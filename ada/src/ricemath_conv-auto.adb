with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Methods;
with Ricemath_Conv.Overlap_Blocks;

package body Ricemath_Conv.Auto is

   use Modes;
   use RT;

   package D is new Ricemath_Conv.Direct_Sums (RT);
   package F is new Ricemath_Conv.Fftconv (RT);
   package O is new Ricemath_Conv.Overlap_Blocks (RT);

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Too_Short (Name : String) return Error
   is (Invalid (Name, "the slice is too short (see the length helper)"));

   function Empty (Name : String) return Error
   is (Invalid (Name, "must not be empty"));

   procedure Check_Axis_Args
     (X_Len  : Natural;
      Rows   : Natural;
      Cols   : Natural;
      Axis   : Natural;
      K_Len  : Natural;
      M      : Mode;
      N      : Natural;
      Result : out Size_Result) is
   begin
      Result := (Ok => True, Value => 0);
      if X_Len = 0 then
         Result := Fail (Empty ("x"));
      elsif Rows = 0
        or else Cols = 0
        or else Size (Rows) > Size'Last / Size (Cols)
        or else Size (Rows) * Size (Cols) /= Size (X_Len)
      then
         Result :=
           Fail (Invalid ("shape", "dimensions must multiply to x.len()"));
      elsif Axis > 1 then
         Result := Fail (Invalid ("axis", "must be 0 or 1"));
      elsif K_Len = 0 then
         Result := Fail (Empty ("k"));
      elsif M = Valid and then K_Len > N then
         Result :=
           Fail (Invalid ("k", "mode valid needs k no longer than the axis"));
      end if;
   end Check_Axis_Args;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Is_Complex : Boolean;
      with function Is_Finite (A : Sample) return Boolean is <>;
      with
        procedure Direct
          (X, K   : Samples;
           M      : Mode;
           Output : in out Samples;
           Result : out Size_Result);
      with
        procedure Transform
          (X, K    : Samples;
           M       : Mode;
           Output  : in out Samples;
           Scratch : in out Complex_Array;
           Result  : out Size_Result);
      with
        procedure Blocked
          (X, K    : Samples;
           M       : Mode;
           Output  : in out Samples;
           Scratch : in out Complex_Array;
           Result  : out Size_Result);
   procedure Run
     (X, K    : Samples;
      M       : Mode;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Result  : out Size_Result);

   procedure Run
     (X, K    : Samples;
      M       : Mode;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      W : constant Window_Result :=
        Check_Linear
          (Size (X'Length), Size (K'Length), M, Size (Output'Length));
      N : Size_Result;
      C : Methods.Method_Result;
   begin
      if not W.Ok then
         Result := Fail (W.Failure);
         return;
      end if;
      N := Fft_Scratch_Len (Size (X'Length), Size (K'Length));
      if not N.Ok then
         Result := Fail (N.Failure);
         return;
      elsif Size (Scratch'Length) < N.Value then
         Result := Fail (Too_Short ("scratch"));
         return;
      end if;
      C :=
        Methods.Choose_Method
          (Size (X'Length),
           Size (K'Length),
           Is_Complex,
           (for all V of X => Is_Finite (V))
           and then (for all V of K => Is_Finite (V)));
      if not C.Ok then
         Result := Fail (C.Failure);
         return;
      end if;
      case C.Value is
         when Direct      =>
            Direct (X, K, M, Output, Result);

         when Fft         =>
            Transform (X, K, M, Output, Scratch, Result);

         when Overlap_Add =>
            Blocked (X, K, M, Output, Scratch, Result);
      end case;
   end Run;

   procedure Conv_Real is new
     Run
       (Real,
        Real_Array,
        False,
        Direct    => D.Convolve,
        Transform => F.Fftconvolve,
        Blocked   => O.Oaconvolve);

   procedure Conv_Complex is new
     Run
       (Complex,
        Complex_Array,
        True,
        Direct    => D.Convolve,
        Transform => F.Fftconvolve,
        Blocked   => O.Oaconvolve);

   procedure Corr_Real is new
     Run
       (Real,
        Real_Array,
        False,
        Direct    => D.Correlate,
        Transform => F.Fftcorrelate,
        Blocked   => O.Oacorrelate);

   procedure Corr_Complex is new
     Run
       (Complex,
        Complex_Array,
        True,
        Direct    => D.Correlate,
        Transform => F.Fftcorrelate,
        Blocked   => O.Oacorrelate);

   procedure Convolve_Auto
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Conv_Real (X, K, M, Output, Scratch, Result);
   end Convolve_Auto;

   procedure Convolve_Auto
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Conv_Complex (X, K, M, Output, Scratch, Result);
   end Convolve_Auto;

   procedure Correlate_Auto
     (X, K    : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Corr_Real (X, K, M, Output, Scratch, Result);
   end Correlate_Auto;

   procedure Correlate_Auto
     (X, K    : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Corr_Complex (X, K, M, Output, Scratch, Result);
   end Correlate_Auto;

   --  The checks of a batch, in the order of the Rust function. Total is
   --  the output length of all signals.
   procedure Check_Batch
     (Nx, Nk  : Natural;
      Lens    : Length_Array;
      M       : Mode;
      Out_Len : Natural;
      Scr_Len : Natural;
      Total   : out Size;
      Result  : out Status)
   is
      Sum : Size := 0;
      Max : Natural := 1;
      R   : Size_Result;
   begin
      Total := 0;
      Result := (Ok => True);
      if Nx = 0 then
         Result := (Ok => False, Failure => Empty ("x"));
         return;
      elsif Lens'Length = 0 then
         Result := (Ok => False, Failure => Empty ("lens"));
         return;
      end if;
      for N of Lens loop
         if N = 0 then
            Result := (Ok => False, Failure => Empty ("lens"));
            return;
         elsif Sum > Size'Last - Size (N) then
            Result :=
              (Ok      => False,
               Failure => Invalid ("lens", "sum overflows usize"));
            return;
         end if;
         Sum := Sum + Size (N);
         Max := Natural'Max (Max, N);
      end loop;
      if Sum /= Size (Nx) then
         Result :=
           (Ok      => False,
            Failure => Invalid ("lens", "sum must equal x.len()"));
      elsif Nk = 0 then
         Result := (Ok => False, Failure => Empty ("k"));
      elsif M = Valid and then (for some N of Lens => N < Nk) then
         Result :=
           (Ok      => False,
            Failure =>
              Invalid ("k", "mode valid needs k no longer than every signal"));
      end if;
      if not Result.Ok then
         return;
      end if;
      for N of Lens loop
         R := Output_Len (Size (N), Size (Nk), M);
         if not R.Ok then
            Result := (Ok => False, Failure => R.Failure);
            return;
         elsif Total > Size'Last - R.Value then
            Result :=
              (Ok      => False,
               Failure =>
                 (Kind   => No_Value,
                  Reason =>
                    To_Text ("batch output length does not fit in usize")));
            return;
         end if;
         Total := Total + R.Value;
      end loop;
      if Size (Out_Len) < Total then
         Result := (Ok => False, Failure => Too_Short ("out"));
         return;
      end if;
      R := Fft_Scratch_Len (Size (Max), Size (Nk));
      if not R.Ok then
         Result := (Ok => False, Failure => R.Failure);
      elsif Size (Scr_Len) < R.Value then
         Result := (Ok => False, Failure => Too_Short ("scratch"));
      end if;
   end Check_Batch;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      with
        procedure One
          (X, K    : Samples;
           M       : Mode;
           Output  : in out Samples;
           Scratch : in out Complex_Array;
           Result  : out Size_Result);
   procedure Batch
     (X       : Samples;
      Lens    : Length_Array;
      K       : Samples;
      M       : Mode;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Result  : out Size_Result);

   procedure Batch
     (X       : Samples;
      Lens    : Length_Array;
      K       : Samples;
      M       : Mode;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      Total : Size;
      S     : Status;
      Xo    : Natural := X'First;
      Oo    : Natural := Output'First;
   begin
      Check_Batch
        (X'Length, K'Length, Lens, M, Output'Length, Scratch'Length, Total, S);
      if not S.Ok then
         Result := Fail (S.Failure);
         return;
      end if;
      for N of Lens loop
         declare
            Len : constant Natural :=
              Natural (Output_Len (Size (N), Size (K'Length), M).Value);
            R   : Size_Result;
         begin
            One
              (X (Xo .. Xo + N - 1),
               K,
               M,
               Output (Oo .. Oo + Len - 1),
               Scratch,
               R);
            if not R.Ok then
               Result := R;
               return;
            end if;
            Xo := Xo + N;
            Oo := Oo + Len;
         end;
      end loop;
      Result := (Ok => True, Value => Total);
   end Batch;

   procedure Conv_Batch_Real is new Batch (Real, Real_Array, Convolve_Auto);

   procedure Conv_Batch_Complex is new
     Batch (Complex, Complex_Array, Convolve_Auto);

   procedure Corr_Batch_Real is new Batch (Real, Real_Array, Correlate_Auto);

   procedure Corr_Batch_Complex is new
     Batch (Complex, Complex_Array, Correlate_Auto);

   procedure Convolve_Batch
     (X       : RT.Real_Array;
      Lens    : Length_Array;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Conv_Batch_Real (X, Lens, K, M, Output, Scratch, Result);
   end Convolve_Batch;

   procedure Convolve_Batch
     (X       : RT.Complex_Array;
      Lens    : Length_Array;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Conv_Batch_Complex (X, Lens, K, M, Output, Scratch, Result);
   end Convolve_Batch;

   procedure Correlate_Batch
     (X       : RT.Real_Array;
      Lens    : Length_Array;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Corr_Batch_Real (X, Lens, K, M, Output, Scratch, Result);
   end Correlate_Batch;

   procedure Correlate_Batch
     (X       : RT.Complex_Array;
      Lens    : Length_Array;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Corr_Batch_Complex (X, Lens, K, M, Output, Scratch, Result);
   end Correlate_Batch;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      with
        procedure One
          (X, K    : Samples;
           M       : Mode;
           Output  : in out Samples;
           Scratch : in out Complex_Array;
           Result  : out Size_Result);
   procedure Axis_Run
     (X       : Samples;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : Samples;
      M       : Mode;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Lane    : in out Samples;
      Result  : out Size_Result);

   procedure Axis_Run
     (X       : Samples;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : Samples;
      M       : Mode;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Lane    : in out Samples;
      Result  : out Size_Result)
   is
      N        : constant Natural := (if Axis = 0 then Rows else Cols);
      Other    : constant Natural := (if Axis = 0 then Cols else Rows);
      Len      : Size_Result;
      Need     : Size_Result;
      Total    : Size;
      R        : Size_Result;
      Overflow : constant Size_Result :=
        (Ok      => False,
         Failure =>
           (Kind   => No_Value,
            Reason => To_Text ("axis buffer length does not fit in usize")));
   begin
      Check_Axis_Args (X'Length, Rows, Cols, Axis, K'Length, M, N, R);
      if not R.Ok then
         Result := R;
         return;
      end if;
      Len := Output_Len (Size (N), Size (K'Length), M);
      if not Len.Ok then
         Result := Len;
         return;
      elsif Len.Value > Size'Last / Size (Other) then
         Result := Overflow;
         return;
      end if;
      Total := Len.Value * Size (Other);
      if Size (Output'Length) < Total then
         Result := Fail (Too_Short ("out"));
         return;
      end if;
      Need := Fft_Scratch_Len (Size (N), Size (K'Length));
      if not Need.Ok then
         Result := Need;
         return;
      elsif Size (Scratch'Length) < Need.Value then
         Result := Fail (Too_Short ("scratch"));
         return;
      end if;
      declare
         M_Len : constant Natural := Natural (Len.Value);
      begin
         if Axis = 0 then
            if Size (Lane'Length) < Size (N) + Len.Value then
               Result := Fail (Too_Short ("lane"));
               return;
            end if;
            declare
               Inp : Samples renames Lane (Lane'First .. Lane'First + N - 1);
               Res : Samples renames
                 Lane (Lane'First + N .. Lane'First + N + M_Len - 1);
            begin
               for J in 0 .. Cols - 1 loop
                  for I in 0 .. N - 1 loop
                     Inp (Inp'First + I) := X (X'First + I * Cols + J);
                  end loop;
                  One (Inp, K, M, Res, Scratch, R);
                  if not R.Ok then
                     Result := R;
                     return;
                  end if;
                  for I in 0 .. M_Len - 1 loop
                     Output (Output'First + I * Cols + J) :=
                       Res (Res'First + I);
                  end loop;
               end loop;
            end;
         else
            for I in 0 .. Rows - 1 loop
               One
                 (X (X'First + I * N .. X'First + (I + 1) * N - 1),
                  K,
                  M,
                  Output
                    (Output'First
                     + I * M_Len
                     .. Output'First + (I + 1) * M_Len - 1),
                  Scratch,
                  R);
               if not R.Ok then
                  Result := R;
                  return;
               end if;
            end loop;
         end if;
      end;
      Result := (Ok => True, Value => Total);
   end Axis_Run;

   procedure Conv_Axis_Real is new Axis_Run (Real, Real_Array, Convolve_Auto);

   procedure Conv_Axis_Complex is new
     Axis_Run (Complex, Complex_Array, Convolve_Auto);

   procedure Corr_Axis_Real is new Axis_Run (Real, Real_Array, Correlate_Auto);

   procedure Corr_Axis_Complex is new
     Axis_Run (Complex, Complex_Array, Correlate_Auto);

   procedure Convolve_Axis
     (X       : RT.Real_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Real_Array;
      Result  : out Modes.Size_Result) is
   begin
      Conv_Axis_Real
        (X, Rows, Cols, Axis, K, M, Output, Scratch, Lane, Result);
   end Convolve_Axis;

   procedure Convolve_Axis
     (X       : RT.Complex_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Conv_Axis_Complex
        (X, Rows, Cols, Axis, K, M, Output, Scratch, Lane, Result);
   end Convolve_Axis;

   procedure Correlate_Axis
     (X       : RT.Real_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Real_Array;
      M       : Mode;
      Output  : in out RT.Real_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Real_Array;
      Result  : out Modes.Size_Result) is
   begin
      Corr_Axis_Real
        (X, Rows, Cols, Axis, K, M, Output, Scratch, Lane, Result);
   end Correlate_Axis;

   procedure Correlate_Axis
     (X       : RT.Complex_Array;
      Rows    : Natural;
      Cols    : Natural;
      Axis    : Natural;
      K       : RT.Complex_Array;
      M       : Mode;
      Output  : in out RT.Complex_Array;
      Scratch : in out RT.Complex_Array;
      Lane    : in out RT.Complex_Array;
      Result  : out Modes.Size_Result) is
   begin
      Corr_Axis_Complex
        (X, Rows, Cols, Axis, K, M, Output, Scratch, Lane, Result);
   end Correlate_Axis;

end Ricemath_Conv.Auto;
