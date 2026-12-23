--  The types that depend on the float type: Complex and the value result.
--  Instances: Float and Long_Float.

generic
   type Real is digits <>;
package Ricemath_Conv.Real_Types with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   type Complex is record
      Re : Real := 0.0;
      Im : Real := 0.0;
   end record;

   Zero : constant Complex := (Re => 0.0, Im => 0.0);

   function New_Complex (Re, Im : Real) return Complex
   is (Re => Re, Im => Im);


   --  Arrays of samples. The index of the first sample may be any Natural.
   type Real_Array is array (Natural range <>) of Real;

   type Complex_Array is array (Natural range <>) of Complex;

   --  Complex arithmetic as src/complex.rs: the same operations, in the
   --  same order. A real sample uses the operators of Real.
   function "+" (A, B : Complex) return Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "-" (A, B : Complex) return Complex
   is (Re => A.Re - B.Re, Im => A.Im - B.Im);

   function "*" (A, B : Complex) return Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Scale (A : Complex; S : Real) return Complex
   is (Re => A.Re * S, Im => A.Im * S);

   --  The conjugate. A real sample is its own conjugate.
   function Conj (A : Complex) return Complex
   is (Re => A.Re, Im => -A.Im);

   function Conj (A : Real) return Real
   is (A);

   function Is_Finite (A : Real) return Boolean
   is (A = A and then A >= -Real'Last and then A <= Real'Last);

   function Is_Finite (A : Complex) return Boolean
   is (Is_Finite (A.Re) and then Is_Finite (A.Im));

   --  A sample as a complex value, and back (the real part).
   function To_Complex (A : Real) return Complex
   is (Re => A, Im => 0.0);

   function To_Complex (A : Complex) return Complex
   is (A);

   function From_Complex (A : Complex) return Real
   is (A.Re);

   function From_Complex (A : Complex) return Complex
   is (A);

   --  A value, or the error that says why there is none.
   type Value_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

end Ricemath_Conv.Real_Types;
