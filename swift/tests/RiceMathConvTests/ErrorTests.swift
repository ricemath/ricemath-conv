import RiceMathConv
import XCTest

final class ErrorTests: XCTestCase {
    func testVersionAndKinds() {
        XCTAssertFalse(version().isEmpty)
        for code in 0...5 {
            XCTAssertEqual(errorKind(Int32(code)).rawValue, Int32(code))
            XCTAssertFalse(errorKindName(Int32(code)).isEmpty)
        }
    }

    func testErrorNamesFieldAndKeepsOutput() {
        var untouched: [Double] = [123]
        XCTAssertThrowsError(try convolve(x: [1, 2], k: [1], out: &untouched)) { error in
            guard let error = error as? ConvError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "out")
            XCTAssertFalse(error.reason.isEmpty)
            XCTAssertGreaterThan(error.position, 0)
        }
        XCTAssertEqual(untouched, [123])
    }

    func testFixedCountIsChecked() {
        var kernel = [Double](repeating: 0, count: 8)
        var work = [Double](repeating: 0, count: 8)
        var out = [Double](repeating: 0, count: 8)
        XCTAssertThrowsError(try gaussianFilter2d(
            x: [1, 2, 3, 4], shape: [2], sigma: [1, 1], order: [0, 0], truncate: 4,
            edge: 0, cval: 0, kernel: &kernel, work: &work, out: &out)) { error in
            XCTAssertEqual((error as? ConvError)?.field, "shape")
        }
    }

    func testFourThreads() async {
        let ok = await withTaskGroup(of: Bool.self) { group in
            for _ in 0..<4 {
                group.addTask { Self.work() }
            }
            var all = true
            for await result in group { all = all && result }
            return all
        }
        XCTAssertTrue(ok)
    }

    static func work() -> Bool {
        for _ in 0..<100 {
            do {
                var out = [Double](repeating: 0, count: 4)
                var scratch = [Double](repeating: 0, count: 2 * (try fftScratchLen(nx: 3, nk: 2)))
                _ = try fftconvolve(x: [1, 2, 3], k: [1, 1], mode: 0, scratch: &scratch, out: &out)
                if out != [1, 3, 5, 3] { return false }
                var untouched: [Double] = [123]
                do {
                    _ = try convolve(x: [1, 2], k: [1], out: &untouched)
                    return false
                } catch let error as ConvError {
                    if error.kind != .invalidInput || error.field != "out" || untouched != [123] { return false }
                }
            } catch {
                return false
            }
        }
        return true
    }
}
