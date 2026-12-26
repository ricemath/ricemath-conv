# Ada package ricemath_conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package works on lists of numbers, such as a day of temperature readings.
It smooths them, finds patterns in them, and undoes blurring.
You can use it to remove hiss from a recording, to sharpen a blurred instrument reading, or to find an echo in a received signal.
It is a native Ada 2022 port of the Rust crate `ricemath-conv`.
It needs no other package, and it does not use the heap for its errors.

## Install

The crate is not in the Alire index yet, so `alr with ricemath_conv` alone fails.
Use a copy of this repository. With Alire, add the crate from the copy:

```sh
alr with ricemath_conv --use=<path of the copy>/ada
```

Or add the project file to your own project file:

```ada
with "ricemath_conv/ada/ricemath_conv.gpr";
```

Build with `gprbuild`. The Ada version is Ada 2022 (`-gnat2022`).

## Quick start

The program below sizes the output, convolves a signal with a kernel, correlates it, and then makes one error on purpose.
The text under the program is the output that it prints.
A test keeps the program and its output equal to this page.
All numbers are test numbers.

<!-- code of ada/examples/quick_start.adb -->

```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Conv;
with Ricemath_Conv.Direct_Sums;
with Ricemath_Conv.Modes;
with Ricemath_Conv.Real_Types;

procedure Quick_Start is
   use Ricemath_Conv;
   use type Ricemath_Conv.Modes.Size;

   package RT is new Ricemath_Conv.Real_Types (Long_Float);
   package Sums is new Ricemath_Conv.Direct_Sums (RT);

   Signal : constant RT.Real_Array := [1.0, 2.0, 3.0];
   Kernel : constant RT.Real_Array := [1.0, 1.0];
   Size   : constant Modes.Size_Result :=
     Modes.Output_Len (Signal'Length, Kernel'Length, Full);

   procedure Show (Label : String; Values : RT.Real_Array) is
   begin
      Ada.Text_IO.Put (Label & "=");
      for I in Values'Range loop
         Ada.Long_Float_Text_IO.Put
           (Values (I), Fore => 1, Aft => 1, Exp => 0);
         Ada.Text_IO.Put (if I = Values'Last then "" else " ");
      end loop;
      Ada.Text_IO.New_Line;
   end Show;
begin
   if Size.Ok then
      declare
         Result : Modes.Size_Result;
         Output : RT.Real_Array (0 .. Natural (Size.Value) - 1) :=
           [others => 0.0];
      begin
         Ada.Text_IO.Put_Line
           ("samples="
            & Ada.Strings.Fixed.Trim (Size.Value'Image, Ada.Strings.Left));
         Sums.Convolve (Signal, Kernel, Full, Output, Result);
         Show ("convolve", Output);
         Sums.Correlate (Signal, Kernel, Full, Output, Result);
         Show ("correlate", Output);
      end;
   end if;

   --  Valid mode needs a kernel that is not longer than the signal.
   declare
      Bad : constant Modes.Size_Result := Modes.Output_Len (1, 2, Valid);
   begin
      if not Bad.Ok then
         Ada.Text_IO.Put_Line ("error: " & Display (Bad.Failure));
      end if;
   end;
end Quick_Start;
```

<!-- expected output of ada/examples/quick_start.adb -->

```text
samples=4
convolve=1.0 3.0 5.0 3.0
correlate=1.0 3.0 5.0 3.0
error: invalid input nk: mode valid needs nk <= nx
```

## Functions

Each function is in a generic package.
Instantiate `Ricemath_Conv.Real_Types` with `Float` or `Long_Float`.
Then instantiate the package that you need with that instance.
The functions that are not generic are `Ricemath_Conv.Modes`, `Ricemath_Conv.Methods`, `Ricemath_Conv.Exact` and `Ricemath_Conv.Volume` (the three-dimensional forms).
Most functions have one form for real samples and one form for complex samples.
The call shown is the form for real samples.

This table gives the Ada name of each function of the Rust crate:

| Rust function | Ada function |
|---|---|
| `convolve` | `Convolve` |
| `correlate` | `Correlate` |
| `fftconvolve` | `Fftconvolve` |
| `fftcorrelate` | `Fftcorrelate` |
| `oaconvolve` | `Oaconvolve` |
| `oacorrelate` | `Oacorrelate` |
| `convolve_auto` | `Convolve_Auto` |
| `correlate_auto` | `Correlate_Auto` |
| `circular_convolve` | `Circular_Convolve` |
| `circular_correlate` | `Circular_Correlate` |
| `circular_convolve_2d` | `Circular_Convolve_2d` |
| `circular_correlate_2d` | `Circular_Correlate_2d` |
| `convolve_batch` | `Convolve_Batch` |
| `correlate_batch` | `Correlate_Batch` |
| `convolve_axis` | `Convolve_Axis` |
| `correlate_axis` | `Correlate_Axis` |
| `OverlapSave::new` | `Overlap_Save.Start` |
| `OverlapSave::process` | `Overlap_Save.Process` |
| `OverlapSave::flush` | `Overlap_Save.Flush` |
| `DirectFir::new` | `Direct_Fir.Start` |
| `DirectFir::process` | `Direct_Fir.Process` |
| `DirectFir::flush` | `Direct_Fir.Flush` |
| `overlap_save` | `Overlap_Save_All` |
| `direct_fir` | `Direct_Fir_All` |
| `wiener_deconvolve` | `Wiener_Deconvolve` |
| `wiener_deconvolve_nsr` | `Wiener_Deconvolve_Nsr` |
| `tikhonov_gcv` | `Tikhonov_Gcv` |
| `tikhonov_lcurve` | `Tikhonov_Lcurve` |
| `tikhonov_lcurve_u` | `Tikhonov_Lcurve_U` |
| `richardson_lucy` | `Richardson_Lucy` |
| `method_cost` | `Method_Cost` |
| `choose_method` | `Choose_Method` |
| `output_len` | `Output_Len` |
| `fft_len` | `Fft_Len` |
| `fft_scratch_len` | `Fft_Scratch_Len` |
| `oa_block_len` | `Oa_Block_Len` |
| `oa_scratch_len` | `Oa_Scratch_Len` |
| `stream_scratch_len` | `Stream_Scratch_Len` |
| `wiener_scratch_len` | `Wiener_Scratch_Len` |
| `convolve_exact` | `Convolve_Exact` |
| `exact_scratch_len` | `Exact_Scratch_Len` |
| `circular_convolve_3d` | `Circular_Convolve_3d` |
| `convolve_3d` | `Convolve_3d` |
| `convolve_3d_u` | `Convolve_3d_U` |
| `output_len_3d` | `Output_Len_3d` |
| `u3_work_len` | `U3_Work_Len` |
| `Complex::new` | `New_Complex` |
| `Complex::conj` | `Conj` |
| `Complex::scale` | `Scale` |
| `Complex::is_finite` | `Is_Finite` |
| `Float::from_f64` | `From_F64` |
| `Float::to_f64` | `To_F64` |
| `Float::abs` | `Abs_Of` |
| `Float::sqrt` | `Sqrt` |
| `Float::hypot` | `Hypot` |
| `Float::is_finite` | `Is_Finite` |
| `Sample::conj` | `Conj` |
| `Sample::to_complex` | `To_Complex` |
| `Sample::from_complex` | `From_Complex` |
| `Sample::scale` | `Scale` |
| `Sample::is_finite` | `Is_Finite` |
| `convolve_u` | `Convolve_U` |
| `correlate_u` | `Correlate_U` |
| `fftconvolve_u` | `Fftconvolve_U` |
| `fftcorrelate_u` | `Fftcorrelate_U` |
| `oaconvolve_u` | `Oaconvolve_U` |
| `oacorrelate_u` | `Oacorrelate_U` |
| `circular_convolve_u` | `Circular_Convolve_U` |
| `circular_correlate_u` | `Circular_Correlate_U` |
| `u_work_len` | `U_Work_Len` |
| `wiener_deconvolve_u` | `Wiener_Deconvolve_U` |
| `wiener_deconvolve_nsr_u` | `Wiener_Deconvolve_Nsr_U` |
| `tikhonov_gcv_u` | `Tikhonov_Gcv_U` |

