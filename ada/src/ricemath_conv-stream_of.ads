--  Streaming linear convolution of one sample type: overlap-save and the
--  direct FIR over caller buffers (src/stream.rs). Instances: real and
--  complex samples, see Ricemath_Conv.Stream.
--
--  Overlap-save: N = the smallest power of two >= block + nk - 1. The
--  scratch is [spectrum: N | work: N | twiddles: N / 2] complex values, at
--  least Stream_Scratch_Len (nk, block). The history holds nk - 1 samples.
--  The outputs of all Process calls followed by Flush are the full linear
--  convolution of the whole input (nx + nk - 1 samples). Accuracy: a norm
--  bound. No check of non-finite input.

with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

generic
   with package RT is new Ricemath_Conv.Real_Types (<>);
   type Sample is private;
   type Samples is array (Natural range <>) of Sample;
   Zero : Sample;
   with function "+" (A, B : Sample) return Sample is <>;
   with function "*" (A, B : Sample) return Sample is <>;
   with function To_Complex (A : Sample) return RT.Complex is <>;
   with function From_Complex (A : RT.Complex) return Sample is <>;
   with
     procedure Load
       (Dst : out RT.Complex_Array; Src : Samples; Reverse_Conj : Boolean);
package Ricemath_Conv.Stream_Of with
    SPARK_Mode => Off  --  Float arithmetic: gnatprove does not prove it.
is

   --  A streaming overlap-save filter. The discriminants borrow the
   --  buffers of the caller. Start must succeed before Process or Flush.
   type Overlap_Save
     (Scratch : not null access RT.Complex_Array;
      History : not null access Samples)
   is
     limited private;

   --  Formula: loads the spectrum of k (FFT of length N) and sets the
   --  history to zeros. Units: those of k. Errors: Invalid_Input, in
   --  this order: k empty (name k); block 0 (name block); scratch too
   --  short (name scratch); history not of length nk - 1 (name history).
   --  No_Value when N does not fit.
   procedure Start
     (S      : in out Overlap_Save;
      K      : Samples;
      Block  : Modes.Size;
      Result : out Status);

   --  Formula: work = history followed by input, zero padded to N; FFT;
   --  times the spectrum; inverse FFT; output (i) = work (nk - 1 + i)
   --  / N for i < m = input length. The history becomes the last nk - 1
   --  samples of history followed by input. Units: input times kernel.
   --  Errors: Invalid_Input input when empty or longer than block;
   --  output when shorter than input. Only output (0 .. m - 1) is
   --  written. Result.Value is m.
   procedure Process
     (S      : in out Overlap_Save;
      Input  : Samples;
      Output : in out Samples;
      Result : out Modes.Size_Result);

   --  Formula: feeds zero blocks of min (block, left) samples until nk - 1
   --  outputs are written, then the history is zeros again. Units: input
   --  times kernel. Errors: Invalid_Input output when shorter than
   --  nk - 1. Result.Value is nk - 1.
   procedure Flush
     (S      : in out Overlap_Save;
      Output : in out Samples;
      Result : out Modes.Size_Result);

   --  Formula: the full linear convolution of x with k, sum over j of
   --  k (j) x (t - j), in blocks of block samples; Out_Data (0 .. nx + nk
   --  - 2) is written. Units: those of x times those of k. Errors:
   --  Invalid_Input, in this order: x empty; k empty; block 0; scratch too
   --  short; history of the wrong length; out_data shorter than nx + nk - 1
   --  (name out). No_Value when a length does not fit. Result.Value is
   --  nx + nk - 1.
   procedure Overlap_Save_All
     (X        : Samples;
      K        : Samples;
      Block    : Modes.Size;
      Out_Data : in out Samples;
      Scratch  : aliased in out RT.Complex_Array;
      History  : aliased in out Samples;
      Result   : out Modes.Size_Result);

   --  A zero-latency FIR with caller history, newest sample first. The
   --  sums use ascending kernel indices, as Direct_Sums.
   type Direct_Fir
     (K       : not null access constant Samples;
      History : not null access Samples)
   is
     limited private;

   --  Formula: zeros the nk - 1 history samples. Errors: Invalid_Input k
   --  when empty, then history when not of length nk - 1.
   procedure Start (F : in out Direct_Fir; Result : out Status);

   --  Formula: output (i) = sum over j of k (j) x (i - j), the samples
   --  before the stream start being absent. Units: input times kernel.
   --  Errors: Invalid_Input input when empty, then output when shorter
   --  than input; no state changes. Result.Value is the input length.
   procedure Process
     (F      : in out Direct_Fir;
      Input  : Samples;
      Output : in out Samples;
      Result : out Modes.Size_Result);

   --  Formula: the last nk - 1 outputs, then the history is zeros.
   --  Errors: Invalid_Input output when shorter than nk - 1, without a
   --  change of state. Result.Value is nk - 1.
   procedure Flush
     (F      : in out Direct_Fir;
      Output : in out Samples;
      Result : out Modes.Size_Result);

   --  Formula: the full direct convolution, bit for bit as Direct_Sums,
   --  nx + nk - 1 samples; the history is zeros after the call. Errors:
   --  Invalid_Input, in this order: x empty; k empty; history of the wrong
   --  length; out_data shorter than nx + nk - 1 (name out). No_Value when
   --  a length does not fit. Errors leave all buffers unchanged.
   procedure Direct_Fir_All
     (X        : Samples;
      K        : aliased Samples;
      Out_Data : in out Samples;
      History  : aliased in out Samples;
      Result   : out Modes.Size_Result);

private

   type Overlap_Save
     (Scratch : not null access RT.Complex_Array;
      History : not null access Samples)
   is limited record
      Ready : Boolean := False;
      Nk    : Natural := 0;
      Block : Natural := 0;
      N     : Natural := 0;
   end record;

   type Direct_Fir
     (K       : not null access constant Samples;
      History : not null access Samples)
   is limited record
      Seen : Natural := 0;
   end record;

end Ricemath_Conv.Stream_Of;
