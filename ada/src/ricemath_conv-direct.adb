package body Ricemath_Conv.Direct is

   use Modes;

   --  The direct sum of full output T; Correlate uses the kernel
   --  conj (k (nk - 1 - j)).
   generic
      type Sample is private;
      type Samples is array (Natural range <>) of Sample;
      Zero : Sample;
      with function "+" (A, B : Sample) return Sample is <>;
      with function "*" (A, B : Sample) return Sample is <>;
      with function Conj (A : Sample) return Sample is <>;
   function Sum
     (X, K : Samples; T : Size; Correlate : Boolean) return Sample;

   function Sum
     (X, K : Samples; T : Size; Correlate : Boolean) return Sample
   is
      Nx  : constant Size := Size (X'Length);
      Nk  : constant Size := Size (K'Length);
      Jlo : constant Size := (if T >= Nx then T - (Nx - 1) else 0);
      Jhi : constant Size := Size'Min (T, Nk - 1);
      Acc : Sample := Zero;
   begin
      for J in Jlo .. Jhi loop
         declare
            Xi : constant Natural := X'First + Natural (T - J);
         begin
            if Correlate then
               Acc := Acc + Conj (K (K'First + Natural (Nk - 1 - J))) * X (Xi);
            else
               Acc := Acc + K (K'First + Natural (J)) * X (Xi);
            end if;
         end;
      end loop;
      return Acc;
   end Sum;

   function Real_Sum is new
     Sum (Real_Type, RT.Real_Array, 0.0, "+", "*", RT.Conj);

   function Complex_Sum is new
     Sum (RT.Complex, RT.Complex_Array, RT.Zero, RT.Conj => RT.Conj);

end Ricemath_Conv.Direct;
