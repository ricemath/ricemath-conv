with Ada.Unchecked_Conversion;

package body Ricemath_Conv.Exact is

   use Modes;

   type U128 is mod 2**128;

   function To_Int is new Ada.Unchecked_Conversion (U128, Int_128);

   Direct_Limit : constant := 32;

   Max_Log_Len : constant := 2**23;

   Too_Short : constant String :=
     "the slice is too short (see the length helper)";

   type Prime_Root is record
      P : Size;
      G : Size;
   end record;

   Primes : constant array (1 .. 5) of Prime_Root :=
     [(998_244_353, 3),
      (469_762_049, 3),
      (167_772_161, 3),
      (754_974_721, 11),
      (2_013_265_921, 31)];

   type Prime_List is array (1 .. 5) of Size;

   function Fail (Name, Reason : String) return Size_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Uses_Direct (Nx, Nk : Size) return Boolean
   is (Size'Min (Nx, Nk) <= Direct_Limit);

   function Exact_Scratch_Len (Nx, Nk : Size) return Size_Result is
      Nout : Size;
      L    : Size := 1;
   begin
      if Nx = 0 then
         return Fail ("x", "must not be empty");
      elsif Nk = 0 then
         return Fail ("k", "must not be empty");
      elsif Nx > Size'Last - Nk then
         return (Ok => False, Failure => Too_Large);
      end if;
      Nout := Nx + Nk - 1;
      if Uses_Direct (Nx, Nk) then
         return (Ok => True, Value => 0);
      elsif Nout > Max_Log_Len then
         return (Ok => False, Failure => Too_Large);
      end if;
      while L < Nout loop
         L := L * 2;
      end loop;
      return (Ok => True, Value => 2 * L + 5 * Nout);
   end Exact_Scratch_Len;

   function Max_Abs (V : Int_64_Array) return U128 is
      M : U128 := 0;
      A : U128;
   begin
      for E of V loop
         A := (if E < 0 then U128 (-(E + 1)) + 1 else U128 (E));
         M := U128'Max (M, A);
      end loop;
      return M;
   end Max_Abs;

   --  The bound min (nx, nk) max |x| max |k|; Ok is False when it passes
   --  Int_128'Last (a product that would wrap counts as too large).
   procedure Bound_Fits (X, K : Int_64_Array; Ok : out Boolean) is
      Mx      : constant U128 := Max_Abs (X);
      Mk      : constant U128 := Max_Abs (K);
      Shorter : constant U128 := U128 (Natural'Min (X'Length, K'Length));
      Limit   : constant U128 := 2**127 - 1;
      Prod    : U128;
   begin
      Ok := False;
      if Mx /= 0 and then Mk > Limit / Mx then
         return;
      end if;
      Prod := Mx * Mk;
      if Prod /= 0 and then Shorter > Limit / Prod then
         return;
      end if;
      Ok := Prod * Shorter <= Limit;
   end Bound_Fits;

   function Mul_Mod (A, B, P : Size) return Size
   is (A * B mod P);

   function Pow_Mod (Base, Exp, P : Size) return Size is
      B : Size := Base mod P;
      E : Size := Exp;
      R : Size := 1;
   begin
      while E > 0 loop
         if E mod 2 = 1 then
            R := Mul_Mod (R, B, P);
         end if;
         B := Mul_Mod (B, B, P);
         E := E / 2;
      end loop;
      return R;
   end Pow_Mod;

   function Residue (V : Int_64; P : Size) return Size
   is (Size (Int_128 (V) mod Int_128 (P)));

   --  The bit-reversal order of A (a power-of-two length).
   procedure Bit_Reverse (A : in out Word_Array) is
      N   : constant Size := Size (A'Length);
      F   : constant Natural := A'First;
      J   : Size := 0;
      Bit : Size;
      Tmp : Size;
   begin
      for I in 1 .. N - 1 loop
         Bit := N / 2;
         while (J and Bit) /= 0 loop
            J := J xor Bit;
            Bit := Bit / 2;
         end loop;
         J := J xor Bit;
         if I < J then
            Tmp := A (F + Natural (I));
            A (F + Natural (I)) := A (F + Natural (J));
            A (F + Natural (J)) := Tmp;
         end if;
      end loop;
   end Bit_Reverse;

   --  The in-place NTT of a power-of-two length; the inverse includes the
   --  factor 1 / n.
   procedure Ntt (A : in out Word_Array; P, G : Size; Inverse : Boolean) is
      N   : constant Size := Size (A'Length);
      F   : constant Natural := A'First;
      Len : Size := 2;
      Wl  : Size;
      W   : Size;
      T   : Size;
   begin
      Bit_Reverse (A);
      while Len <= N loop
         Wl := Pow_Mod (G, (P - 1) / Len, P);
         if Inverse then
            Wl := Pow_Mod (Wl, P - 2, P);
         end if;
         for Chunk in 0 .. N / Len - 1 loop
            W := 1;
            for Q in 0 .. Len / 2 - 1 loop
               declare
                  Lo : constant Natural := F + Natural (Chunk * Len + Q);
                  Hi : constant Natural := Lo + Natural (Len / 2);
               begin
                  T := Mul_Mod (A (Hi), W, P);
                  A (Hi) := (A (Lo) + P - T) mod P;
                  A (Lo) := (A (Lo) + T) mod P;
                  W := Mul_Mod (W, Wl, P);
               end;
            end loop;
         end loop;
         Len := Len * 2;
      end loop;
      if Inverse then
         Wl := Pow_Mod (N, P - 2, P);
         for E of A loop
            E := Mul_Mod (E, Wl, P);
         end loop;
      end if;
   end Ntt;

   procedure Direct_Sum (X, K : Int_64_Array; Output : in out Int_128_Array) is
      Nout : constant Natural := X'Length + K'Length - 1;
      O    : constant Natural := Output'First;
      At_T : Natural;
   begin
      for I in 0 .. Nout - 1 loop
         Output (O + I) := 0;
      end loop;
      for I in 0 .. X'Length - 1 loop
         for J in 0 .. K'Length - 1 loop
            At_T := O + I + J;
            Output (At_T) :=
              Output (At_T)
              + Int_128 (X (X'First + I)) * Int_128 (K (K'First + J));
         end loop;
      end loop;
   end Direct_Sum;

   --  The number of primes whose product exceeds four times Bound.
   function Prime_Count (Bound : U128) return Positive is
      Need  : U128;
      M     : U128 := 1;
      Count : Positive := 1;
   begin
      if Bound / 2**120 /= 0 then
         return Primes'Length;
      end if;
      Need := Bound * 4;
      Count := 1;
      for Item of Primes loop
         if M > U128'Last / U128 (Item.P) then
            M := U128'Last;
         else
            M := M * U128 (Item.P);
         end if;
         exit when M > Need;
         Count := Count + 1;
      end loop;
      return Positive'Min (Count, Primes'Length);
   end Prime_Count;

   --  The mixed-radix digits (in place, C (Base .. Base + Count - 1)) of
   --  the residues of one output, then the signed value.
   function Garner
     (C     : in out Word_Array;
      Base  : Natural;
      Count : Positive;
      Ps    : Prime_List;
      Invs  : Prime_List) return Int_128
   is
      S      : Size;
      Weight : U128 := 1;
      Value  : U128 := 0;
      Frac   : Long_Float := 0.0;
   begin
      for I in 1 .. Count - 1 loop
         S := C (Base + I - 1) mod Ps (I + 1);
         for J in reverse 1 .. I - 1 loop
            S := (S * Ps (J) + C (Base + J - 1)) mod Ps (I + 1);
         end loop;
         C (Base + I) :=
           Mul_Mod
             ((C (Base + I) + Ps (I + 1) - S) mod Ps (I + 1),
              Invs (I + 1),
              Ps (I + 1));
      end loop;
      for I in 1 .. Count loop
         Value := Value + U128 (C (Base + I - 1)) * Weight;
         Weight := Weight * U128 (Ps (I));
         Frac := (Frac + Long_Float (C (Base + I - 1))) / Long_Float (Ps (I));
      end loop;
      if Frac > 0.5 then
         Value := Value - Weight;
      end if;
      return To_Int (Value);
   end Garner;

   function Pow2_Not_Below (N : Natural) return Natural is
      L : Natural := 1;
   begin
      while L < N loop
         L := L * 2;
      end loop;
      return L;
   end Pow2_Not_Below;

   --  The residues of the product modulo the first Count primes. The
   --  residue of output o and prime i goes to Scratch (Res + o * Count +
   --  i - 1), with Res = First + 2 L.
   procedure Residues
     (X, K    : Int_64_Array;
      Count   : Positive;
      Scratch : in out Word_Array;
      Ps      : out Prime_List;
      Invs    : out Prime_List)
   is
      Nout : constant Natural := X'Length + K'Length - 1;
      L    : constant Natural := Pow2_Not_Below (Nout);
      F    : constant Natural := Scratch'First;
      Res  : constant Natural := F + 2 * L;
      A    : Word_Array renames Scratch (F .. F + L - 1);
      B    : Word_Array renames Scratch (F + L .. F + 2 * L - 1);
   begin
      Ps := [others => 1];
      Invs := [others => 1];
      for I in 1 .. Count loop
         declare
            P      : constant Size := Primes (I).P;
            G      : constant Size := Primes (I).G;
            Prefix : Size := 1;
         begin
            Ps (I) := P;
            for Q in 0 .. L - 1 loop
               A (A'First + Q) :=
                 (if Q < X'Length then Residue (X (X'First + Q), P) else 0);
               B (B'First + Q) :=
                 (if Q < K'Length then Residue (K (K'First + Q), P) else 0);
            end loop;
            Ntt (A, P, G, False);
            Ntt (B, P, G, False);
            for Q in 0 .. L - 1 loop
               A (A'First + Q) :=
                 Mul_Mod (A (A'First + Q), B (B'First + Q), P);
            end loop;
            Ntt (A, P, G, True);
            for O in 0 .. Nout - 1 loop
               Scratch (Res + O * Count + I - 1) := A (A'First + O);
            end loop;
            for Q in 1 .. I - 1 loop
               Prefix := Mul_Mod (Prefix, Primes (Q).P mod P, P);
            end loop;
            Invs (I) := Pow_Mod (Prefix, P - 2, P);
         end;
      end loop;
   end Residues;

   --  The input checks of Convolve_Exact, in the order of the Rust code.
   procedure Check
     (X, K    : Int_64_Array;
      Out_Len : Natural;
      Scr_Len : Natural;
      Result  : out Size_Result)
   is
      Need : Size_Result;
      Fits : Boolean;
   begin
      Result := (Ok => True, Value => Size (X'Length + K'Length - 1));
      if X'Length = 0 then
         Result := Fail ("x", "must not be empty");
      elsif K'Length = 0 then
         Result := Fail ("k", "must not be empty");
      elsif Out_Len < X'Length + K'Length - 1 then
         Result := Fail ("out", Too_Short);
      else
         Bound_Fits (X, K, Fits);
         if not Fits then
            Result := Fail ("x", "the result can pass i128");
            return;
         end if;
         Need := Exact_Scratch_Len (Size (X'Length), Size (K'Length));
         if not Need.Ok then
            Result := Need;
         elsif Size (Scr_Len) < Need.Value then
            Result := Fail ("scratch", Too_Short);
         end if;
      end if;
   end Check;

   procedure Convolve_Exact
     (X, K    : Int_64_Array;
      Output  : in out Int_128_Array;
      Scratch : in out Word_Array;
      Result  : out Size_Result) is
   begin
      Check (X, K, Output'Length, Scratch'Length, Result);
      if not Result.Ok then
         return;
      elsif Uses_Direct (Size (X'Length), Size (K'Length)) then
         Direct_Sum (X, K, Output);
         return;
      end if;
      declare
         Nout  : constant Natural := X'Length + K'Length - 1;
         Bound : constant U128 :=
           Max_Abs (X)
           * Max_Abs (K)
           * U128 (Natural'Min (X'Length, K'Length));
         Count : constant Positive := Prime_Count (Bound);
         Res   : constant Natural :=
           Scratch'First + 2 * Pow2_Not_Below (Nout);
         Ps    : Prime_List;
         Invs  : Prime_List;
      begin
         Residues (X, K, Count, Scratch, Ps, Invs);
         for O in 0 .. Nout - 1 loop
            Output (Output'First + O) :=
              Garner (Scratch, Res + O * Count, Count, Ps, Invs);
         end loop;
      end;
   end Convolve_Exact;

end Ricemath_Conv.Exact;
