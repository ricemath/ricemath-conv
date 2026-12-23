--  The output modes, the methods and the length helpers of every function
--  (src/mode.rs). A length is a 64-bit unsigned value, as usize in Rust.
--  All lengths are checked: a length that does not fit is a No_Value error.
--  The signal has nx >= 1 samples, the kernel nk >= 1. The full output has
--  nx + nk - 1 samples.

package Ricemath_Conv.Modes
  with SPARK_Mode => On
is

   type Size is mod 2**64;

   --  A length, or the error that says why there is none.
   type Size_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Size := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The part of the full output as (Start, Length).
   type Window_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Start  : Size := 0;
            Length : Size := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Formula: Full nx + nk - 1; Same nx; Valid nx - nk + 1. Units:
   --  samples. Errors: Invalid_Input nx or nk when 0; nk when Mode is
   --  Valid and nk > nx; No_Value when nx + nk - 1 does not fit.
   function Window (Nx, Nk : Size; M : Mode) return Window_Result;

   function Output_Len (Nx, Nk : Size; M : Mode) return Size_Result;

   --  The input rules of a linear function, in this order: x and k not
   --  empty; k not longer than x for Valid (name k); the full length
   --  fits; Out_Len at least the output length (name out).
   function Check_Linear
     (Nx, Nk : Size; M : Mode; Out_Len : Size) return Window_Result;

   --  Formula: the smallest power of two >= nx + nk - 1. Units: samples.
   --  Errors: Invalid_Input nx or nk when 0; No_Value when it does not fit.
   function Fft_Len (Nx, Nk : Size) return Size_Result;

   --  Formula: 2 L + L / 2 complex values, L = Fft_Len (nx, nk).
   --  Errors: those of Fft_Len; No_Value when the result does not fit.
   function Fft_Scratch_Len (Nx, Nk : Size) return Size_Result;

   --  Formula: min (L, P), L = Fft_Len (nx, nk), P the smallest power of
   --  two >= 8 nk (L when 8 nk or P does not fit). Units: samples.
   --  Errors: those of Fft_Len.
   function Oa_Block_Len (Nx, Nk : Size) return Size_Result;

   --  Formula: 2 N + N / 2 complex values, N = Oa_Block_Len (nx, nk).
   --  Errors: those of Fft_Len; No_Value when the result does not fit.
   function Oa_Scratch_Len (Nx, Nk : Size) return Size_Result;

   --  Formula: 2 N + N / 2 complex values, N the smallest power of two
   --  >= block + nk - 1. Errors: Invalid_Input nk, then block, when 0;
   --  No_Value when a length does not fit.
   function Stream_Scratch_Len (Nk, Block : Size) return Size_Result;

   --  Formula: 2 ny + ny / 2 complex values. Errors: Invalid_Input ny
   --  when 0 or not a power of two; No_Value when it does not fit.
   function Wiener_Scratch_Len (Ny : Size) return Size_Result;

end Ricemath_Conv.Modes;
