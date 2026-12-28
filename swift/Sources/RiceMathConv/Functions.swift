// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_conv.h.
// One wrapper for each C function that has a detail argument.

import CRiceMathConv

/// Core `fft_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func fftLen(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_fft_len(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `fft_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func fftLenF32(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_fft_len_f32(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `fft_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func fftScratchLen(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_fft_scratch_len(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `fft_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func fftScratchLenF32(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_fft_scratch_len_f32(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `oa_block_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func oaBlockLen(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_oa_block_len(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `oa_block_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func oaBlockLenF32(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_oa_block_len_f32(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `oa_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func oaScratchLen(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_oa_scratch_len(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `oa_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func oaScratchLenF32(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_oa_scratch_len_f32(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `stream_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func streamScratchLen(nk: Int, block: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_stream_scratch_len(nk, block, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `stream_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func streamScratchLenF32(nk: Int, block: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_stream_scratch_len_f32(nk, block, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `wiener_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func wienerScratchLen(ny: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_wiener_scratch_len(ny, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `wiener_scratch_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func wienerScratchLenF32(ny: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_wiener_scratch_len_f32(ny, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolve(x: [Double], k: [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve(x, xCount, k, kCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolve(x: [Float], k: [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_f32(x, xCount, k, kCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_correlate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularCorrelate(x: [Double], k: [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_correlate(x, xCount, k, kCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_correlate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularCorrelate(x: [Float], k: [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_correlate_f32(x, xCount, k, kCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve_2d`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolve2d(x: [Double], rows: Int, k: [Double], kRows: Int, out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_2d(x, xCount, rows, k, kCount, kRows, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve_2d`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolve2d(x: [Float], rows: Int, k: [Float], kRows: Int, out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_2d_f32(x, xCount, rows, k, kCount, kRows, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_correlate_2d`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularCorrelate2d(x: [Double], rows: Int, k: [Double], kRows: Int, out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_correlate_2d(x, xCount, rows, k, kCount, kRows, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_correlate_2d`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func circularCorrelate2d(x: [Float], rows: Int, k: [Float], kRows: Int, out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_correlate_2d_f32(x, xCount, rows, k, kCount, kRows, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolve(x: [Double], k: [Double], mode: Int32 = 0, out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve(x, xCount, k, kCount, mode, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolve(x: [Float], k: [Float], mode: Int32 = 0, out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_f32(x, xCount, k, kCount, mode, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `correlate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlate(x: [Double], k: [Double], mode: Int32 = 0, out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_correlate(x, xCount, k, kCount, mode, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `correlate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlate(x: [Float], k: [Float], mode: Int32 = 0, out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_correlate_f32(x, xCount, k, kCount, mode, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `fftconvolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func fftconvolve(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_fftconvolve(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `fftconvolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func fftconvolve(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_fftconvolve_f32(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `fftcorrelate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func fftcorrelate(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_fftcorrelate(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `fftcorrelate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func fftcorrelate(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_fftcorrelate_f32(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Return the output length in samples; modes 0/1/2 are full/same/valid.
/// Throws `ConvError` when the library rejects an argument.
public func outputLen(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_output_len(nx, nk, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Return the output length in samples; modes 0/1/2 are full/same/valid.
/// Throws `ConvError` when the library rejects an argument.
public func outputLenF32(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_output_len_f32(nx, nk, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `method_cost`; method 0/1/2 is direct/fft/overlap-add; returns the cost.
/// Throws `ConvError` when the library rejects an argument.
public func methodCost(method: Int32, nx: Int, nk: Int, complex: Int32) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_method_cost(method, nx, nk, complex, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `method_cost`; method 0/1/2 is direct/fft/overlap-add; returns the cost.
/// Throws `ConvError` when the library rejects an argument.
public func methodCostF32(method: Int32, nx: Int, nk: Int, complex: Int32) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_method_cost_f32(method, nx, nk, complex, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `choose_method`; returns the method code 0/1/2.
/// Throws `ConvError` when the library rejects an argument.
public func chooseMethod(nx: Int, nk: Int, complex: Int32, finite: Int32) throws -> Int32 {
    var detail = RmConvErrorDetail()
    var result0: Int32 = 0
    let code = rm_conv_choose_method(nx, nk, complex, finite, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `choose_method`; returns the method code 0/1/2.
/// Throws `ConvError` when the library rejects an argument.
public func chooseMethodF32(nx: Int, nk: Int, complex: Int32, finite: Int32) throws -> Int32 {
    var detail = RmConvErrorDetail()
    var result0: Int32 = 0
    let code = rm_conv_choose_method_f32(nx, nk, complex, finite, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `oaconvolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func oaconvolve(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_oaconvolve(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oaconvolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func oaconvolve(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_oaconvolve_f32(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oacorrelate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func oacorrelate(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_oacorrelate(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oacorrelate`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func oacorrelate(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_oacorrelate_f32(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `convolve_auto`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolveAuto(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_convolve_auto(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `convolve_auto`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolveAuto(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_convolve_auto_f32(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `correlate_auto`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlateAuto(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_correlate_auto(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `correlate_auto`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlateAuto(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_correlate_auto_f32(x, xCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `convolve_batch`; `lens` holds the signal lengths; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolveBatch(x: [Double], lens: [Int], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let lensCount = lens.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_convolve_batch(x, xCount, lens, lensCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `convolve_batch`; `lens` holds the signal lengths; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolveBatch(x: [Float], lens: [Int], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let lensCount = lens.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_convolve_batch_f32(x, xCount, lens, lensCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `correlate_batch`; `lens` holds the signal lengths; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlateBatch(x: [Double], lens: [Int], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let lensCount = lens.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_correlate_batch(x, xCount, lens, lensCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `correlate_batch`; `lens` holds the signal lengths; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlateBatch(x: [Float], lens: [Int], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let lensCount = lens.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_correlate_batch_f32(x, xCount, lens, lensCount, k, kCount, mode, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `convolve_axis`; `shape` points to two `size_t` values (rows, columns); returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolveAxis(x: [Double], shape: [Int], axis: Int, k: [Double], mode: Int32 = 0, scratch: inout [Double], lane: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 2, "shape")
    let kCount = k.count
    let scratchCount = scratch.count
    let laneCount = lane.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_convolve_axis(x, xCount, shape, axis, k, kCount, mode, scratchPointer, scratchLength, &lane, laneCount, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `convolve_axis`; `shape` points to two `size_t` values (rows, columns); returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func convolveAxis(x: [Float], shape: [Int], axis: Int, k: [Float], mode: Int32 = 0, scratch: inout [Float], lane: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 2, "shape")
    let kCount = k.count
    let scratchCount = scratch.count
    let laneCount = lane.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_convolve_axis_f32(x, xCount, shape, axis, k, kCount, mode, scratchPointer, scratchLength, &lane, laneCount, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `correlate_axis`; `shape` points to two `size_t` values (rows, columns); returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlateAxis(x: [Double], shape: [Int], axis: Int, k: [Double], mode: Int32 = 0, scratch: inout [Double], lane: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 2, "shape")
    let kCount = k.count
    let scratchCount = scratch.count
    let laneCount = lane.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_correlate_axis(x, xCount, shape, axis, k, kCount, mode, scratchPointer, scratchLength, &lane, laneCount, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `correlate_axis`; `shape` points to two `size_t` values (rows, columns); returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func correlateAxis(x: [Float], shape: [Int], axis: Int, k: [Float], mode: Int32 = 0, scratch: inout [Float], lane: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 2, "shape")
    let kCount = k.count
    let scratchCount = scratch.count
    let laneCount = lane.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_correlate_axis_f32(x, xCount, shape, axis, k, kCount, mode, scratchPointer, scratchLength, &lane, laneCount, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `overlap_save`; `history` has `nk - 1` values; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func overlapSave(x: [Double], k: [Double], block: Int, scratch: inout [Double], history: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let historyCount = history.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_overlap_save(x, xCount, k, kCount, block, scratchPointer, scratchLength, &history, historyCount, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `overlap_save`; `history` has `nk - 1` values; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func overlapSave(x: [Float], k: [Float], block: Int, scratch: inout [Float], history: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    let historyCount = history.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_overlap_save_f32(x, xCount, k, kCount, block, scratchPointer, scratchLength, &history, historyCount, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `direct_fir`; `history` has `nk - 1` values; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func directFir(x: [Double], k: [Double], history: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let historyCount = history.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_direct_fir(x, xCount, k, kCount, &history, historyCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `direct_fir`; `history` has `nk - 1` values; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func directFir(x: [Float], k: [Float], history: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let historyCount = history.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_direct_fir_f32(x, xCount, k, kCount, &history, historyCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolve(y: [Double], k: [Double], snr: Double, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve(y, yCount, k, kCount, snr, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolve(y: [Float], k: [Float], snr: Float, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_f32(y, yCount, k, kCount, snr, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve_nsr`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolveNsr(y: [Double], k: [Double], nsr: [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let nsrCount = nsr.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_nsr(y, yCount, k, kCount, nsr, nsrCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve_nsr`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolveNsr(y: [Float], k: [Float], nsr: [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let nsrCount = nsr.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_nsr_f32(y, yCount, k, kCount, nsr, nsrCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_gcv`; returns the generalized cross-validation value.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovGcv(y: [Double], k: [Double], lambda: Double, scratch: inout [Double]) throws -> Double {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_gcv(y, yCount, k, kCount, lambda, scratchPointer, scratchLength, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_gcv`; returns the generalized cross-validation value.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovGcv(y: [Float], k: [Float], lambda: Float, scratch: inout [Float]) throws -> Float {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_gcv_f32(y, yCount, k, kCount, lambda, scratchPointer, scratchLength, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `richardson_lucy`; the scratch holds real values; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func richardsonLucy(y: [Double], k: [Double], iterations: Int, scratch: inout [Double], out: inout [Double]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_richardson_lucy(y, yCount, k, kCount, iterations, &scratch, scratchCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `richardson_lucy`; the scratch holds real values; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func richardsonLucy(y: [Float], k: [Float], iterations: Int, scratch: inout [Float], out: inout [Float]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_richardson_lucy_f32(y, yCount, k, kCount, iterations, &scratch, scratchCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `u_work_len`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func uWorkLen(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_u_work_len(nx, nk, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `u_work_len`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func uWorkLenF32(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_u_work_len_f32(nx, nk, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func convolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func convolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `correlate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func correlateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_correlate_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `correlate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func correlateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_correlate_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `fftconvolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func fftconvolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_fftconvolve_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `fftconvolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func fftconvolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_fftconvolve_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `fftcorrelate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func fftcorrelateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_fftcorrelate_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `fftcorrelate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func fftcorrelateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_fftcorrelate_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oaconvolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func oaconvolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_oaconvolve_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oaconvolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func oaconvolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_oaconvolve_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oacorrelate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func oacorrelateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_oacorrelate_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `oacorrelate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func oacorrelateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_oacorrelate_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `circular_convolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_correlate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func circularCorrelateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_correlate_u(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_correlate_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func circularCorrelateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_correlate_u_f32(x, xCount, k, kCount, stdDev, stdDevCount, stdDevK, stdDevKCount, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolveU(y: [Double], k: [Double], snr: Double, stdDev: [Double], outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_u(y, yCount, k, kCount, snr, stdDev, stdDevCount, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolveU(y: [Float], k: [Float], snr: Float, stdDev: [Float], outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_u_f32(y, yCount, k, kCount, snr, stdDev, stdDevCount, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve_nsr_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolveNsrU(y: [Double], k: [Double], nsr: [Double], stdDev: [Double], outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let nsrCount = nsr.count
    let stdDevCount = stdDev.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_nsr_u(y, yCount, k, kCount, nsr, nsrCount, stdDev, stdDevCount, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `wiener_deconvolve_nsr_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func wienerDeconvolveNsrU(y: [Float], k: [Float], nsr: [Float], stdDev: [Float], outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int {
    let yCount = y.count
    let kCount = k.count
    let nsrCount = nsr.count
    let stdDevCount = stdDev.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_wiener_deconvolve_nsr_u_f32(y, yCount, k, kCount, nsr, nsrCount, stdDev, stdDevCount, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_lcurve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovLcurveU(y: [Double], k: [Double], stdDev: [Double], outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Double {
    let yCount = y.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_lcurve_u(y, yCount, k, kCount, stdDev, stdDevCount, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_lcurve_u`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovLcurveU(y: [Float], k: [Float], stdDev: [Float], outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Float {
    let yCount = y.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let outStdCount = outStd.count
    let workCount = work.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_lcurve_u_f32(y, yCount, k, kCount, stdDev, stdDevCount, &outStd, outStdCount, &work, workCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_lcurve`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovLcurve(y: [Double], k: [Double], scratch: inout [Double], out: inout [Double]) throws -> Double {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_lcurve(y, yCount, k, kCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_lcurve`; independent sample errors, standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovLcurve(y: [Float], k: [Float], scratch: inout [Float], out: inout [Float]) throws -> Float {
    let yCount = y.count
    let kCount = k.count
    let scratchCount = scratch.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_lcurve_f32(y, yCount, k, kCount, scratchPointer, scratchLength, &out, outCount, &result0, &detail) }
    try check(code, detail)
    return result0
}

/// Core `tikhonov_gcv_u`; first-derivative score uncertainty.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovGcvU(y: [Double], k: [Double], lambda: Double, stdDev: [Double], work: inout [Double], scratch: inout [Double]) throws -> Uncertain<Double> {
    let yCount = y.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let workCount = work.count
    let scratchCount = scratch.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    var result1: Double = 0
    let code = withComplex64(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_gcv_u(y, yCount, k, kCount, lambda, stdDev, stdDevCount, &work, workCount, scratchPointer, scratchLength, &result0, &result1, &detail) }
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `tikhonov_gcv_u`; first-derivative score uncertainty.
/// Throws `ConvError` when the library rejects an argument.
public func tikhonovGcvU(y: [Float], k: [Float], lambda: Float, stdDev: [Float], work: inout [Float], scratch: inout [Float]) throws -> Uncertain<Float> {
    let yCount = y.count
    let kCount = k.count
    let stdDevCount = stdDev.count
    let workCount = work.count
    let scratchCount = scratch.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    var result1: Float = 0
    let code = withComplex32(&scratch) { scratchPointer, scratchLength in rm_conv_tikhonov_gcv_u_f32(y, yCount, k, kCount, lambda, stdDev, stdDevCount, &work, workCount, scratchPointer, scratchLength, &result0, &result1, &detail) }
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `output_len_3d`; each shape points to three `size_t` dimensions.
/// Throws `ConvError` when the library rejects an argument.
public func outputLen3d(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int {
    try requireCount(shape.count, 3, "shape")
    try requireCount(kShape.count, 3, "k_shape")
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_output_len_3d(shape, kShape, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `output_len_3d`; each shape points to three `size_t` dimensions.
/// Throws `ConvError` when the library rejects an argument.
public func outputLen3dF32(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int {
    try requireCount(shape.count, 3, "shape")
    try requireCount(kShape.count, 3, "k_shape")
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_output_len_3d_f32(shape, kShape, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `u3_work_len`; each shape points to three `size_t` dimensions.
/// Throws `ConvError` when the library rejects an argument.
public func u3WorkLen(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int {
    try requireCount(shape.count, 3, "shape")
    try requireCount(kShape.count, 3, "k_shape")
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_u3_work_len(shape, kShape, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `u3_work_len`; each shape points to three `size_t` dimensions.
/// Throws `ConvError` when the library rejects an argument.
public func u3WorkLenF32(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int {
    try requireCount(shape.count, 3, "shape")
    try requireCount(kShape.count, 3, "k_shape")
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_u3_work_len_f32(shape, kShape, mode, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve_3d`; row-major samples, three dimensions per shape.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolve3d(x: [Double], shape: [Int], k: [Double], kShape: [Int], out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    let kCount = k.count
    try requireCount(kShape.count, 3, "k_shape")
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_3d(x, xCount, shape, k, kCount, kShape, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `circular_convolve_3d`; row-major samples, three dimensions per shape.
/// Throws `ConvError` when the library rejects an argument.
public func circularConvolve3d(x: [Float], shape: [Int], k: [Float], kShape: [Int], out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    let kCount = k.count
    try requireCount(kShape.count, 3, "k_shape")
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_circular_convolve_3d_f32(x, xCount, shape, k, kCount, kShape, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve_3d`; row-major samples, three dimensions per shape.
/// Throws `ConvError` when the library rejects an argument.
public func convolve3d(x: [Double], shape: [Int], k: [Double], kShape: [Int], mode: Int32 = 0, out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    let kCount = k.count
    try requireCount(kShape.count, 3, "k_shape")
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_3d(x, xCount, shape, k, kCount, kShape, mode, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve_3d`; row-major samples, three dimensions per shape.
/// Throws `ConvError` when the library rejects an argument.
public func convolve3d(x: [Float], shape: [Int], k: [Float], kShape: [Int], mode: Int32 = 0, out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    let kCount = k.count
    try requireCount(kShape.count, 3, "k_shape")
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_3d_f32(x, xCount, shape, k, kCount, kShape, mode, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve_3d_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func convolve3dU(x: [Double], shape: [Int], k: [Double], kShape: [Int], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    let kCount = k.count
    try requireCount(kShape.count, 3, "k_shape")
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_3d_u(x, xCount, shape, k, kCount, kShape, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `convolve_3d_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func convolve3dU(x: [Float], shape: [Int], k: [Float], kShape: [Int], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    let kCount = k.count
    try requireCount(kShape.count, 3, "k_shape")
    let stdDevCount = stdDev.count
    let stdDevKCount = stdDevK.count
    let outStdCount = outStd.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_3d_u_f32(x, xCount, shape, k, kCount, kShape, stdDev, stdDevCount, stdDevK, stdDevKCount, mode, &outStd, outStdCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `upfirdn_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func upfirdnLen(nx: Int, nh: Int, up: Int, down: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_upfirdn_len(nx, nh, up, down, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `upfirdn_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func upfirdnLenF32(nx: Int, nh: Int, up: Int, down: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_upfirdn_len_f32(nx, nh, up, down, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePolyLen(nx: Int, up: Int, down: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_len(nx, up, down, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePolyLenF32(nx: Int, up: Int, down: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_len_f32(nx, up, down, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `kaiser_filter_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func kaiserFilterLen(up: Int, down: Int, halfWidth: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_kaiser_filter_len(up, down, halfWidth, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `kaiser_filter_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func kaiserFilterLenF32(up: Int, down: Int, halfWidth: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_kaiser_filter_len_f32(up, down, halfWidth, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `upfirdn`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func upfirdn(x: [Double], h: [Double], up: Int, down: Int, out: inout [Double]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_upfirdn(x, xCount, h, hCount, up, down, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `upfirdn`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func upfirdn(x: [Float], h: [Float], up: Int, down: Int, out: inout [Float]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_upfirdn_f32(x, xCount, h, hCount, up, down, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `upfirdn_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func upfirdnU(x: [Double], h: [Double], up: Int, down: Int, stdDev: [Double], out: inout [Double], outStd: inout [Double]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_upfirdn_u(x, xCount, h, hCount, up, down, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `upfirdn_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func upfirdnU(x: [Float], h: [Float], up: Int, down: Int, stdDev: [Float], out: inout [Float], outStd: inout [Float]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_upfirdn_u_f32(x, xCount, h, hCount, up, down, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `kaiser_lowpass`; returns the written filter length.
/// Throws `ConvError` when the library rejects an argument.
public func kaiserLowpass(up: Int, down: Int, halfWidth: Int, beta: Double, h: inout [Double]) throws -> Int {
    let hCount = h.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_kaiser_lowpass(up, down, halfWidth, beta, &h, hCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `kaiser_lowpass`; returns the written filter length.
/// Throws `ConvError` when the library rejects an argument.
public func kaiserLowpass(up: Int, down: Int, halfWidth: Int, beta: Float, h: inout [Float]) throws -> Int {
    let hCount = h.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_kaiser_lowpass_f32(up, down, halfWidth, beta, &h, hCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePoly(x: [Double], up: Int, down: Int, h: [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly(x, xCount, up, down, h, hCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePoly(x: [Float], up: Int, down: Int, h: [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_f32(x, xCount, up, down, h, hCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePolyU(x: [Double], up: Int, down: Int, h: [Double], stdDev: [Double], out: inout [Double], outStd: inout [Double]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_u(x, xCount, up, down, h, hCount, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePolyU(x: [Float], up: Int, down: Int, h: [Float], stdDev: [Float], out: inout [Float], outStd: inout [Float]) throws -> Int {
    let xCount = x.count
    let hCount = h.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_u_f32(x, xCount, up, down, h, hCount, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly_kaiser`; the filter buffer receives the designed filter.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePolyKaiser(x: [Double], up: Int, down: Int, halfWidth: Int, beta: Double, out: inout [Double], filter: inout [Double]) throws -> Int {
    let xCount = x.count
    let outCount = out.count
    let filterCount = filter.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_kaiser(x, xCount, up, down, halfWidth, beta, &out, outCount, &filter, filterCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_poly_kaiser`; the filter buffer receives the designed filter.
/// Throws `ConvError` when the library rejects an argument.
public func resamplePolyKaiser(x: [Float], up: Int, down: Int, halfWidth: Int, beta: Float, out: inout [Float], filter: inout [Float]) throws -> Int {
    let xCount = x.count
    let outCount = out.count
    let filterCount = filter.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_poly_kaiser_f32(x, xCount, up, down, halfWidth, beta, &out, outCount, &filter, filterCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_fourier`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func resampleFourier(x: [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_fourier(x, xCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_fourier`; returns the written sample count.
/// Throws `ConvError` when the library rejects an argument.
public func resampleFourier(x: [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_fourier_f32(x, xCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_fourier_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func resampleFourierU(x: [Double], stdDev: [Double], out: inout [Double], outStd: inout [Double]) throws -> Int {
    let xCount = x.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_fourier_u(x, xCount, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `resample_fourier_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func resampleFourierU(x: [Float], stdDev: [Float], out: inout [Float], outStd: inout [Float]) throws -> Int {
    let xCount = x.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_resample_fourier_u_f32(x, xCount, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_coeffs_work_len` length helper, in `double` words.
/// Throws `ConvError` when the library rejects an argument.
public func savgolCoeffsWorkLen(window: Int, degree: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_coeffs_work_len(window, degree, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_coeffs_work_len` length helper, in `double` words.
/// Throws `ConvError` when the library rejects an argument.
public func savgolCoeffsWorkLenF32(window: Int, degree: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_coeffs_work_len_f32(window, degree, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_filter_work_len` length helper, in `double` words.
/// Throws `ConvError` when the library rejects an argument.
public func savgolFilterWorkLen(window: Int, degree: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_filter_work_len(window, degree, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_filter_work_len` length helper, in `double` words.
/// Throws `ConvError` when the library rejects an argument.
public func savgolFilterWorkLenF32(window: Int, degree: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_filter_work_len_f32(window, degree, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_kernel_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianKernelLen(sigma: Double, truncate: Double) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_kernel_len(sigma, truncate, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_kernel_len` length helper.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianKernelLen(sigma: Float, truncate: Float) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_kernel_len_f32(sigma, truncate, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count.
/// Throws `ConvError` when the library rejects an argument.
public func savgolCoeffs(window: Int, degree: Int, deriv: Int, delta: Double, coeffs: inout [Double], work: inout [Double]) throws -> Int {
    let coeffsCount = coeffs.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_coeffs(window, degree, deriv, delta, &coeffs, coeffsCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count.
/// Throws `ConvError` when the library rejects an argument.
public func savgolCoeffs(window: Int, degree: Int, deriv: Int, delta: Float, coeffs: inout [Float], work: inout [Double]) throws -> Int {
    let coeffsCount = coeffs.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_coeffs_f32(window, degree, deriv, delta, &coeffs, coeffsCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values.
/// Throws `ConvError` when the library rejects an argument.
public func savgolFilter(x: [Double], window: Int, degree: Int, deriv: Int, delta: Double, edge: Int32, cval: Double, out: inout [Double], work: inout [Double]) throws -> Int {
    let xCount = x.count
    let outCount = out.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_filter(x, xCount, window, degree, deriv, delta, edge, cval, &out, outCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values.
/// Throws `ConvError` when the library rejects an argument.
public func savgolFilter(x: [Float], window: Int, degree: Int, deriv: Int, delta: Float, edge: Int32, cval: Float, out: inout [Float], work: inout [Double]) throws -> Int {
    let xCount = x.count
    let outCount = out.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_filter_f32(x, xCount, window, degree, deriv, delta, edge, cval, &out, outCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_filter_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func savgolFilterU(x: [Double], window: Int, degree: Int, deriv: Int, delta: Double, edge: Int32, cval: Double, stdDev: [Double], out: inout [Double], outStd: inout [Double], work: inout [Double]) throws -> Int {
    let xCount = x.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_filter_u(x, xCount, window, degree, deriv, delta, edge, cval, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `savgol_filter_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func savgolFilterU(x: [Float], window: Int, degree: Int, deriv: Int, delta: Float, edge: Int32, cval: Float, stdDev: [Float], out: inout [Float], outStd: inout [Float], work: inout [Double]) throws -> Int {
    let xCount = x.count
    let stdDevCount = stdDev.count
    let outCount = out.count
    let outStdCount = outStd.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_savgol_filter_u_f32(x, xCount, window, degree, deriv, delta, edge, cval, stdDev, stdDevCount, &out, outCount, &outStd, outStdCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_kernel`; returns the written kernel length.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianKernel(sigma: Double, order: Int, truncate: Double, kernel: inout [Double]) throws -> Int {
    let kernelCount = kernel.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_kernel(sigma, order, truncate, &kernel, kernelCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_kernel`; returns the written kernel length.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianKernel(sigma: Float, order: Int, truncate: Float, kernel: inout [Float]) throws -> Int {
    let kernelCount = kernel.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_kernel_f32(sigma, order, truncate, &kernel, kernelCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter1d(x: [Double], sigma: Double, order: Int, truncate: Double, edge: Int32, cval: Double, kernel: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    let kernelCount = kernel.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_1d(x, xCount, sigma, order, truncate, edge, cval, &kernel, kernelCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter1d(x: [Float], sigma: Float, order: Int, truncate: Float, edge: Int32, cval: Float, kernel: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    let kernelCount = kernel.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_1d_f32(x, xCount, sigma, order, truncate, edge, cval, &kernel, kernelCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter1dU(x: [Double], sigma: Double, order: Int, truncate: Double, edge: Int32, cval: Double, stdDev: [Double], kernel: inout [Double], out: inout [Double], outStd: inout [Double]) throws -> Int {
    let xCount = x.count
    let stdDevCount = stdDev.count
    let kernelCount = kernel.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_1d_u(x, xCount, sigma, order, truncate, edge, cval, stdDev, stdDevCount, &kernel, kernelCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter1dU(x: [Float], sigma: Float, order: Int, truncate: Float, edge: Int32, cval: Float, stdDev: [Float], kernel: inout [Float], out: inout [Float], outStd: inout [Float]) throws -> Int {
    let xCount = x.count
    let stdDevCount = stdDev.count
    let kernelCount = kernel.count
    let outCount = out.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_1d_u_f32(x, xCount, sigma, order, truncate, edge, cval, stdDev, stdDevCount, &kernel, kernelCount, &out, outCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter2d(x: [Double], shape: [Int], sigma: [Double], order: [Int], truncate: Double, edge: Int32, cval: Double, kernel: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 2, "shape")
    try requireCount(sigma.count, 2, "sigma")
    try requireCount(order.count, 2, "order")
    let kernelCount = kernel.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_2d(x, xCount, shape, sigma, order, truncate, edge, cval, &kernel, kernelCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter2d(x: [Float], shape: [Int], sigma: [Float], order: [Int], truncate: Float, edge: Int32, cval: Float, kernel: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 2, "shape")
    try requireCount(sigma.count, 2, "sigma")
    try requireCount(order.count, 2, "order")
    let kernelCount = kernel.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_2d_f32(x, xCount, shape, sigma, order, truncate, edge, cval, &kernel, kernelCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter3d(x: [Double], shape: [Int], sigma: [Double], order: [Int], truncate: Double, edge: Int32, cval: Double, kernel: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    try requireCount(sigma.count, 3, "sigma")
    try requireCount(order.count, 3, "order")
    let kernelCount = kernel.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_3d(x, xCount, shape, sigma, order, truncate, edge, cval, &kernel, kernelCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values.
/// Throws `ConvError` when the library rejects an argument.
public func gaussianFilter3d(x: [Float], shape: [Int], sigma: [Float], order: [Int], truncate: Float, edge: Int32, cval: Float, kernel: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int {
    let xCount = x.count
    try requireCount(shape.count, 3, "shape")
    try requireCount(sigma.count, 3, "sigma")
    try requireCount(order.count, 3, "order")
    let kernelCount = kernel.count
    let workCount = work.count
    let outCount = out.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_gaussian_filter_3d_f32(x, xCount, shape, sigma, order, truncate, edge, cval, &kernel, kernelCount, &work, workCount, &out, outCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_asls_work_len` length helper, in `double` words.
/// Throws `ConvError` when the library rejects an argument.
public func baselineAslsWorkLen(n: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_asls_work_len(n, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_asls_work_len` length helper, in `double` words.
/// Throws `ConvError` when the library rejects an argument.
public func baselineAslsWorkLenF32(n: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_asls_work_len_f32(n, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count.
/// Throws `ConvError` when the library rejects an argument.
public func baselineTwoRanges(x: [Double], y: [Double], left: [Double], right: [Double], baseline: inout [Double], corrected: inout [Double]) throws -> Int {
    let xCount = x.count
    let yCount = y.count
    try requireCount(left.count, 2, "left")
    try requireCount(right.count, 2, "right")
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_two_ranges(x, xCount, y, yCount, left, right, &baseline, baselineCount, &corrected, correctedCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count.
/// Throws `ConvError` when the library rejects an argument.
public func baselineTwoRanges(x: [Float], y: [Float], left: [Float], right: [Float], baseline: inout [Float], corrected: inout [Float]) throws -> Int {
    let xCount = x.count
    let yCount = y.count
    try requireCount(left.count, 2, "left")
    try requireCount(right.count, 2, "right")
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_two_ranges_f32(x, xCount, y, yCount, left, right, &baseline, baselineCount, &corrected, correctedCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count.
/// Throws `ConvError` when the library rejects an argument.
public func baselinePolynomial(x: [Double], y: [Double], degree: Int, clips: Int, baseline: inout [Double], corrected: inout [Double]) throws -> Int {
    let xCount = x.count
    let yCount = y.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_polynomial(x, xCount, y, yCount, degree, clips, &baseline, baselineCount, &corrected, correctedCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count.
/// Throws `ConvError` when the library rejects an argument.
public func baselinePolynomial(x: [Float], y: [Float], degree: Int, clips: Int, baseline: inout [Float], corrected: inout [Float]) throws -> Int {
    let xCount = x.count
    let yCount = y.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_polynomial_f32(x, xCount, y, yCount, degree, clips, &baseline, baselineCount, &corrected, correctedCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves.
/// Throws `ConvError` when the library rejects an argument.
public func baselineAsls(y: [Double], lambda: Double, p: Double, maxIter: Int, tol: Double, baseline: inout [Double], corrected: inout [Double], work: inout [Double]) throws -> Int {
    let yCount = y.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_asls(y, yCount, lambda, p, maxIter, tol, &baseline, baselineCount, &corrected, correctedCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves.
/// Throws `ConvError` when the library rejects an argument.
public func baselineAsls(y: [Float], lambda: Float, p: Float, maxIter: Int, tol: Float, baseline: inout [Float], corrected: inout [Float], work: inout [Double]) throws -> Int {
    let yCount = y.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_asls_f32(y, yCount, lambda, p, maxIter, tol, &baseline, baselineCount, &corrected, correctedCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_blank`; baseline = scale * blank; returns the sample count.
/// Throws `ConvError` when the library rejects an argument.
public func baselineBlank(y: [Double], blank: [Double], scale: Double, baseline: inout [Double], corrected: inout [Double]) throws -> Int {
    let yCount = y.count
    let blankCount = blank.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_blank(y, yCount, blank, blankCount, scale, &baseline, baselineCount, &corrected, correctedCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_blank`; baseline = scale * blank; returns the sample count.
/// Throws `ConvError` when the library rejects an argument.
public func baselineBlank(y: [Float], blank: [Float], scale: Float, baseline: inout [Float], corrected: inout [Float]) throws -> Int {
    let yCount = y.count
    let blankCount = blank.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_blank_f32(y, yCount, blank, blankCount, scale, &baseline, baselineCount, &corrected, correctedCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_blank_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func baselineBlankU(y: [Double], blank: [Double], scale: Double, stdY: [Double], stdBlank: [Double], baseline: inout [Double], corrected: inout [Double], outStd: inout [Double]) throws -> Int {
    let yCount = y.count
    let blankCount = blank.count
    let stdYCount = stdY.count
    let stdBlankCount = stdBlank.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_blank_u(y, yCount, blank, blankCount, scale, stdY, stdYCount, stdBlank, stdBlankCount, &baseline, baselineCount, &corrected, correctedCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `baseline_blank_u`; independent standard uncertainties in sample units.
/// Throws `ConvError` when the library rejects an argument.
public func baselineBlankU(y: [Float], blank: [Float], scale: Float, stdY: [Float], stdBlank: [Float], baseline: inout [Float], corrected: inout [Float], outStd: inout [Float]) throws -> Int {
    let yCount = y.count
    let blankCount = blank.count
    let stdYCount = stdY.count
    let stdBlankCount = stdBlank.count
    let baselineCount = baseline.count
    let correctedCount = corrected.count
    let outStdCount = outStd.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_baseline_blank_u_f32(y, yCount, blank, blankCount, scale, stdY, stdYCount, stdBlank, stdBlankCount, &baseline, baselineCount, &corrected, correctedCount, &outStd, outStdCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `find_peaks_work_len` length helper, in `size_t` words.
/// Throws `ConvError` when the library rejects an argument.
public func findPeaksWorkLen(n: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_find_peaks_work_len(n, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `find_peaks_work_len` length helper, in `size_t` words.
/// Throws `ConvError` when the library rejects an argument.
public func findPeaksWorkLenF32(n: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_find_peaks_work_len_f32(n, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count.
/// Throws `ConvError` when the library rejects an argument.
public func findPeaks(x: [Double], y: [Double], limits: [Double], peaks: inout [Peak], work: inout [Int]) throws -> Int {
    let xCount = x.count
    let yCount = y.count
    try requireCount(limits.count, 5, "limits")
    var peaksC = [RmConvPeak](repeating: RmConvPeak(), count: peaks.count)
    let peaksCount = peaks.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_find_peaks(x, xCount, y, yCount, limits, &peaksC, peaksCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    for i in 0..<min(Int(result0), peaks.count) { peaks[i] = Peak(peaksC[i]) }
    return result0
}

/// Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count.
/// Throws `ConvError` when the library rejects an argument.
public func findPeaks(x: [Float], y: [Float], limits: [Float], peaks: inout [PeakF32], work: inout [Int]) throws -> Int {
    let xCount = x.count
    let yCount = y.count
    try requireCount(limits.count, 5, "limits")
    var peaksC = [RmConvPeak_f32](repeating: RmConvPeak_f32(), count: peaks.count)
    let peaksCount = peaks.count
    let workCount = work.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_find_peaks_f32(x, xCount, y, yCount, limits, &peaksC, peaksCount, &work, workCount, &result0, &detail)
    try check(code, detail)
    for i in 0..<min(Int(result0), peaks.count) { peaks[i] = PeakF32(peaksC[i]) }
    return result0
}

/// Core `peak_area`; area of the curve between `lo` and `hi`.
/// Throws `ConvError` when the library rejects an argument.
public func peakArea(x: [Double], y: [Double], lo: Double, hi: Double) throws -> Double {
    let xCount = x.count
    let yCount = y.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = rm_conv_peak_area(x, xCount, y, yCount, lo, hi, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_area`; area of the curve between `lo` and `hi`.
/// Throws `ConvError` when the library rejects an argument.
public func peakArea(x: [Float], y: [Float], lo: Float, hi: Float) throws -> Float {
    let xCount = x.count
    let yCount = y.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = rm_conv_peak_area_f32(x, xCount, y, yCount, lo, hi, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi`.
/// Throws `ConvError` when the library rejects an argument.
public func peakAreaBaseline(x: [Double], y: [Double], lo: Double, hi: Double) throws -> Double {
    let xCount = x.count
    let yCount = y.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = rm_conv_peak_area_baseline(x, xCount, y, yCount, lo, hi, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi`.
/// Throws `ConvError` when the library rejects an argument.
public func peakAreaBaseline(x: [Float], y: [Float], lo: Float, hi: Float) throws -> Float {
    let xCount = x.count
    let yCount = y.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = rm_conv_peak_area_baseline_f32(x, xCount, y, yCount, lo, hi, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_area_u`; independent standard uncertainties of `y`.
/// Throws `ConvError` when the library rejects an argument.
public func peakAreaU(x: [Double], y: [Double], stdY: [Double], lo: Double, hi: Double) throws -> Uncertain<Double> {
    let xCount = x.count
    let yCount = y.count
    let stdYCount = stdY.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    var result1: Double = 0
    let code = rm_conv_peak_area_u(x, xCount, y, yCount, stdY, stdYCount, lo, hi, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `peak_area_u`; independent standard uncertainties of `y`.
/// Throws `ConvError` when the library rejects an argument.
public func peakAreaU(x: [Float], y: [Float], stdY: [Float], lo: Float, hi: Float) throws -> Uncertain<Float> {
    let xCount = x.count
    let yCount = y.count
    let stdYCount = stdY.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    var result1: Float = 0
    let code = rm_conv_peak_area_u_f32(x, xCount, y, yCount, stdY, stdYCount, lo, hi, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `peak_area_baseline_u`; independent standard uncertainties of `y`.
/// Throws `ConvError` when the library rejects an argument.
public func peakAreaBaselineU(x: [Double], y: [Double], stdY: [Double], lo: Double, hi: Double) throws -> Uncertain<Double> {
    let xCount = x.count
    let yCount = y.count
    let stdYCount = stdY.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    var result1: Double = 0
    let code = rm_conv_peak_area_baseline_u(x, xCount, y, yCount, stdY, stdYCount, lo, hi, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `peak_area_baseline_u`; independent standard uncertainties of `y`.
/// Throws `ConvError` when the library rejects an argument.
public func peakAreaBaselineU(x: [Float], y: [Float], stdY: [Float], lo: Float, hi: Float) throws -> Uncertain<Float> {
    let xCount = x.count
    let yCount = y.count
    let stdYCount = stdY.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    var result1: Float = 0
    let code = rm_conv_peak_area_baseline_u_f32(x, xCount, y, yCount, stdY, stdYCount, lo, hi, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `peak_resolution` of two peaks.
/// Throws `ConvError` when the library rejects an argument.
public func peakResolution(a: Peak, b: Peak) throws -> Double {
    var aC = a.c
    var bC = b.c
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = rm_conv_peak_resolution(&aC, &bC, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_resolution` of two peaks.
/// Throws `ConvError` when the library rejects an argument.
public func peakResolution(a: PeakF32, b: PeakF32) throws -> Float {
    var aC = a.c
    var bC = b.c
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = rm_conv_peak_resolution_f32(&aC, &bC, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_resolution_u`; `std_position` and `std_width` hold two values each.
/// Throws `ConvError` when the library rejects an argument.
public func peakResolutionU(a: Peak, b: Peak, stdPosition: [Double], stdWidth: [Double]) throws -> Uncertain<Double> {
    var aC = a.c
    var bC = b.c
    try requireCount(stdPosition.count, 2, "std_position")
    try requireCount(stdWidth.count, 2, "std_width")
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    var result1: Double = 0
    let code = rm_conv_peak_resolution_u(&aC, &bC, stdPosition, stdWidth, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `peak_resolution_u`; `std_position` and `std_width` hold two values each.
/// Throws `ConvError` when the library rejects an argument.
public func peakResolutionU(a: PeakF32, b: PeakF32, stdPosition: [Float], stdWidth: [Float]) throws -> Uncertain<Float> {
    var aC = a.c
    var bC = b.c
    try requireCount(stdPosition.count, 2, "std_position")
    try requireCount(stdWidth.count, 2, "std_width")
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    var result1: Float = 0
    let code = rm_conv_peak_resolution_u_f32(&aC, &bC, stdPosition, stdWidth, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `noise_std` of a curve without a peak.
/// Throws `ConvError` when the library rejects an argument.
public func noiseStd(y: [Double]) throws -> Double {
    let yCount = y.count
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = rm_conv_noise_std(y, yCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `noise_std` of a curve without a peak.
/// Throws `ConvError` when the library rejects an argument.
public func noiseStd(y: [Float]) throws -> Float {
    let yCount = y.count
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = rm_conv_noise_std_f32(y, yCount, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_snr`; prominence divided by `noise`.
/// Throws `ConvError` when the library rejects an argument.
public func peakSnr(peak: Peak, noise: Double) throws -> Double {
    var peakC = peak.c
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    let code = rm_conv_peak_snr(&peakC, noise, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_snr`; prominence divided by `noise`.
/// Throws `ConvError` when the library rejects an argument.
public func peakSnr(peak: PeakF32, noise: Float) throws -> Float {
    var peakC = peak.c
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    let code = rm_conv_peak_snr_f32(&peakC, noise, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise.
/// Throws `ConvError` when the library rejects an argument.
public func peakSnrU(peak: Peak, noise: Double, stdProminence: Double, stdNoise: Double) throws -> Uncertain<Double> {
    var peakC = peak.c
    var detail = RmConvErrorDetail()
    var result0: Double = 0
    var result1: Double = 0
    let code = rm_conv_peak_snr_u(&peakC, noise, stdProminence, stdNoise, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise.
/// Throws `ConvError` when the library rejects an argument.
public func peakSnrU(peak: PeakF32, noise: Float, stdProminence: Float, stdNoise: Float) throws -> Uncertain<Float> {
    var peakC = peak.c
    var detail = RmConvErrorDetail()
    var result0: Float = 0
    var result1: Float = 0
    let code = rm_conv_peak_snr_u_f32(&peakC, noise, stdProminence, stdNoise, &result0, &result1, &detail)
    try check(code, detail)
    return Uncertain(value: result0, standardDeviation: result1)
}

/// Workspace in `uint64_t` words, including aligned result staging for `convolve_exact`.
/// Throws `ConvError` when the library rejects an argument.
public func exactScratchLen(nx: Int, nk: Int) throws -> Int {
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_exact_scratch_len(nx, nk, &result0, &detail)
    try check(code, detail)
    return result0
}

/// Exact i64 convolution; result = `out_hi * 2^64 + out_lo`. No floating conversion.
/// Throws `ConvError` when the library rejects an argument.
public func convolveExact(x: [Int64], k: [Int64], scratch: inout [UInt64], outLo: inout [UInt64], outHi: inout [Int64]) throws -> Int {
    let xCount = x.count
    let kCount = k.count
    let scratchCount = scratch.count
    var detail = RmConvErrorDetail()
    var result0: Int = 0
    let code = rm_conv_convolve_exact(x, xCount, k, kCount, &scratch, scratchCount, &outLo, &outHi, min(outLo.count, outHi.count), &result0, &detail)
    try check(code, detail)
    return result0
}

/// Gives the kind of a native error code.
public func errorKind(_ code: Int32) -> ConvErrorKind {
    ConvErrorKind(rawValue: rm_conv_error_kind(code)) ?? .unknownError
}

/// Gives the name of the kind of a native error code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_conv_error_kind_name(code))
}

/// Tells the version of the native library.
public func version() -> String {
    String(cString: rm_conv_version())
}