Not in this language: OverlapSave::new, DirectFir::new, overlap_save, direct_fir, Complex::new, Complex::conj, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::is_finite, Complex::abs, Complex::norm_sqr, Sample::modulus

### Convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:**

```ada
procedure Convolve (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Direct_Sums` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** `convolve([1, 2, 3], [1, 1], Full)` writes `[1, 3, 5, 3]`. These numbers have no unit. The `direct_filtering_example` test checks the output.

**Method:** It sums weighted input samples in increasing kernel order. It computes groups of 16 results together where the whole kernel fits, with the same rounding order for each result. Non-finite inputs use scalar sums to preserve NaN bits. See [direct filtering timings](../benchmarks.md).

### Correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:**

```ada
procedure Correlate (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Direct_Sums` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** `correlate([1, 2, 3], [1, 1], Full)` writes `[1, 3, 5, 3]`. These numbers have no unit. The `direct_filtering_example` test checks the output.

**Method:** It uses direct sums with the reversed conjugate kernel. It computes groups of 16 results together where the whole kernel fits. Each result keeps its term order. Non-finite inputs use scalar sums to preserve NaN bits.

### Fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:**

```ada
procedure Fftconvolve (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Fftconv` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It pads both inputs with zeros and uses FFT multiplication.

### Fftcorrelate

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:**

```ada
procedure Fftcorrelate (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Fftconv` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It uses FFT multiplication with the reversed conjugate kernel.

### Oaconvolve

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:**

```ada
procedure Oaconvolve (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Overlap_Blocks` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It transforms blocks and adds their shared output parts.

### Oacorrelate

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:**

```ada
procedure Oacorrelate (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Overlap_Blocks` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It uses overlap-add with the reversed conjugate kernel.

### Convolve_Auto

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:**

```ada
procedure Convolve_Auto (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Auto` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### Correlate_Auto

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:**

```ada
procedure Correlate_Auto (X : RT.Real_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Auto` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### Circular_Convolve

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:**

