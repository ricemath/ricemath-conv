import Foundation
import RiceMathConv
import XCTest

/// Replays the data of the Java tests with the tolerances of the Java tests.
final class ReplayTests: XCTestCase {
    /// Calls the wrapper of one function of the replay file; `T` is the sample type.
    static func call64(
        _ name: String, x: [Double], k: [Double], mode: Int32, block: Int, snr: Double, out: inout [Double]
    ) throws -> Int {
        let scratchLength: Int
        switch name {
        case "wiener_deconvolve": scratchLength = (try? wienerScratchLen(ny: x.count)) ?? 0
        case "overlap_save": scratchLength = (try? streamScratchLen(nk: k.count, block: block)) ?? 0
        default: scratchLength = (try? fftScratchLen(nx: x.count, nk: k.count)) ?? 0
        }
        var scratch = [Double](repeating: 0, count: 2 * scratchLength)
        var history = [Double](repeating: 0, count: max(0, k.count - 1))
        switch name {
        case "convolve": return try convolve(x: x, k: k, mode: mode, out: &out)
        case "correlate": return try correlate(x: x, k: k, mode: mode, out: &out)
        case "fftconvolve": return try fftconvolve(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "fftcorrelate": return try fftcorrelate(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "oaconvolve": return try oaconvolve(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "oacorrelate": return try oacorrelate(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "convolve_auto": return try convolveAuto(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "correlate_auto": return try correlateAuto(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "circular_convolve": return try circularConvolve(x: x, k: k, out: &out)
        case "circular_correlate": return try circularCorrelate(x: x, k: k, out: &out)
        case "overlap_save":
            return try overlapSave(x: x, k: k, block: block, scratch: &scratch, history: &history, out: &out)
        case "wiener_deconvolve":
            return try wienerDeconvolve(y: x, k: k, snr: snr, scratch: &scratch, out: &out)
        default: throw TestFault("replay has no call for \(name)")
        }
    }

    /// Calls the wrapper of one function of the replay file; `T` is the sample type.
    static func call32(
        _ name: String, x: [Float], k: [Float], mode: Int32, block: Int, snr: Float, out: inout [Float]
    ) throws -> Int {
        let scratchLength: Int
        switch name {
        case "wiener_deconvolve": scratchLength = (try? wienerScratchLenF32(ny: x.count)) ?? 0
        case "overlap_save": scratchLength = (try? streamScratchLenF32(nk: k.count, block: block)) ?? 0
        default: scratchLength = (try? fftScratchLenF32(nx: x.count, nk: k.count)) ?? 0
        }
        var scratch = [Float](repeating: 0, count: 2 * scratchLength)
        var history = [Float](repeating: 0, count: max(0, k.count - 1))
        switch name {
        case "convolve": return try convolve(x: x, k: k, mode: mode, out: &out)
        case "correlate": return try correlate(x: x, k: k, mode: mode, out: &out)
        case "fftconvolve": return try fftconvolve(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "fftcorrelate": return try fftcorrelate(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "oaconvolve": return try oaconvolve(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "oacorrelate": return try oacorrelate(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "convolve_auto": return try convolveAuto(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "correlate_auto": return try correlateAuto(x: x, k: k, mode: mode, scratch: &scratch, out: &out)
        case "circular_convolve": return try circularConvolve(x: x, k: k, out: &out)
        case "circular_correlate": return try circularCorrelate(x: x, k: k, out: &out)
        case "overlap_save":
            return try overlapSave(x: x, k: k, block: block, scratch: &scratch, history: &history, out: &out)
        case "wiener_deconvolve":
            return try wienerDeconvolve(y: x, k: k, snr: snr, scratch: &scratch, out: &out)
        default: throw TestFault("replay has no call for \(name)")
        }
    }

    static func replayValues(single: Bool) throws -> (rows: Int, names: Set<String>) {
        var rows = 0
        var names = Set<String>()
        for line in try dataLines("tests/fixtures/values\(single ? "_f32" : "").tsv") where !line.hasPrefix("function") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if f[2] != "r" { continue }
            let x = try values(f[5]), k = try values(f[6])
            let count = try XCTUnwrap(Int(f[7]))
            let mode: Int32 = f[3] == "same" ? 1 : f[3] == "valid" ? 2 : 0
            let param = f[4]
            let block = Int(param) ?? 0
            let snr = f[0] == "wiener_deconvolve" ? try number(param) : 0
            var actual: [Double] = []
            do {
                var written = 0
                if single {
                    var out = [Float](repeating: 0, count: count)
                    written = try Self.call32(f[0], x: x.map(Float.init), k: k.map(Float.init),
                                              mode: mode, block: block, snr: Float(snr), out: &out)
                    actual = out.prefix(written).map(Double.init)
                } else {
                    var out = [Double](repeating: 0, count: count)
                    written = try Self.call64(f[0], x: x, k: k, mode: mode, block: block, snr: snr, out: &out)
                    actual = Array(out.prefix(written))
                }
                try require(f[8] == "-", "expected error \(f[8]) in \(f[0]) \(f[1])")
                try checkBound(actual, f[9], f[10], f[11], single: single, routeX: f[12])
            } catch let error as ConvError {
                try require(f[8] == "InvalidInput:\(error.field)" && error.kind == .invalidInput,
                            "unexpected error \(error) in \(f[0]) \(f[1])")
            } catch {
                throw TestFault("\(single ? "f32" : "f64") \(f[0]) \(f[1]): \(error)")
            }
            names.insert("rm_conv_" + f[0] + (single ? "_f32" : ""))
            rows += 1
        }
        return (rows, names)
    }

    static func exactCall(_ name: String, single: Bool, _ a: [Int]) throws -> Int {
        let m = Int32(truncatingIfNeeded: a.count > 2 ? a[2] : 0)
        switch name {
        case "fft_len": return single ? try fftLenF32(nx: a[0], nk: a[1]) : try fftLen(nx: a[0], nk: a[1])
        case "fft_scratch_len":
            return single ? try fftScratchLenF32(nx: a[0], nk: a[1]) : try fftScratchLen(nx: a[0], nk: a[1])
        case "oa_block_len":
            return single ? try oaBlockLenF32(nx: a[0], nk: a[1]) : try oaBlockLen(nx: a[0], nk: a[1])
        case "oa_scratch_len":
            return single ? try oaScratchLenF32(nx: a[0], nk: a[1]) : try oaScratchLen(nx: a[0], nk: a[1])
        case "stream_scratch_len":
            return single ? try streamScratchLenF32(nk: a[0], block: a[1])
                : try streamScratchLen(nk: a[0], block: a[1])
        case "wiener_scratch_len":
            return single ? try wienerScratchLenF32(ny: a[0]) : try wienerScratchLen(ny: a[0])
        case "output_len":
            return single ? try outputLenF32(nx: a[0], nk: a[1], mode: m) : try outputLen(nx: a[0], nk: a[1], mode: m)
        case "method_cost":
            let c = Int32(truncatingIfNeeded: a[3])
            let m0 = Int32(truncatingIfNeeded: a[0])
            return single ? try methodCostF32(method: m0, nx: a[1], nk: a[2], complex: c)
                : try methodCost(method: m0, nx: a[1], nk: a[2], complex: c)
        case "choose_method":
            let c = Int32(truncatingIfNeeded: a[2]), f = Int32(truncatingIfNeeded: a[3])
            return Int(single ? try chooseMethodF32(nx: a[0], nk: a[1], complex: c, finite: f)
                       : try chooseMethod(nx: a[0], nk: a[1], complex: c, finite: f))
        default: throw TestFault("exact replay has no call for \(name)")
        }
    }

    static func replayExact() throws -> (rows: Int, names: Set<String>) {
        var rows = 0
        var names = Set<String>()
        let methods = ["direct", "fft", "overlap_add"]
        for line in try dataLines("tests/fixtures/exact.tsv") where !line.hasPrefix("function") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let args: [Int] = try f[1].split(separator: ",").map { token in
                switch token {
                case "full", "direct": return 0
                case "same", "fft": return 1
                case "valid", "overlap_add": return 2
                default:
                    guard let value = UInt(token) else { throw TestFault("argument \(token)") }
                    return Int(bitPattern: value)
                }
            }
            for single in [false, true] {
                do {
                    let result = try exactCall(f[0], single: single, args)
                    let got = f[0] == "choose_method" ? methods[result] : String(UInt(bitPattern: result))
                    try require(f[2] == "-" && got == f[3], "\(line) got \(got)")
                    if f[4] != "-" { try require(got == f[4], "exact route X: \(line)") }
                } catch let error as ConvError {
                    let got = error.kind == .noValue ? "NoValue" : "InvalidInput:\(error.field)"
                    try require(f[2] == got, "\(line) got \(error)")
                }
                names.insert("rm_conv_" + f[0] + (single ? "_f32" : ""))
                rows += 1
            }
        }
        return (rows, names)
    }

    static func dataRows(_ file: String, _ function: String) throws -> [[String]] {
        try dataLines("tests/data/\(file)").map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
            .filter { $0[0] == function }
    }

    static func replayBaselineAndPeaks() throws -> (rows: Int, names: Set<String>) {
        var rows = 0
        for r in try dataRows("baseline.tsv", "baseline_two_ranges") {
            let x = try values(r[6]), y = try values(r[7]), want = try values(r[8])
            var b = [Double](repeating: 0, count: x.count), c = b
            let left = [try number(r[2]), try number(r[3])], right = [try number(r[4]), try number(r[5])]
            let n = try baselineTwoRanges(x: x, y: y, left: left, right: right, baseline: &b, corrected: &c)
            try require(n == x.count, "baseline count")
            for i in 0..<want.count { try require(abs(b[i] - want[i]) <= 1e-12, "two ranges \(r[1])") }
            rows += 1
        }
        for r in try dataRows("peaks.tsv", "find_peaks") where r[1] != "gauss" {
            let x = try values(r[6]), y = try values(r[7]), want = try values(r[8])
            var limits = [Double](repeating: .nan, count: 5)
            limits[0] = try number(r[5]); limits[1] = try number(r[3])
            limits[2] = try number(r[4]); limits[4] = try number(r[2])
            limits = limits.map { $0.isFinite ? $0 : .nan }
            var peaks = [Peak](repeating: Peak(), count: x.count)
            var work = [Int](repeating: 0, count: 8 * x.count + 8)
            let n = try findPeaks(x: x, y: y, limits: limits, peaks: &peaks, work: &work)
            try require(n * 10 == want.count, "peak count \(r[1])")
            for i in 0..<n {
                try require(Double(peaks[i].index) == want[i * 10] && abs(peaks[i].height - want[i * 10 + 2]) <= 1e-12, "peak \(r[1])")
            }
            if n > 0 {
                try require(try peakSnr(peak: peaks[0], noise: 2) > 0, "snr")
                try require(try peakArea(x: x, y: y, lo: x[0], hi: x[x.count - 1]).isFinite, "area")
            }
            rows += 1
        }
        try require(rows > 0, "no baseline or peak rows")
        return (rows, ["rm_conv_baseline_two_ranges", "rm_conv_find_peaks", "rm_conv_peak_snr", "rm_conv_peak_area"])
    }

    func testReplayAgreesWithTheJavaTolerances() throws {
        var seen = Set<String>()
        for single in [false, true] {
            let (rows, names) = try Self.replayValues(single: single)
            XCTAssertGreaterThan(rows, 100, "no replay rows")
            print("Swift \(single ? "f32" : "f64") replay: \(rows) rows at repository bounds")
            seen.formUnion(names)
        }
        let exact = try Self.replayExact()
        XCTAssertGreaterThan(exact.rows, 100)
        print("Swift exact replay: \(exact.rows) rows")
        let peaks = try Self.replayBaselineAndPeaks()
        print("Swift baseline and peaks: \(peaks.rows) rows")
        seen.formUnion(exact.names)
        seen.formUnion(peaks.names)
        seen.formUnion(try ReplayTests.expanded())
        for name in try CoverageTests.headerNames().sorted() where !seen.contains(name) {
            print("Swift replay: \(name) has no replay data in tests/fixtures or tests/data; coverage only")
        }
    }

    static func expanded() throws -> Set<String> {
        let x: [Double] = [1, -2, 3], k: [Double] = [2, -0.5], sd: [Double] = [0.1, 0.2, 0.3], sk: [Double] = [0.05]
        var plain = [Double](repeating: 0, count: 4), out = plain, std = plain, work = [Double](repeating: 0, count: 64)
        _ = try convolve(x: x, k: k, out: &plain)
        let n = try convolveU(x: x, k: k, stdDev: sd, stdDevK: sk, outStd: &std, work: &work, out: &out)
        try require(n == 4 && out == plain, "uncertain value bits")
        for t in 0..<4 {
            var variance = 0.0
            for j in 0..<2 where t - j >= 0 && t - j < 3 {
                let i = t - j
                variance += pow(sd[i] * k[j], 2) + pow(x[i] * sk[0], 2) + pow(sd[i] * sk[0], 2)
            }
            try require(abs(std[t] * std[t] - variance) < 1e-13, "direct variance")
        }
        for bad: [Double] in [[-1], [.nan], [.infinity], [], [0, 0]] {
            do {
                _ = try convolveU(x: x, k: k, stdDev: bad, stdDevK: sk, outStd: &std, work: &work, out: &out)
                throw TestFault("accepted an invalid std_dev")
            } catch let error as ConvError {
                try require(error.field == "std_dev", "error field \(error.field)")
            }
        }
        var single = [Float](repeating: 0, count: 4), singleStd = single, singleWork = [Float](repeating: 0, count: 64)
        let m = try convolveU(x: x.map(Float.init), k: k.map(Float.init), stdDev: sd.map(Float.init),
                              stdDevK: sk.map(Float.init), outStd: &singleStd, work: &singleWork, out: &single)
        try require(m == 4, "f32 uncertain count")
        let a: [Int64] = [Int64.min / 16, Int64.min / 16], b: [Int64] = [17, 17]
        var scratch = [UInt64](repeating: 0, count: try exactScratchLen(nx: 2, nk: 2))
        var low = [UInt64](repeating: 0, count: 3), high = [Int64](repeating: 0, count: 3)
        try require(try convolveExact(x: a, k: b, scratch: &scratch, outLo: &low, outHi: &high) == 3, "integer count")
        let want = (Int64.min / 16).multipliedFullWidth(by: 17)
        try require(low[0] == want.low && high[0] == want.high, "wide integer result")
        return ["rm_conv_convolve_u", "rm_conv_convolve_u_f32", "rm_conv_convolve_exact", "rm_conv_exact_scratch_len"]
    }
}
