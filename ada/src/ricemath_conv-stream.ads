--  The public streaming functions of src/stream.rs for real and complex
--  samples: Real_Samples and Complex_Samples each hold Overlap_Save (a
--  type with Start, Process and Flush), Overlap_Save_All, Direct_Fir (a
--  type with Start, Process and Flush) and Direct_Fir_All. Each
--  subprogram has its formula, units and errors in Ricemath_Conv.Stream_Of.

with Ricemath_Conv.Fftconv;
with Ricemath_Conv.Real_Types;
with Ricemath_Conv.Stream_Of;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
package Ricemath_Conv.Stream with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   package F is new Ricemath_Conv.Fftconv (RT);

   use type RT.Complex;
   use type RT.Real;

   package Real_Samples is new
     Ricemath_Conv.Stream_Of
       (RT           => RT,
        Sample       => RT.Real,
        Samples      => RT.Real_Array,
        Zero         => 0.0,
        To_Complex   => RT.To_Complex,
        From_Complex => RT.From_Complex,
        Load         => F.Load);

   package Complex_Samples is new
     Ricemath_Conv.Stream_Of
       (RT           => RT,
        Sample       => RT.Complex,
        Samples      => RT.Complex_Array,
        Zero         => RT.Zero,
        To_Complex   => RT.To_Complex,
        From_Complex => RT.From_Complex,
        Load         => F.Load);

end Ricemath_Conv.Stream;