```ada
procedure Circular_Convolve (X : RT.Real_Array; K : RT.Real_Array; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Circular` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len()` samples in `U·V`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is longer than the signal, or output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums wrapped input positions in kernel order.

### Circular_Correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:**

```ada
procedure Circular_Correlate (X : RT.Real_Array; K : RT.Real_Array; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Circular` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len()` samples in `U·V`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, the kernel is longer than the signal, or output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### Circular_Convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:**

```ada
procedure Circular_Convolve_2d (X : RT.Real_Array; Rows : Modes.Size; K : RT.Real_Array; K_Rows : Modes.Size; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Circular` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `Rows` | `Modes.Size` | samples | Rows of the signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `K_Rows` | `Modes.Size` | samples | Rows of the kernel. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len()` samples in `U·V`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums wrapped input positions in kernel order.

### Circular_Correlate_2d

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:**

```ada
procedure Circular_Correlate_2d (X : RT.Real_Array; Rows : Modes.Size; K : RT.Real_Array; K_Rows : Modes.Size; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Circular` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `Rows` | `Modes.Size` | samples | Rows of the signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `K_Rows` | `Modes.Size` | samples | Rows of the kernel. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len()` samples in `U·V`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### Convolve_Batch

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:**

```ada
procedure Convolve_Batch (X : RT.Real_Array; Lens : Length_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Auto` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `Lens` | `Length_Array` | samples | Length of each lane. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes each record result in record order and returns their total sample count.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies automatic convolution separately to each record or lane.

### Correlate_Batch

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:**

```ada
procedure Correlate_Batch (X : RT.Real_Array; Lens : Length_Array; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Auto` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `Lens` | `Length_Array` | samples | Length of each lane. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes each record result in record order and returns their total sample count.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies automatic correlation separately to each record or lane.

### Convolve_Axis

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:**

```ada
procedure Convolve_Axis (X : RT.Real_Array; Rows : Natural; Cols : Natural; Axis : Natural; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Lane : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Auto` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`). A form for `RT.Complex_Array` is also there.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The grid, row by row. | mode in |
| `Rows` | `Natural` | samples | The number of rows. | at least 1; `Rows` times `Cols` equals the length of `X` |
| `Cols` | `Natural` | samples | The number of columns. | at least 1 |
| `Axis` | `Natural` | none | 0 works on each column, 1 works on each row. | 0 or 1 |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the result |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Lane` | `RT.Real_Array` | sample units | Work space for the columns (axis 0). | mode in out; at least `Rows` plus the output length of one column; not read for axis 1 |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out |

**Result:** Writes the result of each lane and returns the total sample count.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `x` or `k` is empty, the shape is wrong (the error names `shape`), `Axis` is above 1, the kernel is longer than the axis in `Valid`, or `Output`, `Scratch` or `Lane` is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies automatic convolution to each lane of the chosen axis.

### Correlate_Axis

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:**

```ada
procedure Correlate_Axis (X : RT.Real_Array; Rows : Natural; Cols : Natural; Axis : Natural; K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Lane : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Auto` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`). A form for `RT.Complex_Array` is also there.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The grid, row by row. | mode in |
| `Rows` | `Natural` | samples | The number of rows. | at least 1; `Rows` times `Cols` equals the length of `X` |
| `Cols` | `Natural` | samples | The number of columns. | at least 1 |
| `Axis` | `Natural` | none | 0 works on each column, 1 works on each row. | 0 or 1 |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the result |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Lane` | `RT.Real_Array` | sample units | Work space for the columns (axis 0). | mode in out; at least `Rows` plus the output length of one column; not read for axis 1 |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out |

**Result:** Writes the result of each lane and returns the total sample count.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `x` or `k` is empty, the shape is wrong (the error names `shape`), `Axis` is above 1, the kernel is longer than the axis in `Valid`, or `Output`, `Scratch` or `Lane` is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies automatic correlation to each lane of the chosen axis.

### Overlap_Save.Start

**In plain words:** Starts a filter that keeps earlier samples between calls. Use it for measurements that arrive in groups.

**Call:**

```ada
procedure Start (S : in out Overlap_Save; K : Samples; Block : Modes.Size; Result : out Status);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Overlap_Save` | see Meaning | Shape. | mode in out |
| `K` | `Samples` | sample units | The kernel (weights). | mode in |
| `Block` | `Modes.Size` | samples | Block length in samples. | mode in |
| `Result` | `Status` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns a filter object that borrows the supplied buffers.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The kernel is empty or history has the wrong length. The block size can be zero, scratch can be too short, or a work length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It clears history and transforms the kernel once.

### Overlap_Save.Process

**In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

**Call:**

```ada
procedure Process (S : in out Overlap_Save; Input : Samples; Output : in out Samples; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Overlap_Save` | see Meaning | Shape. | mode in out |
| `Input` | `Samples` | sample units | The next input samples. | mode in |
| `Output` | `Samples` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes one output per input, returns `input.len()`, and retains the recent inputs.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Input is empty or longer than `block`, or output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It uses overlap-save and updates history.

### Overlap_Save.Flush

**In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

**Call:**

```ada
procedure Flush (S : in out Overlap_Save; Output : in out Samples; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Overlap_Save` | see Meaning | Shape. | mode in out |
| `Output` | `Samples` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `k.len() - 1` tail samples and resets history for a new record.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It feeds zeros through the overlap-save filter and clears history.

### Direct_Fir.Start

**In plain words:** Starts a filter that can return each new result at once. Use it when a transform would delay the next result.

**Call:**

```ada
procedure Start (S : in out Overlap_Save; K : Samples; Block : Modes.Size; Result : out Status);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Overlap_Save` | see Meaning | Shape. | mode in out |
| `K` | `Samples` | sample units | The kernel (weights). | mode in |
| `Block` | `Modes.Size` | samples | Block length in samples. | mode in |
| `Result` | `Status` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns a filter object that borrows the supplied buffers and kernel.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The kernel is empty or history has the wrong length. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It clears history and keeps a reference to the weights.

### Direct_Fir.Process

**In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

**Call:**

```ada
procedure Process (S : in out Overlap_Save; Input : Samples; Output : in out Samples; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Overlap_Save` | see Meaning | Shape. | mode in out |
| `Input` | `Samples` | sample units | The next input samples. | mode in |
| `Output` | `Samples` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes one output per input, returns `input.len()`, and retains the recent inputs.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Input is empty, or output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums current and retained samples with the weights.

### Direct_Fir.Flush

**In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

**Call:**

```ada
procedure Flush (S : in out Overlap_Save; Output : in out Samples; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Overlap_Save` | see Meaning | Shape. | mode in out |
| `Output` | `Samples` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `k.len() - 1` tail samples and resets history for a new record.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Output space is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums the remaining weighted history and clears it.

### Overlap_Save_All

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:**

```ada
procedure Overlap_Save_All (X : Samples; K : Samples; Block : Modes.Size; Out_Data : in out Samples; Scratch : in out RT.Complex_Array; History : in out Samples; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Samples` | sample units | The signal samples. | mode in |
| `K` | `Samples` | sample units | The kernel (weights). | mode in |
| `Block` | `Modes.Size` | samples | Block length in samples. | mode in |
| `Out_Data` | `Samples` | see Meaning | Space for the output. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `History` | `Samples` | see Meaning | History buffer. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### Direct_Fir_All

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:**

```ada
procedure Direct_Fir_All (X : Samples; K : Samples; Out_Data : in out Samples; History : in out Samples; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Stream_Of` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Samples` | sample units | The signal samples. | mode in |
| `K` | `Samples` | sample units | The kernel (weights). | mode in |
| `Out_Data` | `Samples` | see Meaning | Space for the output. | mode in out; not shorter than the length that the helper function gives |
| `History` | `Samples` | see Meaning | History buffer. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### Wiener_Deconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:**

```ada
procedure Wiener_Deconvolve (Y : RT.Real_Array; K : RT.Real_Array; Snr : RT.Real; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Wiener` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Snr` | `RT.Real` | none | Signal to noise ratio. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### Wiener_Deconvolve_Nsr

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:**

```ada
procedure Wiener_Deconvolve_Nsr (Y : RT.Real_Array; K : RT.Real_Array; Nsr : RT.Real_Array; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Wiener` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Nsr` | `RT.Real_Array` | none | Noise to signal ratios. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies a Wiener filter with one noise strength per frequency bin.

### Tikhonov_Gcv

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:**

```ada
procedure Tikhonov_Gcv (Y : RT.Real_Array; K : RT.Real_Array; Lambda : RT.Real; Scratch : in out RT.Complex_Array; Result : out RT.Value_Result);
```

The declaration is in `Ricemath_Conv.Wiener` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Lambda` | `RT.Real` | none | Regularization weight. | mode in |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `RT.Value_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### Tikhonov_Lcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:**

```ada
procedure Tikhonov_Lcurve (Y : RT.Real_Array; K : RT.Real_Array; Output : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out RT.Value_Result);
```

The declaration is in `Ricemath_Conv.Lcurve` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `RT.Value_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes `y.len()` estimated samples and returns the chosen strength, with no unit. The strength is at the corner of the L-curve, the point where the curve bends most.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. It also fails when the curve has no corner: a zero signal or kernel, a straight curve, or a bend at the end of the tested range. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It tests 321 strengths, measures the bend of the curve of residual size against solution size, and refines the best one with a parabola.

### Tikhonov_Lcurve_U

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:**

```ada
procedure Tikhonov_Lcurve_U (Y : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out RT.Value_Result);
```

The declaration is in `Ricemath_Conv.Lcurve` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `RT.Value_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes the same estimate as `tikhonov_lcurve`, with the same bits, and one standard uncertainty for each sample. Returns the strength. Errors of two observations are independent, and the strength is treated as fixed.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `tikhonov_lcurve` fails, or `std_dev` has a wrong length or a value that is negative or not finite (the error names `std_dev`), or a buffer is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It picks the strength as `tikhonov_lcurve` does, then adds the squared filter weights times the squared uncertainties.

### Richardson_Lucy

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:**

```ada
procedure Richardson_Lucy (Y : RT.Real_Array; K : RT.Real_Array; Iterations : Modes.Size; Output : in out RT.Real_Array; Scratch : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Wiener` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Iterations` | `Modes.Size` | samples | Number of iterations. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `y.len()` estimated samples in `U` for a circular filter model.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### Method_Cost

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:**

```ada
function Method_Cost (M : Method; Nx : Modes.Size; Nk : Modes.Size; Complex : Boolean) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Methods`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `M` | `Method` | none | The output window. | mode in |
| `Nx` | `Modes.Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Modes.Size` | samples | Kernel length in samples. | mode in |
| `Complex` | `Boolean` | none | True for complex samples. | mode in |

**Result:** Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It counts operations with a fixed cost model.

### Choose_Method

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:**

```ada
function Choose_Method (Nx : Modes.Size; Nk : Modes.Size; Complex : Boolean; Finite : Boolean) return Method_Result;
```

The declaration is in `Ricemath_Conv.Methods`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Modes.Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Modes.Size` | samples | Kernel length in samples. | mode in |
| `Complex` | `Boolean` | none | True for complex samples. | mode in |
| `Finite` | `Boolean` | none | True when every input is finite. | mode in |

**Result:** Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either input length is zero; unavailable transform sizes are skipped. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It compares fixed operation estimates and chooses the least cost.

### Output_Len

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:**

```ada
function Output_Len (Nx : Size; Nk : Size; M : Mode) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Size` | samples | Kernel length in samples. | mode in |
| `M` | `Mode` | none | The output window. | mode in |

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It selects the requested output window with checked integer arithmetic.

### Fft_Len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:**

```ada
function Fft_Len (Nx : Size; Nk : Size) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Size` | samples | Kernel length in samples. | mode in |

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either length is zero or the full length or its next power of two exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It rounds the full output length up to a power of two.

### Fft_Scratch_Len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:**

```ada
function Fft_Scratch_Len (Nx : Size; Nk : Size) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Size` | samples | Kernel length in samples. | mode in |

**Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either length is zero or the transform or work length exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It counts two transform buffers and their shared rotation factors.

### Oa_Block_Len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:**

```ada
function Oa_Block_Len (Nx : Size; Nk : Size) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Size` | samples | Kernel length in samples. | mode in |

**Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either length is zero or the full transform length exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It chooses a power-of-two transform length from the kernel size and full length.

### Oa_Scratch_Len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:**

```ada
function Oa_Scratch_Len (Nx : Size; Nk : Size) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Size` | samples | Kernel length in samples. | mode in |

**Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either length is zero or a required transform or work length exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It counts the overlap-add transform buffers and rotation factors.

### Stream_Scratch_Len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:**

```ada
function Stream_Scratch_Len (Nk : Size; Block : Size) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nk` | `Size` | samples | Kernel length in samples. | mode in |
| `Block` | `Size` | samples | Block length in samples. | mode in |

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either input is zero or a required length exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It rounds the combined group and history length up and counts transform work space.

### Wiener_Scratch_Len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:**

```ada
function Wiener_Scratch_Len (Ny : Size) return Size_Result;
```

The declaration is in `Ricemath_Conv.Modes`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Ny` | `Size` | see Meaning | A value of the call. | mode in |

**Result:** Returns `2 * ny + ny / 2` complex elements.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The length is zero, is not a power of two, or the work length exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It counts two transform buffers and rotation factors.

### Convolve_Exact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:**

```ada
procedure Convolve_Exact (X : Int_64_Array; K : Int_64_Array; Output : in out Int_128_Array; Scratch : in out Word_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Exact`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Int_64_Array` | sample units | The signal samples. | mode in |
| `K` | `Int_64_Array` | sample units | The kernel (weights). | mode in |
| `Output` | `Int_128_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `Word_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len() + k.len() - 1` exact sums as `i128`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input is empty, a buffer is too short, or the result could pass the `i128` range (the bound is the shorter length times the largest absolute value of each input). It fails before any work. A transform longer than 2^23 also fails. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** Short inputs use direct sums. Long inputs use number-theoretic transforms modulo several primes and combine the parts with the Chinese remainder theorem.

### Exact_Scratch_Len

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:**

```ada
function Exact_Scratch_Len (Nx : Modes.Size; Nk : Modes.Size) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Exact`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Modes.Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Modes.Size` | samples | Kernel length in samples. | mode in |

**Result:** Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: Either length is zero, a length exceeds `usize`, or the transform is longer than 2^23. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It counts two transform buffers and the remainders of every prime.

### Circular_Convolve_3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:**

```ada
procedure Circular_Convolve_3d (X : RT.Real_Array; Sx : Shape; K : RT.Real_Array; Sk : Shape; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Volume`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `Sx` | `Shape` | see Meaning | Signal shape. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Sk` | `Shape` | see Meaning | Kernel shape. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns `x.len()` samples with the shape of `x`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: A size or product is wrong (the error names `shape` or `k_shape`), the kernel is larger on an axis, or `out` is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums wrapped input positions in kernel order.

### Convolve_3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:**

```ada
procedure Convolve_3d (X : RT.Real_Array; Sx : Shape; K : RT.Real_Array; Sk : Shape; M : Mode; Output : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Volume`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `Sx` | `Shape` | see Meaning | Signal shape. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Sk` | `Shape` | see Meaning | Kernel shape. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes and returns the number of output samples in row-major order.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: A size or product is wrong, the mode is `Valid` and the kernel is longer than the signal on an axis (the error names `k`), or `out` is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It sums the products of weights and signal samples in kernel order.

### Convolve_3d_U

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:**

```ada
procedure Convolve_3d_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; Sx : Shape; Sk : Shape; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Volume`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `Sx` | `Shape` | see Meaning | Signal shape. | mode in |
| `Sk` | `Shape` | see Meaning | Kernel shape. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Writes the same values as `convolve_3d`, with the same bits, and the standard uncertainty of each output. Errors of two samples are independent.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `convolve_3d` fails, a value of `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it), or a buffer is too short. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the exact variance of a linear map, the sum of squared weights times squared uncertainties, with the same sums.

### Output_Len_3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:**

```ada
function Output_Len_3d (S : Shape; K_Shape : Shape; M : Mode) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Volume`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Shape` | see Meaning | Shape. | mode in |
| `K_Shape` | `Shape` | see Meaning | Kernel shape. | mode in |
| `M` | `Mode` | none | The output window. | mode in |

**Result:** Returns the product of the output sizes of the three axes.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The size rules of `output_len` fail on an axis or the product exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It applies `output_len` to each axis and multiplies with checked arithmetic.

### U3_Work_Len

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:**

```ada
function U3_Work_Len (S : Shape; K_Shape : Shape; M : Mode) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Volume`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `S` | `Shape` | see Meaning | Shape. | mode in |
| `K_Shape` | `Shape` | see Meaning | Kernel shape. | mode in |
| `M` | `Mode` | none | The output window. | mode in |

**Result:** Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `output_len_3d` fails or the sum exceeds `usize`. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It counts the squared signal, the squared kernel and one output of squares.

### New_Complex

**In plain words:** Makes a number with two parts. Use it to supply a complex sample.

**Call:**

```ada
function New_Complex (Re : Real; Im : Real) return Complex;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Re` | `Real` | see Meaning | Real part. | mode in |
| `Im` | `Real` | see Meaning | Imaginary part. | mode in |

**Result:** Returns a complex number with the supplied parts.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It stores the two parts.

### Conj

**In plain words:** Changes the direction of the imaginary part. Use it when a complex pattern needs its conjugate.

**Call:**

```ada
function Conj (A : Complex) return Complex;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Complex` | see Meaning | The value. | mode in |

**Result:** Returns the conjugate, in the input unit.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It negates the imaginary part.

### Scale

**In plain words:** Changes the size of a complex sample by a real factor. Use it to change the sample gain.

**Call:**

```ada
function Scale (A : Complex; S : Real) return Complex;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Complex` | see Meaning | The value. | mode in |
| `S` | `Real` | see Meaning | Shape. | mode in |

**Result:** Returns a complex product in `U·V`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It multiplies each part by the factor.

### Is_Finite

**In plain words:** Checks whether both parts can describe finite measurements. Use it before a calculation that must exclude invalid numbers.

**Call:**

```ada
function Is_Finite (A : Real) return Boolean;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Real` | see Meaning | The value. | mode in |

**Result:** Returns true only when both parts are finite; no unit.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It checks the finite flag of each part.

### From_F64

**In plain words:** Converts a value to the real number type you need. Use it when a constant starts as an f64.

**Call:**

```ada
function From_F64 (V : Long_Float) return Real;
```

The declaration is in `Ricemath_Conv.Float_Ops` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `V` | `Long_Float` | see Meaning | The value. | mode in |

**Result:** Returns the nearest target value in `U`, with a halfway case rounded to the value whose last binary digit is even; conversion to `f32` can give infinity.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It converts the floating-point representation.

### To_F64

**In plain words:** Converts a real sample to the wider real type. Use it when later work needs f64.

**Call:**

```ada
function To_F64 (X : Real) return Long_Float;
```

The declaration is in `Ricemath_Conv.Float_Ops` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | sample units | The signal samples. | mode in |

**Result:** Returns the value as `f64` in `U`; finite values convert exactly.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It widens the floating-point representation.

### Abs_Of

**In plain words:** Tells you the size of a real value without its sign. Use it to compare positive and negative changes.

**Call:**

```ada
function Abs_Of (X : Real) return Real;
```

The declaration is in `Ricemath_Conv.Float_Ops` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | sample units | The signal samples. | mode in |

**Result:** Returns the absolute value in `U`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It clears the sign bit.

### Sqrt

**In plain words:** Tells you which nonnegative size has a given square. Use it to turn a squared size into a size.

**Call:**

```ada
function Sqrt (X : Real) return Real;
```

The declaration is in `Ricemath_Conv.Float_Ops` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | sample units | The signal samples. | mode in |

**Result:** Returns the square root in `U`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It calls the matching `libm` square-root function.

### Hypot

**In plain words:** Tells you the distance from two perpendicular changes. Use it when squaring the changes separately could lose range.

**Call:**

```ada
function Hypot (X : Real; Y : Real) return Real;
```

The declaration is in `Ricemath_Conv.Float_Ops` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | sample units | The signal samples. | mode in |
| `Y` | `Real` | sample units | The observed signal. | mode in |

**Result:** Returns the combined magnitude in `U` without overflow or underflow of intermediate squares.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It calls the matching `libm` hypot function.

### Is_Finite

**In plain words:** Checks whether a real value can describe a finite measurement. Use it to reject NaN and infinity.

**Call:**

```ada
function Is_Finite (X : Real) return Boolean;
```

The declaration is in `Ricemath_Conv.Float_Ops` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | sample units | The signal samples. | mode in |

**Result:** Returns true for finite values; no unit.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It tests the floating-point exponent bits.

### Conj

**In plain words:** Gets the conjugate of a sample without choosing a real or complex path. Use it in code that accepts either sample type.

**Call:**

```ada
function Conj (A : Complex) return Complex;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Complex` | see Meaning | The value. | mode in |

**Result:** Returns the conjugate in `U`; a real value is unchanged.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It negates the imaginary part for complex samples.

### To_Complex

**In plain words:** Gives any sample a complex form. Use it before work that needs two number parts.

**Call:**

```ada
function To_Complex (A : Real) return Complex;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Real` | see Meaning | The value. | mode in |

**Result:** Returns a complex sample in `U`; a real input gets a zero imaginary part.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It copies existing parts or adds a zero part.

### From_Complex

**In plain words:** Gets a sample from a complex value. Use it when transform work must return to the original sample type.

**Call:**

```ada
function From_Complex (A : Complex) return Real;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Complex` | see Meaning | The value. | mode in |

**Result:** Returns the complex value or just its real part, in `U`, according to the target type.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It copies both parts for a complex target and keeps only the real part for a real target.

### Scale

**In plain words:** Changes the size of a real or complex sample. Use it in a filter that accepts either type.

**Call:**

```ada
function Scale (A : Complex; S : Real) return Complex;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Complex` | see Meaning | The value. | mode in |
| `S` | `Real` | see Meaning | Shape. | mode in |

**Result:** Returns the product in `U·V`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It multiplies the sample parts by the real factor.

### Is_Finite

**In plain words:** Checks all parts of a sample for finite values. Use it in code that accepts real or complex measurements.

**Call:**

```ada
function Is_Finite (A : Real) return Boolean;
```

The declaration is in `Ricemath_Conv.Real_Types` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `A` | `Real` | see Meaning | The value. | mode in |

**Result:** Returns true only when every part is finite; no unit.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: It has no error return; floating-point rules apply to NaN, infinity, and overflow. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It checks the finite flag of each part.

### Convolve_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Convolve_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Correlate_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Correlate_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Fftconvolve_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Fftconvolve_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Fftcorrelate_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Fftcorrelate_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Oaconvolve_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Oaconvolve_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Oacorrelate_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Oacorrelate_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; M : Mode; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `M` | `Mode` | none | The output window. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Circular_Convolve_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Circular_Convolve_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### Circular_Correlate_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Circular_Correlate_U (X : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Std_Dev_K : RT.Real_Array; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `RT.Real_Array` | sample units | The signal samples. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Std_Dev_K` | `RT.Real_Array` | see Meaning | Standard deviation of each kernel sample. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### U_Work_Len

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:**

```ada
function U_Work_Len (Nx : Modes.Size; Nk : Modes.Size; M : Mode) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Nx` | `Modes.Size` | samples | Signal length in samples. | mode in |
| `Nk` | `Modes.Size` | samples | Kernel length in samples. | mode in |
| `M` | `Mode` | none | The output window. | mode in |

**Result:** Returns `2 nx + 2 nk + nout` work samples.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: The mode rules of `output_len` fail. The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** It adds the lengths of the four squared inputs and the output.

### Wiener_Deconvolve_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Wiener_Deconvolve_U (Y : RT.Real_Array; K : RT.Real_Array; Snr : RT.Real; Std_Dev : RT.Real_Array; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Snr` | `RT.Real` | none | Signal to noise ratio. | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** With a fixed filter the output is linear in the signal: the variance is the circular convolution of the squared `std_dev` with the squared filter response. The kernel and the regularisation have no uncertainty here, and the bias of the regularisation is not in the number.

### Wiener_Deconvolve_Nsr_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Wiener_Deconvolve_Nsr_U (Y : RT.Real_Array; K : RT.Real_Array; Nsr : RT.Real_Array; Std_Dev : RT.Real_Array; Output : in out RT.Real_Array; Out_Std : in out RT.Real_Array; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Modes.Size_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Nsr` | `RT.Real_Array` | none | Noise to signal ratios. | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Output` | `RT.Real_Array` | see Meaning | Space for the result; written by the call. | mode in out; not shorter than the length that the helper function gives |
| `Out_Std` | `RT.Real_Array` | see Meaning | Space for the output standard deviations. | mode in out; not shorter than the length that the helper function gives |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Modes.Size_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** With a fixed filter the output is linear in the signal: the variance is the circular convolution of the squared `std_dev` with the squared filter response. The kernel and the regularisation have no uncertainty here, and the bias of the regularisation is not in the number.

### Tikhonov_Gcv_U

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Tikhonov_Gcv_U (Y : RT.Real_Array; K : RT.Real_Array; Std_Dev : RT.Real_Array; Lambda : RT.Real; Work : in out RT.Real_Array; Scratch : in out RT.Complex_Array; Result : out Gcv_Result);
```

The declaration is in `Ricemath_Conv.Uncertainty` (a generic package; instantiate it with an instance of `Ricemath_Conv.Real_Types`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Y` | `RT.Real_Array` | sample units | The observed signal. | mode in |
| `K` | `RT.Real_Array` | sample units | The kernel (weights). | mode in |
| `Std_Dev` | `RT.Real_Array` | see Meaning | Standard deviation of each signal sample. | mode in |
| `Lambda` | `RT.Real` | none | Regularization weight. | mode in |
| `Work` | `RT.Real_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Scratch` | `RT.Complex_Array` | see Meaning | Work space that the caller supplies. | mode in out; not shorter than the length that the helper function gives |
| `Result` | `Gcv_Result` | see Meaning | The outcome: Ok, Value and Failure. | mode out; not shorter than the length that the helper function gives |

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it). The fix: change the argument that the error names (see `## Errors`).

**Example:** See the quick start program.

**Method:** The score is not linear: it uses the first derivative, so the number is approximate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Upfirdn_Len

**In plain words:** Tells you how many samples `upfirdn` writes.

**Call:**

```ada
function Upfirdn_Len
  (Nx, Nh, Up, Down : Modes.Size) return Modes.Size_Result;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx, nh` | see Meaning | samples | lengths of the signal and the filter | at least 1 |
| `up, down` | see Meaning | none | integer factors | at least 1 |

**Result:** Returns the number of output samples, `ceil(((nx-1)*up+nh)/down)`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid (the error names it), or a length does not fit in `uint` (`ErrNoValue`).

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `3`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Upfirdn

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**Call:**

```ada
procedure Upfirdn
  (X, H        : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, h` | see Meaning | signal unit | signal and filter | not empty |
| `up, down` | see Meaning | none | integer factors | at least 1 |
| `out` | see Meaning | signal unit | output | at least `UpfirdnLen` values |

**Result:** Writes and returns the number of output samples. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid or `out` is too short; the error names the argument.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `6 [1.0000 1.0000 2.0000 2.0000 3.0000 3.0000]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Upfirdn_U

**In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Upfirdn_U
  (X, H, Std_Dev : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, h` | see Meaning | signal unit | signal and filter | not empty |
| `up, down` | see Meaning | none | integer factors | at least 1 |
| `Std_Dev` | see Meaning | signal unit | standard deviation of each sample of `x` | length 1 or `len(x)`, finite, not negative |
| `out, Out_Std` | see Meaning | signal unit | values and their standard deviations | at least `UpfirdnLen` values each |

**Result:** Writes the values and their standard deviations; returns the number of output samples. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument of `Upfirdn` is not valid, or `stdDev` is negative, not finite or of the wrong length.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `6 [0.5000 0.5000 0.5000 0.5000 0.5000 0.5000]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Resample_Poly_Len

**In plain words:** Tells you how many samples the polyphase resampler writes.

**Call:**

```ada
function Resample_Poly_Len
  (Nx, Up, Down : Modes.Size) return Modes.Size_Result;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | see Meaning | samples | signal length | at least 1 |
| `up, down` | see Meaning | none | integer factors | at least 1 |

**Result:** Returns `ceil(nx*up/down)`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid or the product does not fit in `uint`.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `40`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Kaiser_Filter_Len

**In plain words:** Tells you how many taps the designed low-pass filter has.

**Call:**

```ada
function Kaiser_Filter_Len
  (Up, Down, Half_Width : Modes.Size) return Modes.Size_Result;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up, down` | see Meaning | none | integer factors | at least 1 |
| `halfWidth` | see Meaning | periods of the cut-off | half width of the filter | at least 1 |

**Result:** Returns `2*halfWidth*max(up,down)+1` for the reduced ratio. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid or the length does not fit in `uint`.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `17`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Kaiser_Lowpass

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**Call:**

```ada
procedure Kaiser_Lowpass
  (Up, Down, Half_Width : Modes.Size;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up, down` | see Meaning | none | integer factors | at least 1 |
| `halfWidth` | see Meaning | periods | half width | at least 1 |
| `beta` | see Meaning | none | window shape | finite, 0 to 100 |
| `h` | see Meaning | none | filter | at least `KaiserFilterLen` values |

**Result:** Writes the filter and returns its length; its gain is `up`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid (`beta` outside 0 to 100, for example) or `h` is too short.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `9 [0.0000 -0.0347 0.0000 0.5352 1.0000 0.5352 0.0000 -0.0347 0.0000]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Resample_Poly

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**Call:**

```ada
procedure Resample_Poly
  (X           : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | signal | not empty |
| `up, down` | see Meaning | none | integer factors | at least 1 |
| `h` | see Meaning | none | filter | odd length |
| `out` | see Meaning | signal unit | output | at least `ResamplePolyLen` values |

**Result:** Writes and returns `ceil(len(x)*up/down)` samples; the delay of `h` is removed. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid, `h` has an even length, or `out` is too short.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `6 [1.0000 1.5000 2.0000 2.5000 3.0000 1.5000]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Resample_Poly_U

**In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Resample_Poly_U
  (X                : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, h` | see Meaning | signal unit | signal and odd-length filter | not empty |
| `up, down` | see Meaning | none | integer factors | at least 1 |
| `Std_Dev` | see Meaning | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `out, Out_Std` | see Meaning | signal unit | values and standard deviations | at least `ResamplePolyLen` each |

**Result:** Writes values and standard deviations; returns the sample count. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument of `ResamplePoly` is not valid, or `stdDev` is not valid.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `6 [0.1000 0.0707 0.1000 0.0707 0.1000 0.0500]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Resample_Poly_Kaiser

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**Call:**

```ada
procedure Resample_Poly_Kaiser
  (X                    : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | signal | not empty |
| `up, down, halfWidth, beta` | see Meaning | none | ratio and filter design | as `KaiserLowpass` |
| `out` | see Meaning | signal unit | output | at least `ResamplePolyLen` values |
| `filter` | see Meaning | none | space for the designed filter | at least `KaiserFilterLen` values |

**Result:** Writes and returns the resampled samples; the designed filter stays in `filter`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `4 [1.0000 1.0000 1.0000 1.0000]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Resample_Fourier

**In plain words:** Resamples a periodic signal to a new length.

**Call:**

```ada
procedure Resample_Fourier
  (X       : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | periodic signal | not empty |
| `out` | see Meaning | signal unit | output; its length is the new length | not empty |

**Result:** Writes `len(out)` samples and returns that number. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `x` or `out` is empty.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `8 [1.0000 0.7071 0.0000 -0.7071 -1.0000 -0.7071 -0.0000 0.7071]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Resample_Fourier_U

**In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Resample_Fourier_U
  (X, Std_Dev      : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Resample`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | periodic signal | not empty |
| `Std_Dev` | see Meaning | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `out, Out_Std` | see Meaning | signal unit | values and standard deviations | same length, not empty |

**Result:** Writes values and standard deviations; returns `len(out)`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `8 [0.1000 0.0866 0.1000 0.0866 0.1000 0.0866 0.1000 0.0866]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Savgol_Coeffs_Work_Len

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**Call:**

```ada
function Savgol_Coeffs_Work_Len
  (Window, Degree : Modes.Size) return Modes.Size_Result;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | see Meaning | samples | filter window | odd, at least 1 |
| `degree` | see Meaning | none | polynomial degree | less than `window` |

**Result:** Returns `window + 6*(degree+1)` work values. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `window` or `degree` is not valid.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `23`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Savgol_Filter_Work_Len

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**Call:**

```ada
function Savgol_Filter_Work_Len
  (Window, Degree : Modes.Size) return Modes.Size_Result;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | see Meaning | samples | filter window | odd, at least 1 |
| `degree` | see Meaning | none | polynomial degree | less than `window` |

**Result:** Returns `2*window + 6*(degree+1)` work values. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `window` or `degree` is not valid.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `28`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Savgol_Coeffs

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**Call:**

```ada
procedure Savgol_Coeffs
  (Window, Degree, Deriv : Modes.Size;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window, degree, deriv` | see Meaning | none | window, polynomial degree, derivative order | odd window; degree < window; deriv <= degree |
| `delta` | see Meaning | sample spacing | spacing of the samples | finite, positive |
| `coeffs` | see Meaning | none | weights; `coeffs[t]` is for offset `t-window/2` | at least `window` values |
| `work` | see Meaning | none | work space | at least `SavgolCoeffsWorkLen` values |

**Result:** Writes the weights and returns `window`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `5 [-0.0857 0.3429 0.4857 0.3429 -0.0857]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Savgol_Filter

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**Call:**

```ada
procedure Savgol_Filter
  (X      : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | signal | not empty |
| `spec` | see Meaning | mixed | fields `Window`, `Degree`, `Deriv`, `Delta` | as `SavgolCoeffs` |
| `edge, cval` | see Meaning | signal unit | edge mode and constant | `EdgePolynomial` needs `len(x) >= Window` |
| `out` | see Meaning | signal unit | output | at least `len(x)` values |
| `work` | see Meaning | none | work space | at least `SavgolFilterWorkLen` values |

**Result:** Writes and returns `len(x)` samples. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `6 [1.0000 4.0000 9.0000 16.0000 25.0000 36.0000]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Savgol_Filter_U

**In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Savgol_Filter_U
  (X                : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, spec, edge, cval` | see Meaning | see Meaning | as `SavgolFilter` | see Call |
| `Std_Dev` | see Meaning | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `out, Out_Std` | see Meaning | signal unit | values and standard deviations | at least `len(x)` each |

**Result:** Writes values and standard deviations; returns `len(x)`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument of `SavgolFilter` is not valid, or `stdDev` is not valid.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `6 [0.0941 0.0609 0.0697 0.0697 0.0609 0.0941]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Gaussian_Kernel_Len

**In plain words:** Tells you how many taps a Gaussian kernel has.

**Call:**

```ada
function Gaussian_Kernel_Len
  (Sigma, Truncate : RT.Real) return Modes.Size_Result;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | see Meaning | samples | width of the Gaussian | finite, positive |
| `truncate` | see Meaning | sigma | cut-off in widths | finite, positive |

**Result:** Returns `2*ceil(truncate*sigma)+1`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: `sigma` or `truncate` is not valid.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `9`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Gaussian_Kernel

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**Call:**

```ada
procedure Gaussian_Kernel
  (Sigma    : RT.Real;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma, truncate` | see Meaning | samples, sigma | width and cut-off | finite, positive |
| `order` | see Meaning | none | 0 for the Gaussian, 1 or 2 for its derivatives | 0, 1 or 2 |
| `kernel` | see Meaning | none | taps | at least `GaussianKernelLen` values |

**Result:** Writes the taps and returns their number. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `5 [0.0545 0.2442 0.4026 0.2442 0.0545]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Gaussian_Filter_1d

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**Call:**

```ada
procedure Gaussian_Filter_1d
  (X        : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | signal | not empty |
| `sigma, order, truncate` | see Meaning | as `GaussianKernel` | kernel design | see Call |
| `edge, cval` | see Meaning | signal unit | edge mode and constant | `EdgePolynomial` is not allowed |
| `kernel, out` | see Meaning | see Meaning | taps and output | `GaussianKernelLen` and `len(x)` values |

**Result:** Writes and returns `len(x)` samples. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `5 [0.2180 0.9768 1.6105 0.9768 0.2180]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Gaussian_Filter_1d_U

**In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

**Call:**

```ada
procedure Gaussian_Filter_1d_U
  (X                : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x, edge, cval` | see Meaning | see Meaning | as `GaussianFilter1d` | see Call |
| `spec` | see Meaning | see Meaning | one `Sigma`, one `Order` and `Truncate` | see Call |
| `Std_Dev` | see Meaning | signal unit | standard deviation of each sample | length 1 or `len(x)` |
| `kernel, out, Out_Std` | see Meaning | see Meaning | taps, values, standard deviations | see Call |

**Result:** Writes values and standard deviations; returns `len(x)`. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument of `GaussianFilter1d` is not valid, or `stdDev` is not valid.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `5 [0.0715 0.0560 0.0536 0.0560 0.0715]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Gaussian_Filter_2d

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**Call:**

```ada
procedure Gaussian_Filter_2d
  (X          : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | row-major image | at least `shape[0]*shape[1]` values |
| `shape` | see Meaning | samples | rows and columns | each at least 1 |
| `spec` | see Meaning | see Meaning | two `Sigma`, two `Order` and `Truncate` | see Call |
| `kernel, work, out` | see Meaning | see Meaning | taps and work and output | `work` and `out` hold `shape[0]*shape[1]` values |

**Result:** Writes the image and returns its sample count. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `9 [0.676 1.115 0.676 1.115 1.838 1.115 0.676 1.115 0.676]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Gaussian_Filter_3d

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**Call:**

```ada
procedure Gaussian_Filter_3d
  (X          : RT.Real_Array;
```

The declaration is in the generic package `Ricemath_Conv.Smoothing`; instantiate it with `Ricemath_Conv.Real_Types`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see Meaning | signal unit | row-major volume | at least `shape[0]*shape[1]*shape[2]` values |
| `shape` | see Meaning | samples | size on each axis | each at least 1 |
| `spec` | see Meaning | see Meaning | three `Sigma`, three `Order` and `Truncate` | see Call |
| `kernel, work, out` | see Meaning | see Meaning | taps and work and output | `work` and `out` hold the whole volume |

**Result:** Writes the volume and returns its sample count. Ada gives the count in `Result.Value`.

**Errors:** The call does not raise an exception. A failed check sets `Ok` to `False` in the result and puts an `Error` in `Failure`. The cause: An argument is not valid; the error names it.

**Example:** The test `Part 11` replays this function against the reference rows of `tests/data`; the Go page shows a call with printed result `8 [3.060 1.155 1.155 0.436 1.155 0.436 0.436 0.165]`.

**Method:** As in the plain words, written in `Long_Float` and rounded once to the sample type.

### Baseline_Two_Ranges

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**Call:**

```ada
procedure Baseline_Two_Ranges (X, Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Baseline`.

**Inputs:**

- `X`, `Y`: axis and curve, same length, not empty, finite.
- `Left`, `Right`: `[low, high]` ranges of `X`, ends included, `low <= high`. Together they need at least 2 points with two different `X`.
- `Baseline`, `Corrected`: outputs, at least `x.len()` long.

**Result:** Returns `x.len()`. The unit of both outputs is the unit of `Y`.

**Errors:** An argument is not valid: the error names it (`X`, `Y`, `Left`, `Right`, `Baseline`, `Corrected`).

### Baseline_Polynomial

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**Call:**

```ada
procedure Baseline_Polynomial (X, Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Baseline`.

**Inputs:**

- `X`, `Y`: axis and curve, same length, not empty, finite.
- `Degree`: 0 to 8 and less than `x.len()`.
- `Clips`: number of clip rounds, 0 for a plain fit.
- `Baseline`, `Corrected`: outputs, at least `x.len()` long.

**Result:** Returns `x.len()`. The unit of both outputs is the unit of `Y`.

**Errors:** An argument is not valid (`X`, `Y`, `Degree`, `Baseline`, `Corrected`), or the fit has no value (`NoValue`).

### Baseline_Asls_Work_Len

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**Call:**

```ada
function Baseline_Asls_Work_Len (N : Modes.Size) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Baseline`.

**Inputs:**

- `N`: number of points.

**Result:** Returns the number of `F64` values.

**Errors:** `6 n` does not fit in `Usize` (`NoValue`).

### Baseline_Asls

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**Call:**

```ada
procedure Baseline_Asls (Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Baseline`.

**Inputs:**

- `Y`: curve, at least 3 points, finite.
- `Lambda`: smoothness, positive; larger gives a straighter baseline.
- `P`: asymmetry, between 0 and 1 (not included); small values let peaks pull the baseline less.
- `Max_Iter`: most solves, at least 1.
- `Tol`: stop when the largest change of the baseline is at most `Tol` times the largest `|y|`; not negative.
- `Baseline`, `Corrected`: outputs, at least `y.len()` long.
- `Work`: at least `baseline_asls_work_len(y.len())` `F64` values.

**Result:** Returns the number of solves done. The unit of both outputs is the unit of `Y`.

**Errors:** An argument is not valid (`Y`, `Lambda`, `P`, `Max_Iter`, `Tol`, `Baseline`, `Corrected`, `Work`). If the loop does not converge in `Max_Iter` solves, or the matrix is not positive definite, the call gives `NoValue`; after a missing convergence the last iterate is still in the outputs.

### Baseline_Blank

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**Call:**

```ada
procedure Baseline_Blank (Y, Blank : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Baseline`.

**Inputs:**

- `Y`, `Blank`: curves of the same length, not empty, finite, same unit.
- `Scale`: finite, no unit (for example the ratio of the measuring times).
- `Baseline`, `Corrected`: outputs, at least `y.len()` long.

**Result:** Returns `y.len()`.

**Errors:** An argument is not valid (`Y`, `Blank`, `Scale`, `Baseline`, `Corrected`).

### Baseline_Blank_U

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

**Call:**

```ada
procedure Baseline_Blank_U (Y, Blank : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Baseline`.

**Inputs:**

- `Y`, `Blank`, `Scale`, `Baseline`, `Corrected`: as for the function without `_u`.
- `Std_Y`, `Std_Blank`: standard uncertainties in the unit of `Y`: one value or one for each sample, finite and not negative.
- `Out_Std`: output, at least `y.len()` long.

**Result:** Returns `y.len()` with `Out_Std`.

**Errors:** An input of the plain function is not valid, or `Std_Y`, `Std_Blank` or `Out_Std` is not valid (the error names it).

### Find_Peaks_Work_Len

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**Call:**

```ada
function Find_Peaks_Work_Len (N : Modes.Size) return Modes.Size_Result;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `N`: number of samples.

**Result:** Returns `2 n`.

**Errors:** `2 n` does not fit in `Usize` (`NoValue`).

### Find_Peaks

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**Call:**

```ada
procedure Find_Peaks (X, Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `X`, `Y`: axis (strictly increasing) and curve, same length, not empty, finite. A curve with NaN is an error.
- `Limits`: smallest height (any finite value), smallest prominence, distance and width (finite, not negative), and the width fraction in `(0, 1]`.
- `Peaks`: output, at least as long as the number of peaks found.
- `Work`: at least `find_peaks_work_len(x.len())` values.

**Result:** Returns the number of peaks, written in the order of the index. A flat curve gives 0. The `X` unit is the unit of the axis and the `Y` unit the unit of the curve.

**Errors:** An argument is not valid: the error names it (`X`, `Y`, `Min_Height`, `Min_Prominence`, `Min_Distance`, `Min_Width`, `Width_Fraction`, `Work`, `Peaks`). Nothing is written then.

### Peak_Area

**In plain words:** Gives the area under the curve between two axis values.

**Call:**

```ada
function Peak_Area (X, Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `X`, `Y`: axis and curve as for `Find_Peaks`.
- `Lo`, `Hi`: limits, finite, `x[0] <= lo < hi <= last x`.

**Result:** Returns the area.

**Errors:** An argument is not valid (`X`, `Y`, `Lo`, `Hi`).

### Peak_Area_Baseline

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**Call:**

```ada
function Peak_Area_Baseline (X, Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `X`, `Y`, `Lo`, `Hi`: as for `Peak_Area`.

**Result:** Returns the area above the line.

**Errors:** As for `Peak_Area`.

### Peak_Area_U

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

**Call:**

```ada
function Peak_Area_U (X, Y, Std_Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `X`, `Y`, `Lo`, `Hi`: as for `Peak_Area`.
- `Std_Y`: standard uncertainties in the unit of `Y`: one value or one for each sample, finite and not negative.

**Result:** Returns `(area, std)`.

**Errors:** An input of `Peak_Area` is not valid, or `Std_Y` is (the error names it).

### Peak_Area_Baseline_U

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

**Call:**

```ada
function Peak_Area_Baseline_U (X, Y, Std_Y : RT.Real_Array;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `X`, `Y`, `Lo`, `Hi`, `Std_Y`: as for `Peak_Area_U`.

**Result:** Returns `(area, std)`.

**Errors:** As for `Peak_Area_U`.

### Peak_Resolution

**In plain words:** Tells how well two neighbour peaks are separated.

**Call:**

```ada
function Peak_Resolution (A, B : Peak) return RT.Value_Result;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `A`, `B`: peaks with a finite position and a width above 0.

**Result:** Returns `R`, without unit.

**Errors:** `A` or `B` has no valid width or position.

### Peak_Resolution_U

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

**Call:**

```ada
function Peak_Resolution_U (A, B : Peak;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `A`, `B`: as for `Peak_Resolution`.
- `Std_Position`, `Std_Width`: standard uncertainties of the two positions and of the two widths, finite and not negative.

**Result:** Returns `(R, std)`.

**Errors:** An input of `Peak_Resolution` is not valid, or `Std_Position` or `Std_Width` is.

### Noise_Std

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**Call:**

```ada
function Noise_Std (Y : RT.Real_Array) return RT.Value_Result;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `Y`: at least 2 finite samples.

**Result:** Returns the standard deviation.

**Errors:** `Y` has fewer than 2 samples or is not finite.

### Peak_Snr

**In plain words:** Gives the signal-to-noise ratio of a peak.

**Call:**

```ada
function Peak_Snr (P : Peak;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `Peak`: a found peak.
- `Noise`: standard deviation in the unit of `Y`, finite and above 0.

**Result:** Returns the ratio.

**Errors:** `Noise` is not valid.

### Peak_Snr_U

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

**Call:**

```ada
function Peak_Snr_U (P : Peak;
```

The declaration is in `Ricemath_Conv.Peaks`.

**Inputs:**

- `Peak`, `Noise`: as for `Peak_Snr`.
- `Std_Prominence`, `Std_Noise`: standard uncertainties, finite and not negative.

**Result:** Returns `(S/N, std)`.

**Errors:** An input of `Peak_Snr` is not valid, or `Std_Prominence` or `Std_Noise` is.

## Errors

An error is a value, not an exception.
A function that gives a number sets `Result.Ok`.
When `Result.Ok` is `False`, `Result.Failure` holds an `Error`.
`Error.Kind` is `Invalid_Input` (an argument is wrong; `Name` says which one) or `No_Value` (the arguments are right, but a length does not fit).
`Display (Error)` gives the text, for example `invalid input nk: mode valid needs nk <= nx`.
When a check fails, the function writes no output.
Fix the argument that the error names, and call again.

## Number types

`Size` is a 64-bit unsigned modular type for all lengths.
`Mode` is `Full`, `Same` or `Valid`.
`Method` is `Direct`, `Fft` or `Overlap_Add`.
`Real_Types.Complex` has the fields `Re` and `Im`.
Exact integer convolution uses `Int_64` samples and gives `Int_128` results.
The sample type of the other functions is `Float` or `Long_Float`.

## Accuracy

The Ada functions follow the steps of the Rust code, with the same order of the sums.
The code is built with `-ffp-contract=off`, so no product is fused with a sum.
Results can differ from the Rust results in the last bits.
The tests hold each result inside the tolerance of its reference row.

## Release notes

Version 0.1.2: the first Ada release, with every public function of the crate. `Convolve_Axis` and `Correlate_Axis` came after it.
Use `Convolve_Batch` and `Correlate_Batch` for lanes of equal or different length.

## Help

Questions and faults: write to info@ricemath.com, or open an issue at https://github.com/ricemath/ricemath-conv.
The crate is not in the Alire index yet. Use the steps in the section Install.
The function guide for all languages is https://ricemath.com/conv.

## Technical notes

The tests are in `ada/tests`. `Part10_Tests` checks that this page names every public function and that the program and the output above equal `ada/examples/quick_start.adb` and its real output.
Run the full check from the clone root with `nice -n 10 tools/gate.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
