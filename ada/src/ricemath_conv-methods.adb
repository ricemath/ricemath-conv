package body Ricemath_Conv.Methods
  with SPARK_Mode => On
is

   use Modes;

   Max : constant Size := Size'Last;

   function Sat_Mul (A, B : Size) return Size
   is (if A /= 0 and then B > Max / A then Max else A * B);

   function Sat_Add (A, B : Size) return Size
   is (if A > Max - B then Max else A + B);

   --  The number of trailing zero bits of N, N a power of two.
   function Log2 (N : Size) return Size is
      V : Size := N;
      R : Size := 0;
   begin
      while V > 1 loop
         V := V / 2;
         R := R + 1;
      end loop;
      return R;
   end Log2;

   function Fail (E : Error) return Size_Result
   is (Ok => False, Failure => E);

   function Fft_Cost (Nx, Nk : Size) return Size_Result is
      L : constant Size_Result := Fft_Len (Nx, Nk);
   begin
      if not L.Ok then
         return L;
      end if;
      return
        (Ok    => True,
         Value =>
           Sat_Add
             (Sat_Mul (Sat_Mul (30, L.Value / 2), Log2 (L.Value)),
              Sat_Mul (6, L.Value)));
   end Fft_Cost;

   function Oa_Cost (Nx, Nk : Size) return Size_Result is
      N : constant Size_Result := Oa_Block_Len (Nx, Nk);
   begin
      if not N.Ok then
         return N;
      end if;
      declare
         Cap    : constant Size := N.Value - Nk + 1;
         Blocks : constant Size :=
           (if Cap = 0
            then Max
            else Nx / Cap + (if Nx mod Cap /= 0 then 1 else 0));
         Fft    : constant Size :=
           Sat_Mul
             (Sat_Mul
                (Sat_Mul (Sat_Add (1, Sat_Mul (2, Blocks)), 10), N.Value / 2),
              Log2 (N.Value));
      begin
         return
           (Ok    => True,
            Value => Sat_Add (Fft, Sat_Mul (Sat_Mul (Blocks, 6), N.Value)));
      end;
   end Oa_Cost;

   function Method_Cost
     (M : Method; Nx, Nk : Size; Complex : Boolean) return Size_Result is
   begin
      if Nx = 0 then
         return Fail (Invalid ("nx", "must not be 0"));
      elsif Nk = 0 then
         return Fail (Invalid ("nk", "must not be 0"));
      end if;
      case M is
         when Direct      =>
            return
              (Ok    => True,
               Value =>
                 Sat_Mul (Sat_Mul ((if Complex then 8 else 2), Nx), Nk));

         when Fft         =>
            return Fft_Cost (Nx, Nk);

         when Overlap_Add =>
            return Oa_Cost (Nx, Nk);
      end case;
   end Method_Cost;

   function Choose_Method
     (Nx, Nk : Size; Complex, Finite : Boolean) return Method_Result
   is
      First : constant Size_Result := Method_Cost (Direct, Nx, Nk, Complex);
      Best  : Method := Direct;
      Cost  : Size;
   begin
      if not First.Ok then
         return (Ok => False, Failure => First.Failure);
      end if;
      Cost := First.Value;
      if Finite then
         for M in Fft .. Overlap_Add loop
            declare
               C : constant Size_Result := Method_Cost (M, Nx, Nk, Complex);
            begin
               if C.Ok and then C.Value < Cost then
                  Best := M;
                  Cost := C.Value;
               end if;
            end;
         end loop;
      end if;
      return (Ok => True, Value => Best);
   end Choose_Method;

end Ricemath_Conv.Methods;
