package body Ricemath_Conv.Modes
  with SPARK_Mode => On
is

   Max : constant Size := Size'Last;

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Win_Fail (E : Error) return Window_Result
   is (Ok => False, Failure => E);

   function Is_Pow2 (N : Size) return Boolean
   is (N /= 0 and then (N and (N - 1)) = 0);

   --  nx + (nk - 1), with both at least 1; False when it does not fit.
   procedure Full_Len (Nx, Nk : Size; Value : out Size; Ok : out Boolean) is
   begin
      Ok := Nx <= Max - (Nk - 1);
      Value := (if Ok then Nx + (Nk - 1) else 0);
   end Full_Len;

   --  The smallest power of two >= N (N >= 1); False when it does not fit.
   procedure Pow2 (N : Size; Value : out Size; Ok : out Boolean) is
      P : Size := 1;
   begin
      Ok := N <= 2**63;
      while Ok and then P < N loop
         P := P * 2;
      end loop;
      Value := (if Ok then P else 0);
   end Pow2;

   --  2 n + n / 2; False when it does not fit.
   procedure Scratch_Of (N : Size; Value : out Size; Ok : out Boolean) is
   begin
      Ok := N <= Max / 2 and then N * 2 <= Max - N / 2;
      Value := (if Ok then N * 2 + N / 2 else 0);
   end Scratch_Of;

   function Scratch_Result (N : Size) return Size_Result is
      V  : Size;
      Ok : Boolean;
   begin
      Scratch_Of (N, V, Ok);
      return (if Ok then (Ok => True, Value => V) else Fail (Too_Large));
   end Scratch_Result;

   function Window (Nx, Nk : Size; M : Mode) return Window_Result is
      Total : Size;
      Ok   : Boolean;
   begin
      if Nx = 0 then
         return Win_Fail (Invalid ("nx", "must not be 0"));
      end if;
      if Nk = 0 then
         return Win_Fail (Invalid ("nk", "must not be 0"));
      end if;
      case M is
         when Full  =>
            Full_Len (Nx, Nk, Total, Ok);
            if not Ok then
               return Win_Fail (Too_Large);
            end if;
            return (Ok => True, Start => 0, Length => Total);

         when Same  =>
            return (Ok => True, Start => (Nk - 1) / 2, Length => Nx);

         when Valid =>
            if Nk <= Nx then
               return (Ok => True, Start => Nk - 1, Length => Nx - Nk + 1);
            end if;
            return Win_Fail (Invalid ("nk", "mode valid needs nk <= nx"));
      end case;
   end Window;

   function Output_Len (Nx, Nk : Size; M : Mode) return Size_Result is
      W : constant Window_Result := Window (Nx, Nk, M);
   begin
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      return (Ok => True, Value => W.Length);
   end Output_Len;

   function Check_Linear
     (Nx, Nk : Size; M : Mode; Out_Len : Size) return Window_Result is
   begin
      if Nx = 0 then
         return Win_Fail (Invalid ("x", "must not be empty"));
      end if;
      if Nk = 0 then
         return Win_Fail (Invalid ("k", "must not be empty"));
      end if;
      if M = Valid and then Nk > Nx then
         return
           Win_Fail
             (Invalid ("k", "mode valid needs k.len() <= x.len()"));
      end if;
      declare
         W : constant Window_Result := Window (Nx, Nk, M);
      begin
         if not W.Ok then
            return W;
         end if;
         if Out_Len < W.Length then
            return
              Win_Fail
                (Invalid
                   ("out", "the slice is too short (see the length helper)"));
         end if;
         return W;
      end;
   end Check_Linear;

   function Fft_Len (Nx, Nk : Size) return Size_Result is
      W : constant Window_Result := Window (Nx, Nk, Full);
      P : Size;
      Ok : Boolean;
   begin
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      Pow2 (W.Length, P, Ok);
      return (if Ok then (Ok => True, Value => P) else Fail (Too_Large));
   end Fft_Len;

   function Fft_Scratch_Len (Nx, Nk : Size) return Size_Result is
      L : constant Size_Result := Fft_Len (Nx, Nk);
   begin
      return (if L.Ok then Scratch_Result (L.Value) else L);
   end Fft_Scratch_Len;

   function Oa_Block_Len (Nx, Nk : Size) return Size_Result is
      L  : constant Size_Result := Fft_Len (Nx, Nk);
      P  : Size;
      Ok : Boolean;
   begin
      if not L.Ok then
         return L;
      end if;
      if Nk > Max / 8 then
         return L;
      end if;
      Pow2 (Nk * 8, P, Ok);
      if not Ok then
         return L;
      end if;
      return (Ok => True, Value => Size'Min (P, L.Value));
   end Oa_Block_Len;

   function Oa_Scratch_Len (Nx, Nk : Size) return Size_Result is
      N : constant Size_Result := Oa_Block_Len (Nx, Nk);
   begin
      return (if N.Ok then Scratch_Result (N.Value) else N);
   end Oa_Scratch_Len;

   function Stream_Scratch_Len (Nk, Block : Size) return Size_Result is
      Full, P : Size;
      Ok      : Boolean;
   begin
      if Nk = 0 then
         return Fail (Invalid ("nk", "must not be 0"));
      end if;
      if Block = 0 then
         return Fail (Invalid ("block", "must not be 0"));
      end if;
      Full_Len (Block, Nk, Full, Ok);
      if not Ok then
         return Fail (Too_Large);
      end if;
      Pow2 (Full, P, Ok);
      if not Ok then
         return Fail (Too_Large);
      end if;
      return Scratch_Result (P);
   end Stream_Scratch_Len;

   function Wiener_Scratch_Len (Ny : Size) return Size_Result is
   begin
      if not Is_Pow2 (Ny) then
         return Fail (Invalid ("ny", "must be a power of two"));
      end if;
      return Scratch_Result (Ny);
   end Wiener_Scratch_Len;

end Ricemath_Conv.Modes;
