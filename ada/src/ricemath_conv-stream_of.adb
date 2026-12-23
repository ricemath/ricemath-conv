with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Float_Ops;

package body Ricemath_Conv.Stream_Of is

   use Modes;
   use type RT.Complex;

   package Ops is new Ricemath_Conv.Float_Ops (RT.Real);

   package F is new Ricemath_Conv.Fftconv (RT);

   function Short (Name : String) return Error
   is (Invalid (Name, "the slice is too short (see the length helper)"));

   function Empty (Name : String) return Error
   is (Invalid (Name, "must not be empty"));

   function Size_Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Done (V : Natural) return Size_Result
   is (Ok => True, Value => Size (V));

   --  Filters the window history ++ input (zero padded to N) and writes
   --  the first M outputs. Input may be shorter than M: zeros follow.
   procedure Transform
     (S      : Overlap_Save;
      Input  : Samples;
      Output : in out Samples;
      M      : Natural;
      Result : out Status)
   is
      Sc   : RT.Complex_Array renames S.Scratch.all;
      Fs   : constant Natural := Sc'First;
      N    : constant Natural := S.N;
      Hl   : constant Natural := S.Nk - 1;
      Hf   : constant Natural := S.History'First;
      Spec : RT.Complex_Array renames Sc (Fs .. Fs + N - 1);
      Work : RT.Complex_Array renames Sc (Fs + N .. Fs + 2 * N - 1);
      Tw   : RT.Complex_Array renames
        Sc (Fs + 2 * N .. Fs + 2 * N + N / 2 - 1);
      Inv  : constant RT.Real := Ops.From_F64 (1.0 / Long_Float (N));
   begin
      for I in 0 .. N - 1 loop
         Work (Work'First + I) :=
           (if I < Hl
            then To_Complex (S.History (Hf + I))
            elsif I - Hl < Input'Length
            then To_Complex (Input (Input'First + I - Hl))
            else RT.Zero);
      end loop;
      F.Fft (Work, Tw, False, Result);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Work (Work'First + I) :=
           Work (Work'First + I) * Spec (Spec'First + I);
      end loop;
      F.Fft (Work, Tw, True, Result);
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. M - 1 loop
         Output (Output'First + I) :=
           From_Complex (RT.Scale (Work (Work'First + Hl + I), Inv));
      end loop;
   end Transform;

   --  Moves the history on by M samples: the last samples of Tail, or
   --  zeros when Tail is empty and Zeros is set.
   procedure Shift (S : Overlap_Save; M : Natural; Tail : Samples) is
      H  : Samples renames S.History.all;
      Hl : constant Natural := H'Length;
      T  : constant Natural := Natural'Min (M, Hl);
   begin
      for I in 0 .. Hl - T - 1 loop
         H (H'First + I) := H (H'First + I + T);
      end loop;
      for I in 0 .. T - 1 loop
         H (H'First + Hl - T + I) :=
           (if Tail'Length = 0 then Zero else Tail (Tail'Last - T + 1 + I));
      end loop;
   end Shift;

   procedure Start
     (S      : in out Overlap_Save;
      K      : Samples;
      Block  : Modes.Size;
      Result : out Status)
   is
      Fl : Size_Result;
   begin
      S.Ready := False;
      if K'Length = 0 then
         Result := (Ok => False, Failure => Empty ("k"));
         return;
      elsif Block = 0 then
         Result :=
           (Ok => False, Failure => Invalid ("block", "must not be 0"));
         return;
      end if;
      Fl := Fft_Len (Block, Size (K'Length));
      if not Fl.Ok then
         Result := (Ok => False, Failure => Fl.Failure);
         return;
      elsif Fl.Value > Size (Natural'Last) or else Block > Size (Natural'Last)
      then
         Result := (Ok => False, Failure => Too_Large);
         return;
      end if;
      F.Split_Scratch (S.Scratch.all, Fl.Value, Result);
      if not Result.Ok then
         return;
      elsif S.History'Length /= K'Length - 1 then
         Result :=
           (Ok      => False,
            Failure => Invalid ("history", "the length must be nk - 1"));
         return;
      end if;
      S.History.all := [others => Zero];
      S.Nk := K'Length;
      S.Block := Natural (Block);
      S.N := Natural (Fl.Value);
      declare
         Sc   : RT.Complex_Array renames S.Scratch.all;
         Fs   : constant Natural := Sc'First;
         N    : constant Natural := S.N;
         Spec : RT.Complex_Array renames Sc (Fs .. Fs + N - 1);
         Tw   : RT.Complex_Array renames
           Sc (Fs + 2 * N .. Fs + 2 * N + N / 2 - 1);
      begin
         Load (Spec, K, False);
         F.Fft (Spec, Tw, False, Result);
      end;
      S.Ready := Result.Ok;
   end Start;

   procedure Process
     (S      : in out Overlap_Save;
      Input  : Samples;
      Output : in out Samples;
      Result : out Modes.Size_Result)
   is
      M  : constant Natural := Input'Length;
      St : Status;
   begin
      if not S.Ready then
         Result := Size_Fail (Invalid ("stream", "not started"));
      elsif M = 0 then
         Result := Size_Fail (Empty ("input"));
      elsif M > S.Block then
         Result := Size_Fail (Invalid ("input", "longer than block"));
      elsif Output'Length < M then
         Result := Size_Fail (Short ("output"));
      else
         Transform (S, Input, Output, M, St);
         if St.Ok then
            Shift (S, M, Input);
            Result := Done (M);
         else
            Result := Size_Fail (St.Failure);
         end if;
      end if;
   end Process;

   procedure Flush
     (S      : in out Overlap_Save;
      Output : in out Samples;
      Result : out Modes.Size_Result)
   is
      Total : constant Natural := S.Nk - 1;
      Pos   : Natural := 0;
      St    : Status;
      None  : constant Samples (1 .. 0) := [];
   begin
      if not S.Ready then
         Result := Size_Fail (Invalid ("stream", "not started"));
         return;
      elsif Output'Length < Total then
         Result := Size_Fail (Short ("output"));
         return;
      end if;
      while Pos < Total loop
         declare
            B : constant Natural := Natural'Min (S.Block, Total - Pos);
         begin
            Transform
              (S,
               None,
               Output (Output'First + Pos .. Output'First + Pos + B - 1),
               B,
               St);
            if not St.Ok then
               Result := Size_Fail (St.Failure);
               return;
            end if;
            Shift (S, B, None);
            Pos := Pos + B;
         end;
      end loop;
      S.History.all := [others => Zero];
      Result := Done (Total);
   end Flush;

   procedure Overlap_Save_All
     (X        : Samples;
      K        : Samples;
      Block    : Modes.Size;
      Out_Data : in out Samples;
      Scratch  : aliased in out RT.Complex_Array;
      History  : aliased in out Samples;
      Result   : out Modes.Size_Result)
   is
      S     : Overlap_Save (Scratch'Access, History'Access);
      St    : Status;
      R     : Size_Result;
      Total : Natural;
      Pos   : Natural := 0;
   begin
      if X'Length = 0 then
         Result := Size_Fail (Empty ("x"));
         return;
      end if;
      Start (S, K, Block, St);
      if not St.Ok then
         Result := Size_Fail (St.Failure);
         return;
      elsif Size (K'Length - 1) > Size'Last - Size (X'Length)
        or else X'Length > Natural'Last - (K'Length - 1)
      then
         Result := Size_Fail (Too_Large);
         return;
      end if;
      Total := X'Length + K'Length - 1;
      if Out_Data'Length < Total then
         Result := Size_Fail (Short ("out"));
         return;
      end if;
      while Pos < X'Length loop
         declare
            M : constant Natural := Natural'Min (S.Block, X'Length - Pos);
            O : constant Natural := Out_Data'First + Pos;
         begin
            Process
              (S,
               X (X'First + Pos .. X'First + Pos + M - 1),
               Out_Data (O .. O + M - 1),
               R);
            if not R.Ok then
               Result := R;
               return;
            end if;
            Pos := Pos + M;
         end;
      end loop;
      Flush (S, Out_Data (Out_Data'First + X'Length .. Out_Data'Last), R);
      Result := (if R.Ok then Done (Total) else R);
   end Overlap_Save_All;

   function Check_Fir (K, History : Samples) return Status is
   begin
      if K'Length = 0 then
         return (Ok => False, Failure => Empty ("k"));
      elsif History'Length /= K'Length - 1 then
         return
           (Ok      => False,
            Failure => Invalid ("history", "the length must be nk - 1"));
      end if;
      return (Ok => True);
   end Check_Fir;

   procedure Start (F : in out Direct_Fir; Result : out Status) is
   begin
      Result := Check_Fir (F.K.all, F.History.all);
      if Result.Ok then
         F.History.all := [others => Zero];
         F.Seen := 0;
      end if;
   end Start;

   procedure Process
     (F      : in out Direct_Fir;
      Input  : Samples;
      Output : in out Samples;
      Result : out Modes.Size_Result)
   is
      K   : Samples renames F.K.all;
      H   : Samples renames F.History.all;
      Hl  : constant Natural := H'Length;
      Sum : Sample;
   begin
      if Input'Length = 0 then
         Result := Size_Fail (Empty ("input"));
         return;
      elsif Output'Length < Input'Length then
         Result := Size_Fail (Short ("output"));
         return;
      end if;
      for I in 0 .. Input'Length - 1 loop
         declare
            X : constant Sample := Input (Input'First + I);
         begin
            Sum := Zero + K (K'First) * X;
            for J in 0 .. F.Seen - 1 loop
               Sum := Sum + K (K'First + J + 1) * H (H'First + J);
            end loop;
            Output (Output'First + I) := Sum;
            if Hl > 0 then
               for J in reverse 1 .. Hl - 1 loop
                  H (H'First + J) := H (H'First + J - 1);
               end loop;
               H (H'First) := X;
            end if;
            F.Seen := Natural'Min (F.Seen + 1, Hl);
         end;
      end loop;
      Result := Done (Input'Length);
   end Process;

   procedure Flush
     (F      : in out Direct_Fir;
      Output : in out Samples;
      Result : out Modes.Size_Result)
   is
      K   : Samples renames F.K.all;
      H   : Samples renames F.History.all;
      N   : constant Natural := H'Length;
      Sum : Sample;
   begin
      if Output'Length < N then
         Result := Size_Fail (Short ("output"));
         return;
      end if;
      for Q in 0 .. N - 1 loop
         Sum := Zero;
         for J in Q + 1 .. K'Length - 1 loop
            exit when J - Q - 1 >= F.Seen;
            Sum := Sum + K (K'First + J) * H (H'First + J - Q - 1);
         end loop;
         Output (Output'First + Q) := Sum;
      end loop;
      H := [others => Zero];
      F.Seen := 0;
      Result := Done (N);
   end Flush;

   procedure Direct_Fir_All
     (X        : Samples;
      K        : aliased Samples;
      Out_Data : in out Samples;
      History  : aliased in out Samples;
      Result   : out Modes.Size_Result)
   is
      F     : Direct_Fir (K'Access, History'Access);
      St    : Status;
      R     : Size_Result;
      Total : Natural;
      O     : constant Natural := Out_Data'First;
   begin
      if X'Length = 0 then
         Result := Size_Fail (Empty ("x"));
         return;
      end if;
      St := Check_Fir (K, History);
      if not St.Ok then
         Result := Size_Fail (St.Failure);
         return;
      elsif Size (K'Length - 1) > Size'Last - Size (X'Length)
        or else X'Length > Natural'Last - (K'Length - 1)
      then
         Result := Size_Fail (Too_Large);
         return;
      end if;
      Total := X'Length + K'Length - 1;
      if Out_Data'Length < Total then
         Result := Size_Fail (Short ("out"));
         return;
      end if;
      Start (F, St);
      Process (F, X, Out_Data (O .. O + X'Length - 1), R);
      if R.Ok then
         Flush (F, Out_Data (O + X'Length .. O + Total - 1), R);
      end if;
      Result := (if R.Ok then Done (Total) else R);
   end Direct_Fir_All;

end Ricemath_Conv.Stream_Of;
