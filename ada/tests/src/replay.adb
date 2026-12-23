with Ada.Numerics.Long_Elementary_Functions;

package body Replay is

   Big : constant Long_Float := Long_Float'Last;

   function Is_NaN (X : Long_Float) return Boolean
   is (not (X = X));

   function Is_Finite (X : Long_Float) return Boolean
   is (X = X and then X >= -Big and then X <= Big);

   function Same_Class (Got, Want : Long_Float) return Boolean
   is (if Is_NaN (Want)
       then Is_NaN (Got)
       else not Is_NaN (Got) and then Got = Want);

   function Within
     (Got, Want, Factor, Scale, Eps, Tiny : Long_Float) return Boolean
   is (Is_Finite (Got)
       and then Is_Finite (Want)
       and then abs (Got - Want) <= Factor * (Eps * Scale + Tiny));

   function Norm_Of_Differences
     (Got, Want : Fixture.Float_Vectors.Vector) return Long_Float
   is
      Biggest : Long_Float := 0.0;
      Sum     : Long_Float := 0.0;
   begin
      for I in 1 .. Natural (Got.Length) loop
         Biggest := Long_Float'Max (Biggest, abs (Got (I) - Want (I)));
      end loop;
      if Biggest = 0.0 or else not Is_Finite (Biggest) then
         return Biggest;
      end if;
      for I in 1 .. Natural (Got.Length) loop
         Sum := Sum + ((Got (I) - Want (I)) / Biggest) ** 2;
      end loop;
      return Biggest * Ada.Numerics.Long_Elementary_Functions.Sqrt (Sum);
   end Norm_Of_Differences;

   function Value_Ok
     (Got, Want, Factor, Scale, Eps, Tiny : Long_Float) return Boolean
   is (if Is_Finite (Want)
       then Within (Got, Want, Factor, Scale, Eps, Tiny)
       else Same_Class (Got, Want));

end Replay;
