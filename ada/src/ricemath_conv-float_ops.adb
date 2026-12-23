with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conv.Float_Ops is

   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Epsilon return Real
   is (2.0 ** (1 - Real'Machine_Mantissa));

   function Min_Positive return Real
   is (2.0 ** (Real'Machine_Emin - 1));

   function Mantissa_Digits return Positive
   is (Real'Machine_Mantissa);

   function Big return Real
   is (Real'Last);

   function Infinity return Real
   is (Big * 2.0);

   function NaN return Real is
      Inf : constant Real := Infinity;
   begin
      return Inf - Inf;
   end NaN;

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Is_NaN (X : Real) return Boolean
   is (not (X = X));

   function Is_Finite (X : Real) return Boolean
   is (X = X and then X >= -Big and then X <= Big);

   function Abs_Of (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return X;
      end if;
      return (if X < 0.0 then -X else X);
   end Abs_Of;

   function Sqrt (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return NaN;
      elsif X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      return Functions.Sqrt (X);
   end Sqrt;

   function Hypot (X, Y : Real) return Real is
      A  : constant Real := Abs_Of (X);
      B  : constant Real := Abs_Of (Y);
      Hi : constant Real := (if A > B then A else B);
      Lo : constant Real := (if A > B then B else A);
      Q  : Real;
   begin
      if (not Is_NaN (A) and then not Is_Finite (A))
        or else (not Is_NaN (B) and then not Is_Finite (B))
      then
         return Infinity;
      elsif Is_NaN (A) or else Is_NaN (B) then
         return NaN;
      elsif Hi = 0.0 then
         return 0.0;
      end if;
      Q := Lo / Hi;
      return Hi * Functions.Sqrt (1.0 + Q * Q);
   end Hypot;

end Ricemath_Conv.Float_Ops;
