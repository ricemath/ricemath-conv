--  The float helpers of the Rust Float trait: constants, conversion,
--  abs, sqrt, hypot and the finite test. Math functions come from
--  Ada.Numerics.Generic_Elementary_Functions. Instances: Float, Long_Float.

generic
   type Real is digits <>;
package Ricemath_Conv.Float_Ops with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  The distance from 1 to the next larger value.
   function Epsilon return Real;

   --  The smallest positive normal value.
   function Min_Positive return Real;

   --  The number of significand bits, the hidden bit included.
   function Mantissa_Digits return Positive;

   --  A quiet NaN.
   function NaN return Real;

   --  The positive infinity.
   function Infinity return Real;

   --  The value nearest to V (round to nearest, ties to even).
   function From_F64 (V : Long_Float) return Real;

   function To_F64 (X : Real) return Long_Float;

   function Is_NaN (X : Real) return Boolean;

   function Is_Finite (X : Real) return Boolean;

   function Abs_Of (X : Real) return Real;

   function Sqrt (X : Real) return Real;

   --  sqrt (X^2 + Y^2) without overflow or underflow of the squares.
   function Hypot (X, Y : Real) return Real;

end Ricemath_Conv.Float_Ops;
