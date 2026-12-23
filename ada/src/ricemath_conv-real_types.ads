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
