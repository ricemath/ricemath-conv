--  The cost model of the linear methods and the deterministic method
--  choice (src/method.rs). All arithmetic saturates at Size'Last, so a
--  cost that does not fit is Size'Last. The cost is a stated model, not a
--  measurement.

with Ricemath_Conv.Modes;

package Ricemath_Conv.Methods
  with SPARK_Mode => On
is

   --  A method, or the error that says why there is none.
   type Method_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Method := Direct;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Formula: Direct d nx nk, d = 2 (real) or 8 (complex samples);
   --  Fft 30 (L / 2) log2 L + 6 L, L = Fft_Len (nx, nk); Overlap_Add
   --  (1 + 2 b) 10 (N / 2) log2 N + b 6 N, N = Oa_Block_Len (nx, nk),
   --  b = ceil (nx / (N - nk + 1)). Units: real operations. Errors:
   --  Invalid_Input nx, then nk, when 0; No_Value for Fft or Overlap_Add
   --  when the length helper fails. An overflowing cost is Size'Last.
   function Method_Cost
     (M : Method; Nx, Nk : Modes.Size; Complex : Boolean)
      return Modes.Size_Result;

   --  Formula: Direct when Finite is False (after the checks of the
   --  lengths); else the method of the least Method_Cost among Direct,
   --  Fft, Overlap_Add in this order, a later one only when strictly
   --  less; a method whose cost is an error is skipped. Units: none.
   --  Errors: Invalid_Input nx, then nk, when 0.
   function Choose_Method
     (Nx, Nk : Modes.Size; Complex, Finite : Boolean) return Method_Result;

end Ricemath_Conv.Methods;
