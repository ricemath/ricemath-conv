with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Float_Ops;
with Ricemath_Conv.Overlap_Blocks;
with Ricemath_Conv.Wiener;

package body Ricemath_Conv.Uncertainty is

   use Modes;
   use RT;

   package Ops is new Ricemath_Conv.Float_Ops (Real);

   package D is new Ricemath_Conv.Direct_Sums (RT);

   package O is new Ricemath_Conv.Overlap_Blocks (RT);

   package W is new Ricemath_Conv.Wiener (RT);

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   type Op_Kind is
     (Conv, Corr, Fft_Conv, Fft_Corr, Oa_Conv, Oa_Corr, Circ_Conv, Circ_Corr);

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Bad (Name, Reason : String) return Status
   is (Ok => False, Failure => Invalid (Name, Reason));

   function U_Work_Len (Nx, Nk : Size; M : Mode) return Size_Result is
      R : constant Size_Result := Output_Len (Nx, Nk, M);
   begin
      if not R.Ok then
         return R;
      end if;
      --  2 nx + 2 nk + nout; Output_Len fits, so the sum fits in 64 bits
      --  for any length of a real array.
      return (Ok => True, Value => 2 * Nx + 2 * Nk + R.Value);
   end U_Work_Len;

   function Check_Sd
     (Name : String; Sd : Real_Array; N : Natural) return Status is
   begin
      if Sd'Length /= 1 and then Sd'Length /= N then
         return Bad (Name, "needs one value or one value for each sample");
      end if;
      for V of Sd loop
         if not Is_Finite (V) or else V < 0.0 then
            return Bad (Name, "values must be finite and not negative");
         end if;
      end loop;
      return (Ok => True);
   end Check_Sd;

   function Sd_At (Sd : Real_Array; I : Natural) return Real
   is (if Sd'Length = 1 then Sd (Sd'First) else Sd (Sd'First + I));

   function Clamp_Sqrt (V : Real) return Real
   is (if V > 0.0 then Ops.Sqrt (V) else 0.0);

   --  The direct, FFT, overlap-add or circular form of the squares.
   procedure Apply
     (Kind    : Op_Kind;
      A, B    : Real_Array;
      M       : Mode;
      Output  : in out Real_Array;
      Scratch : in out Complex_Array;
      Result  : out Size_Result) is
   begin
      case Kind is
         when Conv      =>
            D.Convolve (A, B, M, Output, Result);

         when Corr      =>
            D.Correlate (A, B, M, Output, Result);

         when Fft_Conv  =>
            W.F.Fftconvolve (A, B, M, Output, Scratch, Result);

         when Fft_Corr  =>
            W.F.Fftcorrelate (A, B, M, Output, Scratch, Result);

         when Oa_Conv   =>
            O.Oaconvolve (A, B, M, Output, Scratch, Result);

         when Oa_Corr   =>
            O.Oacorrelate (A, B, M, Output, Scratch, Result);

         when Circ_Conv =>
            W.C.Circular_Convolve (A, B, Output, Result);

         when Circ_Corr =>
            W.C.Circular_Correlate (A, B, Output, Result);
      end case;
   end Apply;

   --  The squares of the signal and of the kernel go into Work.
   procedure Fill_Squares
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      A1, A2, B1, B2           : in out Real_Array) is
   begin
      for I in 0 .. X'Length - 1 loop
         declare
            S : constant Real := Sd_At (Std_Dev, I);
            V : constant Real := X (X'First + I);
         begin
            A1 (A1'First + I) := S * S;
            A2 (A2'First + I) := V * V;
         end;
      end loop;
      for I in 0 .. K'Length - 1 loop
         declare
            S : constant Real := Sd_At (Std_Dev_K, I);
            V : constant Real := K (K'First + I);
         begin
            B2 (B2'First + I) := S * S;
            B1 (B1'First + I) := V * V + S * S;
         end;
      end loop;
   end Fill_Squares;

   --  Shared core of the _U functions: the value part is already in
   --  Output; Nout is its length.
   procedure Variance
     (Kind                     : Op_Kind;
      X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Nout                     : Natural;
      Out_Std, Work            : in out Real_Array;
      Scratch                  : in out Complex_Array;
      Result                   : out Size_Result)
   is
      Nx : constant Natural := X'Length;
      Nk : constant Natural := K'Length;
      F  : constant Natural := Work'First;
      St : Status := Check_Sd ("std_dev", Std_Dev, Nx);
   begin
      if St.Ok then
         St := Check_Sd ("std_dev_k", Std_Dev_K, Nk);
      end if;
      if not St.Ok then
         Result := Fail (St.Failure);
         return;
      elsif Out_Std'Length < Nout then
         Result := Fail (Invalid ("out_std", Too_Short));
         return;
      elsif Work'Length < 2 * Nx + 2 * Nk + Nout then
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
           Work (F + 2 * Nx + 2 * Nk .. F + 2 * Nx + 2 * Nk + Nout - 1);
      begin
         Fill_Squares (X, K, Std_Dev, Std_Dev_K, A1, A2, B1, B2);
         Apply (Kind, A1, B1, M, T, Scratch, Result);
         if not Result.Ok then
            return;
         end if;
         Apply (Kind, A2, B2, M, Out_Std, Scratch, Result);
         if not Result.Ok then
            return;
         end if;
         for I in 0 .. Nout - 1 loop
            Out_Std (Out_Std'First + I) :=
              Clamp_Sqrt (Out_Std (Out_Std'First + I) + T (T'First + I));
         end loop;
      end;
      Result := (Ok => True, Value => Size (Nout));
   end Variance;

   --  Value part first, then the variance.
   procedure Run
     (Kind                     : Op_Kind;
      X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Scratch                  : in out Complex_Array;
      Result                   : out Size_Result) is
   begin
      Apply (Kind, X, K, M, Output, Scratch, Result);
      if Result.Ok then
         Variance
           (Kind,
            X,
            K,
            Std_Dev,
            Std_Dev_K,
            M,
            Natural (Result.Value),
            Out_Std,
            Work,
            Scratch,
            Result);
      end if;
   end Run;

   No_Scratch : Complex_Array (1 .. 0);

   procedure Convolve_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Result                   : out Size_Result)
   is
      Dummy : Complex_Array := No_Scratch;
   begin
      Run
        (Conv,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         M,
         Output,
         Out_Std,
         Work,
         Dummy,
         Result);
   end Convolve_U;

   procedure Correlate_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Result                   : out Size_Result)
   is
      Dummy : Complex_Array := No_Scratch;
   begin
      Run
        (Corr,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         M,
         Output,
         Out_Std,
         Work,
         Dummy,
         Result);
   end Correlate_U;

   procedure Fftconvolve_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Scratch                  : in out Complex_Array;
      Result                   : out Size_Result) is
   begin
      Run
        (Fft_Conv,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         M,
         Output,
         Out_Std,
         Work,
         Scratch,
         Result);
   end Fftconvolve_U;

   procedure Fftcorrelate_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Scratch                  : in out Complex_Array;
      Result                   : out Size_Result) is
   begin
      Run
        (Fft_Corr,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         M,
         Output,
         Out_Std,
         Work,
         Scratch,
         Result);
   end Fftcorrelate_U;

   procedure Oaconvolve_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Scratch                  : in out Complex_Array;
      Result                   : out Size_Result) is
   begin
      Run
        (Oa_Conv,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         M,
         Output,
         Out_Std,
         Work,
         Scratch,
         Result);
   end Oaconvolve_U;

   procedure Oacorrelate_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      M                        : Mode;
      Output, Out_Std, Work    : in out Real_Array;
      Scratch                  : in out Complex_Array;
      Result                   : out Size_Result) is
   begin
      Run
        (Oa_Corr,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         M,
         Output,
         Out_Std,
         Work,
         Scratch,
         Result);
   end Oacorrelate_U;

   procedure Circular_Convolve_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      Output, Out_Std, Work    : in out Real_Array;
      Result                   : out Size_Result)
   is
      Dummy : Complex_Array := No_Scratch;
   begin
      Run
        (Circ_Conv,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         Full,
         Output,
         Out_Std,
         Work,
         Dummy,
         Result);
   end Circular_Convolve_U;

   procedure Circular_Correlate_U
     (X, K, Std_Dev, Std_Dev_K : Real_Array;
      Output, Out_Std, Work    : in out Real_Array;
      Result                   : out Size_Result)
   is
      Dummy : Complex_Array := No_Scratch;
   begin
      Run
        (Circ_Corr,
         X,
         K,
         Std_Dev,
         Std_Dev_K,
         Full,
         Output,
         Out_Std,
         Work,
         Dummy,
         Result);
   end Circular_Correlate_U;

   --  Variance of the Wiener-type output: h = IDFT (conj (K) / (|K|^2 +
   --  lambda_f)), then the circular convolution of sy^2 with h^2. Lambda
   --  is Lam for every bin when Uniform, else Nsr (f), 1 past Nsr.
   procedure Filter_Variance
     (K, Sy   : Real_Array;
      Uniform : Boolean;
      Lam     : Real;
      Nsr     : Real_Array;
      Out_Std : in out Real_Array;
      Work    : in out Real_Array;
      Scratch : in out Complex_Array;
      Result  : out Size_Result)
   is
      N     : constant Natural :=
        Natural'Min (Out_Std'Length, Work'Length / 2);
      First : constant Natural := Scratch'First;
      A     : Complex_Array renames Scratch (First .. First + N - 1);
      B     : Complex_Array renames Scratch (First + N .. First + 2 * N - 1);
      Tw    : Complex_Array renames
        Scratch (First + 2 * N .. First + 2 * N + N / 2 - 1);
      Inv   : constant Real := Ops.From_F64 (1.0 / Long_Float (N));
      S2    : Real_Array renames Work (Work'First .. Work'First + N - 1);
      H2    : Real_Array renames
        Work (Work'First + N .. Work'First + 2 * N - 1);
      St    : Status;
   begin
      W.F.Split_Scratch (Scratch, Size (N), St);
      if not St.Ok then
         Result := Fail (St.Failure);
         return;
      end if;
      W.F.Load (B, K, False);
      W.F.Fft (B, Tw, False, St);
      for F in 0 .. N - 1 loop
         declare
            Q  : constant Complex := B (B'First + F);
            Lf : constant Real :=
              (if Uniform
               then Lam
               elsif F < Nsr'Length
               then Nsr (Nsr'First + F)
               else 1.0);
            Dn : constant Real := Q.Re * Q.Re + Q.Im * Q.Im + Lf;
         begin
            A (A'First + F) := (Re => Q.Re / Dn, Im => -Q.Im / Dn);
         end;
      end loop;
      W.F.Fft (A, Tw, True, St);
      for I in 0 .. N - 1 loop
         declare
            S : constant Real := Sd_At (Sy, I);
            H : constant Real := A (A'First + I).Re * Inv;
         begin
            S2 (S2'First + I) := S * S;
            H2 (H2'First + I) := H * H;
         end;
      end loop;
      W.C.Circular_Convolve
        (S2, H2, Out_Std (Out_Std'First .. Out_Std'First + N - 1), Result);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Out_Std (Out_Std'First + I) :=
           Clamp_Sqrt (Out_Std (Out_Std'First + I));
      end loop;
      Result := (Ok => True, Value => Size (N));
   end Filter_Variance;

   --  The checks after the value part of a Wiener _U function.
   procedure Wiener_Tail
     (K, Std_Dev : Real_Array;
      N          : Natural;
      Uniform    : Boolean;
      Lam        : Real;
      Nsr        : Real_Array;
      Out_Std    : in out Real_Array;
      Work       : in out Real_Array;
      Scratch    : in out Complex_Array;
      Result     : out Size_Result)
   is
      St : constant Status := Check_Sd ("std_dev", Std_Dev, N);
   begin
      if not St.Ok then
         Result := Fail (St.Failure);
      elsif Out_Std'Length < N then
         Result := Fail (Invalid ("out_std", Too_Short));
      elsif Work'Length < 2 * N then
         Result := Fail (Invalid ("work", Too_Short));
      else
         Filter_Variance
           (K,
            Std_Dev,
            Uniform,
            Lam,
            Nsr,
            Out_Std (Out_Std'First .. Out_Std'First + N - 1),
            Work (Work'First .. Work'First + 2 * N - 1),
            Scratch,
            Result);
      end if;
   end Wiener_Tail;

   procedure Wiener_Deconvolve_U
     (Y, K                  : Real_Array;
      Snr                   : Real;
      Std_Dev               : Real_Array;
      Output, Out_Std, Work : in out Real_Array;
      Scratch               : in out Complex_Array;
      Result                : out Size_Result)
   is
      None : constant Real_Array (1 .. 0) := [];
   begin
      W.Wiener_Deconvolve (Y, K, Snr, Output, Scratch, Result);
      if Result.Ok then
         Wiener_Tail
           (K,
            Std_Dev,
            Natural (Result.Value),
            True,
            1.0 / Snr,
            None,
            Out_Std,
            Work,
            Scratch,
            Result);
      end if;
   end Wiener_Deconvolve_U;

   procedure Wiener_Deconvolve_Nsr_U
     (Y, K, Nsr, Std_Dev    : Real_Array;
      Output, Out_Std, Work : in out Real_Array;
      Scratch               : in out Complex_Array;
      Result                : out Size_Result) is
   begin
      W.Wiener_Deconvolve_Nsr (Y, K, Nsr, Output, Scratch, Result);
      if Result.Ok then
         Wiener_Tail
           (K,
            Std_Dev,
            Natural (Result.Value),
            False,
            1.0,
            Nsr,
            Out_Std,
            Work,
            Scratch,
            Result);
      end if;
   end Wiener_Deconvolve_Nsr_U;

   --  The sum of the squared gradient terms of Tikhonov_Gcv_U.
   function Gcv_Var
     (G, Std_Dev : Real_Array; N : Natural; Tr : Real) return Real
   is
      Var : Real := 0.0;
   begin
      for I in 0 .. N - 1 loop
         declare
            Dv : constant Real :=
              Ops.From_F64 (2.0 * Long_Float (N))
              * G (G'First + I)
              * Sd_At (Std_Dev, I)
              / (Tr * Tr);
         begin
            Var := Var + Dv * Dv;
         end;
      end loop;
      return Var;
   end Gcv_Var;

   procedure Tikhonov_Gcv_U
     (Y, K, Std_Dev : Real_Array;
      Lambda        : Real;
      Work          : in out Real_Array;
      Scratch       : in out Complex_Array;
      Result        : out Gcv_Result)
   is
      Vr    : Value_Result;
      N     : constant Natural := Y'Length;
      St    : Status;
      Sr    : Size_Result;
      First : constant Natural := Scratch'First;
      Tr    : Real := 0.0;
      Inv   : constant Real := Ops.From_F64 (1.0 / Long_Float (N));
   begin
      W.Tikhonov_Gcv (Y, K, Lambda, Scratch, Vr);
      if not Vr.Ok then
         Result := (Ok => False, Failure => Vr.Failure);
         return;
      end if;
      St := Check_Sd ("std_dev", Std_Dev, N);
      if not St.Ok then
         Result := (Ok => False, Failure => St.Failure);
         return;
      elsif Work'Length < 2 * N then
         Result := (Ok => False, Failure => Invalid ("work", Too_Short));
         return;
      end if;
      W.F.Split_Scratch (Scratch, Size (N), St);
      if not St.Ok then
         Result := (Ok => False, Failure => St.Failure);
         return;
      end if;
      declare
         A  : Complex_Array renames Scratch (First .. First + N - 1);
         B  : Complex_Array renames Scratch (First + N .. First + 2 * N - 1);
         Tw : Complex_Array renames
           Scratch (First + 2 * N .. First + 2 * N + N / 2 - 1);
         M  : Real_Array renames Work (Work'First .. Work'First + N - 1);
         G  : Real_Array renames
           Work (Work'First + N .. Work'First + 2 * N - 1);
      begin
         W.F.Load (B, K, False);
         W.F.Fft (B, Tw, False, St);
         for I in 0 .. N - 1 loop
            declare
               Q  : constant Complex := B (B'First + I);
               Dn : constant Real := Q.Re * Q.Re + Q.Im * Q.Im + Lambda;
               R  : constant Real := Lambda / Dn;
            begin
               Tr := Tr + R;
               A (A'First + I) := (Re => R * R, Im => 0.0);
            end;
         end loop;
         W.F.Fft (A, Tw, True, St);
         for I in 0 .. N - 1 loop
            M (M'First + I) := A (A'First + I).Re * Inv;
         end loop;
         W.C.Circular_Convolve (Y, M, G, Sr);
         if not Sr.Ok then
            Result := (Ok => False, Failure => Sr.Failure);
            return;
         end if;
         Result :=
           (Ok    => True,
            Score => Vr.Value,
            Std   => Clamp_Sqrt (Gcv_Var (G, Std_Dev, N, Tr)));
      end;
   end Tikhonov_Gcv_U;

end Ricemath_Conv.Uncertainty;
