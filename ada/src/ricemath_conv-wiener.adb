with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Wiener is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   function Fail (Name, Reason : String) return Size_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   --  The checks of the Rust function, in order, then the two forward
   --  transforms. Out_Len < 0 means that there is no output to check.
   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      with
        procedure Load
          (Dst : out Complex_Array; Src : Samples; Reverse_Conj : Boolean);
   procedure Prepare
     (Y, K    : Samples;
      Name    : String;
      Reason  : String;
      Valid   : Boolean;
      Out_Len : Integer;
      Scratch : in out Complex_Array;
      Result  : out Size_Result);

   procedure Prepare
     (Y, K    : Samples;
      Name    : String;
      Reason  : String;
      Valid   : Boolean;
      Out_Len : Integer;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      N    : constant Size := Size (Y'Length);
      Need : Size_Result;
      St   : Status := (Ok => True);
   begin
      if N = 0 or else (N and (N - 1)) /= 0 then
         Result := Fail ("y", "length must be a nonzero power of two");
         return;
      elsif K'Length = 0 or else K'Length > Y'Length then
         Result := Fail ("k", "must be nonempty and no longer than y");
         return;
      elsif not Valid then
         Result := Fail (Name, Reason);
         return;
      elsif Out_Len >= 0 and then Out_Len < Y'Length then
         Result := Fail ("out", Too_Short);
         return;
      end if;
      Need := Wiener_Scratch_Len (N);
      if not Need.Ok then
         Result := Need;
         return;
      elsif Size (Scratch'Length) < Need.Value then
         Result := Fail ("scratch", Too_Short);
         return;
      end if;
      F.Split_Scratch (Scratch, N, St);
      if St.Ok then
         declare
            First : constant Natural := Scratch'First;
            Ln    : constant Natural := Natural (N);
            A     : Complex_Array renames Scratch (First .. First + Ln - 1);
            B     : Complex_Array renames
              Scratch (First + Ln .. First + 2 * Ln - 1);
            Tw    : Complex_Array renames
              Scratch (First + 2 * Ln .. First + 2 * Ln + Ln / 2 - 1);
         begin
            Load (A, Y, False);
            Load (B, K, False);
            F.Fft (A, Tw, False, St);
            if St.Ok then
               F.Fft (B, Tw, False, St);
            end if;
         end;
      end if;
      Result :=
        (if St.Ok
         then (Ok => True, Value => N)
         else (Ok => False, Failure => St.Failure));
   end Prepare;

   --  The filter of Wiener_Deconvolve and Wiener_Deconvolve_Nsr. The
   --  regularizer of DFT index f is Nsr (f) when Use_Nsr, else Lambda.
   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      with
        procedure Load
          (Dst : out Complex_Array; Src : Samples; Reverse_Conj : Boolean);
      with function From_Complex (A : Complex) return Sample;
   procedure Deconvolve_Of
     (Y, K    : Samples;
      Name    : String;
      Reason  : String;
      Valid   : Boolean;
      Lambda  : Real;
      Nsr     : Real_Array;
      Use_Nsr : Boolean;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Result  : out Size_Result);

   procedure Deconvolve_Of
     (Y, K    : Samples;
      Name    : String;
      Reason  : String;
      Valid   : Boolean;
      Lambda  : Real;
      Nsr     : Real_Array;
      Use_Nsr : Boolean;
      Output  : in out Samples;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      procedure Setup is new Prepare (Sample, Samples, Load);
      St : Status := (Ok => True);
   begin
      Setup (Y, K, Name, Reason, Valid, Output'Length, Scratch, Result);
      if not Result.Ok then
         return;
      end if;
      declare
         First : constant Natural := Scratch'First;
         Ln    : constant Natural := Natural (Result.Value);
         A     : Complex_Array renames Scratch (First .. First + Ln - 1);
         B     : Complex_Array renames
           Scratch (First + Ln .. First + 2 * Ln - 1);
         Tw    : Complex_Array renames
           Scratch (First + 2 * Ln .. First + 2 * Ln + Ln / 2 - 1);
         Inv   : constant Real := Ops.From_F64 (1.0 / Long_Float (Ln));
      begin
         for I in 0 .. Ln - 1 loop
            declare
               Q : constant Complex := B (B'First + I);
               L : constant Real :=
                 (if Use_Nsr then Nsr (Nsr'First + I) else Lambda);
               D : constant Real := Q.Re * Q.Re + Q.Im * Q.Im + L;
            begin
               A (A'First + I) :=
                 A (A'First + I) * (Re => Q.Re / D, Im => -Q.Im / D);
            end;
         end loop;
         F.Fft (A, Tw, True, St);
         for I in 0 .. Ln - 1 loop
            Output (Output'First + I) :=
              From_Complex (Scale (A (A'First + I), Inv));
         end loop;
      end;
      if not St.Ok then
         Result := (Ok => False, Failure => St.Failure);
      end if;
   end Deconvolve_Of;

   procedure Deconvolve_Real is new
     Deconvolve_Of (Real, Real_Array, F.Load, From_Complex);

   procedure Deconvolve_Complex is new
     Deconvolve_Of (Complex, Complex_Array, F.Load, From_Complex);

   Snr_Reason : constant String := "must be finite and greater than zero";

   Nsr_Reason : constant String := "requires n finite positive values";

   Empty : constant Real_Array (1 .. 0) := [];

   function Snr_Valid (Snr : Real) return Boolean
   is (Is_Finite (Snr) and then Snr > 0.0);

   function Nsr_Valid (Nsr : Real_Array; N : Natural) return Boolean
   is (Nsr'Length = N
       and then (for all V of Nsr => Is_Finite (V) and then V > 0.0));

   procedure Wiener_Deconvolve
     (Y, K    : Real_Array;
      Snr     : Real;
      Output  : in out Real_Array;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      V : constant Boolean := Snr_Valid (Snr);
   begin
      Deconvolve_Real
        (Y,
         K,
         "snr",
         Snr_Reason,
         V,
         (if V then 1.0 / Snr else 0.0),
         Empty,
         False,
         Output,
         Scratch,
         Result);
   end Wiener_Deconvolve;

   procedure Wiener_Deconvolve
     (Y, K    : Complex_Array;
      Snr     : Real;
      Output  : in out Complex_Array;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      V : constant Boolean := Snr_Valid (Snr);
   begin
      Deconvolve_Complex
        (Y,
         K,
         "snr",
         Snr_Reason,
         V,
         (if V then 1.0 / Snr else 0.0),
         Empty,
         False,
         Output,
         Scratch,
         Result);
   end Wiener_Deconvolve;

   procedure Wiener_Deconvolve_Nsr
     (Y, K    : Real_Array;
      Nsr     : Real_Array;
      Output  : in out Real_Array;
      Scratch : in out Complex_Array;
      Result  : out Size_Result) is
   begin
      Deconvolve_Real
        (Y,
         K,
         "nsr",
         Nsr_Reason,
         Nsr_Valid (Nsr, Y'Length),
         0.0,
         Nsr,
         True,
         Output,
         Scratch,
         Result);
   end Wiener_Deconvolve_Nsr;

   procedure Wiener_Deconvolve_Nsr
     (Y, K    : Complex_Array;
      Nsr     : Real_Array;
      Output  : in out Complex_Array;
      Scratch : in out Complex_Array;
      Result  : out Size_Result) is
   begin
      Deconvolve_Complex
        (Y,
         K,
         "nsr",
         Nsr_Reason,
         Nsr_Valid (Nsr, Y'Length),
         0.0,
         Nsr,
         True,
         Output,
         Scratch,
         Result);
   end Wiener_Deconvolve_Nsr;

   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      with
        procedure Load
          (Dst : out Complex_Array; Src : Samples; Reverse_Conj : Boolean);
   procedure Gcv_Of
     (Y, K    : Samples;
      Lambda  : Real;
      Scratch : in out Complex_Array;
      Result  : out Value_Result);

   procedure Gcv_Of
     (Y, K    : Samples;
      Lambda  : Real;
      Scratch : in out Complex_Array;
      Result  : out Value_Result)
   is
      procedure Setup is new Prepare (Sample, Samples, Load);
      Valid : constant Boolean := Is_Finite (Lambda) and then Lambda > 0.0;
      P     : Size_Result;
   begin
      Setup (Y, K, "lambda", Snr_Reason, Valid, -1, Scratch, P);
      if not P.Ok then
         Result := (Ok => False, Failure => P.Failure);
         return;
      end if;
      declare
         First : constant Natural := Scratch'First;
         Ln    : constant Natural := Natural (P.Value);
         A     : Complex_Array renames Scratch (First .. First + Ln - 1);
         B     : Complex_Array renames
           Scratch (First + Ln .. First + 2 * Ln - 1);
         Num   : Real := 0.0;
         Tr    : Real := 0.0;
      begin
         for I in 0 .. Ln - 1 loop
            declare
               Q : constant Complex := B (B'First + I);
               S : constant Complex := A (A'First + I);
               D : constant Real := Q.Re * Q.Re + Q.Im * Q.Im + Lambda;
               R : constant Real := Lambda / D;
            begin
               Num := Num + (S.Re * S.Re + S.Im * S.Im) * R * R;
               Tr := Tr + R;
            end;
         end loop;
         Result := (Ok => True, Value => Num / (Tr * Tr));
      end;
   end Gcv_Of;

   procedure Gcv_Real is new Gcv_Of (Real, Real_Array, F.Load);

   procedure Gcv_Complex is new Gcv_Of (Complex, Complex_Array, F.Load);

   procedure Tikhonov_Gcv
     (Y, K    : Real_Array;
      Lambda  : Real;
      Scratch : in out Complex_Array;
      Result  : out Value_Result) is
   begin
      Gcv_Real (Y, K, Lambda, Scratch, Result);
   end Tikhonov_Gcv;

   procedure Tikhonov_Gcv
     (Y, K    : Complex_Array;
      Lambda  : Real;
      Scratch : in out Complex_Array;
      Result  : out Value_Result) is
   begin
      Gcv_Complex (Y, K, Lambda, Scratch, Result);
   end Tikhonov_Gcv;

   function Nonneg (V : Real_Array) return Boolean
   is (for all X of V => Is_Finite (X) and then X >= 0.0);

   --  The checks of Richardson_Lucy, in the Rust order.
   function Check_Rl
     (Y, K : Real_Array; Iterations : Size; Nout, Nscratch : Natural)
      return Size_Result
   is
      Sum : Real := 0.0;
   begin
      if Y'Length = 0 then
         return Fail ("y", "must not be empty");
      elsif not Nonneg (Y) then
         return Fail ("y", "samples must be finite and not negative");
      elsif K'Length = 0 or else K'Length > Y'Length or else not Nonneg (K)
      then
         return
           Fail
             ("k", "must be nonempty, no longer than y, finite, not negative");
      end if;
      for V of K loop
         Sum := Sum + V;
      end loop;
      if Sum <= 0.0 then
         return Fail ("k", "sum must be greater than zero");
      elsif Iterations = 0 then
         return Fail ("iterations", "must be at least 1");
      elsif Nout < Y'Length then
         return Fail ("out", Too_Short);
      elsif Nscratch / 2 < Y'Length then
         return Fail ("scratch", Too_Short);
      end if;
      return (Ok => True, Value => Size (Y'Length));
   end Check_Rl;

   procedure Richardson_Lucy
     (Y, K       : Real_Array;
      Iterations : Size;
      Output     : in out Real_Array;
      Scratch    : in out Real_Array;
      Result     : out Size_Result)
   is
      Chk : constant Size_Result :=
        Check_Rl (Y, K, Iterations, Output'Length, Scratch'Length);
   begin
      Result := Chk;
      if not Chk.Ok then
         return;
      end if;
      declare
         N   : constant Natural := Y'Length;
         S1  : constant Natural := Scratch'First;
         Cv  : Real_Array renames Scratch (S1 .. S1 + N - 1);
         Cr  : Real_Array renames Scratch (S1 + N .. S1 + 2 * N - 1);
         U   : Real_Array renames
           Output (Output'First .. Output'First + N - 1);
         Sub : Size_Result;
      begin
         U := Y;
         for Round in 1 .. Iterations loop
            pragma Unreferenced (Round);
            C.Circular_Convolve (U, K, Cv, Sub);
            for I in 0 .. N - 1 loop
               Cv (S1 + I) :=
                 (if Cv (S1 + I) > 0.0
                  then Y (Y'First + I) / Cv (S1 + I)
                  else 0.0);
            end loop;
            if Sub.Ok then
               C.Circular_Correlate (Cv, K, Cr, Sub);
            end if;
            if not Sub.Ok then
               Result := Sub;
               return;
            end if;
            for I in 0 .. N - 1 loop
               U (U'First + I) := U (U'First + I) * Cr (S1 + N + I);
            end loop;
         end loop;
      end;
   end Richardson_Lucy;

end Ricemath_Conv.Wiener;
