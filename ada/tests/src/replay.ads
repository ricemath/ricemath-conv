--  Test code: the comparison rules of the replay of the Rust tests. A
--  value passes when it is within K (eps scale + tiny) of the expected
--  value (elem), or the norm of the differences is (norm). An expected
--  value that is not finite needs the same class: NaN, or the same
--  infinity.

with Fixture;

package Replay is

   function Is_NaN (X : Long_Float) return Boolean;

   function Is_Finite (X : Long_Float) return Boolean;

   function Same_Class (Got, Want : Long_Float) return Boolean;

   --  |Got - Want| <= Factor * (Eps * Scale + Tiny); False for NaN.
   function Within
     (Got, Want, Factor, Scale, Eps, Tiny : Long_Float) return Boolean;

   --  The 2-norm of the differences, without overflow of the squares.
   function Norm_Of_Differences
     (Got, Want : Fixture.Float_Vectors.Vector) return Long_Float;

   --  One value: the class rule when Want is not finite, else Within.
   function Value_Ok
     (Got, Want, Factor, Scale, Eps, Tiny : Long_Float) return Boolean;

end Replay;
