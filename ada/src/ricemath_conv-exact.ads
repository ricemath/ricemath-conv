--  Exact integer convolution: 64-bit signed samples, 128-bit signed
--  result (src/exact.rs). The method is a number-theoretic transform
--  modulo several primes below 2**32 and the Chinese remainder theorem in
--  Garner form. Up to 32 taps in the shorter input the direct sum is
--  used. Exact integers have no uncertainty form.

with Ricemath_Conv.Modes;

package Ricemath_Conv.Exact with
    SPARK_Mode => Off  --  128-bit modular arithmetic: not proved.
is

   type Int_64 is range -2**63 .. 2**63 - 1;

   type Int_128 is range -2**127 .. 2**127 - 1;

   type Int_64_Array is array (Natural range <>) of Int_64;

   type Int_128_Array is array (Natural range <>) of Int_128;

   type Word_Array is array (Natural range <>) of Modes.Size;

   --  Formula: 0 when min (nx, nk) <= 32 (direct sum), else 2 L + 5 (nx +
   --  nk - 1) with L the power of two not below nx + nk - 1. Units: 64-bit
   --  words. Errors: Invalid_Input x or k when 0 (in this order); No_Value
   --  when a length does not fit, or L passes 2**23.
   function Exact_Scratch_Len (Nx, Nk : Modes.Size) return Modes.Size_Result;

   --  Formula: Output (t) = sum over j of k (j) x (t - j) in Int_128, for
   --  the nx + nk - 1 outputs of mode Full. Units: those of x times those
   --  of k. Errors: Invalid_Input, in this order, before any work: x or k
   --  empty; Output shorter than the output (name out); the bound min (nx,
   --  nk) max |x| max |k| passes Int_128'Last (name x); Scratch shorter
   --  than Exact_Scratch_Len (name scratch). No_Value when a length does
   --  not fit or the transform passes 2**23. Result.Value is nx + nk - 1;
   --  an output tail is not changed.
   procedure Convolve_Exact
     (X, K    : Int_64_Array;
      Output  : in out Int_128_Array;
      Scratch : in out Word_Array;
      Result  : out Modes.Size_Result);

end Ricemath_Conv.Exact;
