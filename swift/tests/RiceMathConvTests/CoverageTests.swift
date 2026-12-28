import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The C function names, read from the header when the test runs.
    static func headerNames() throws -> [String] {
        let header = try readText("capi/include/ricemath_conv.h")
        let pattern = try NSRegularExpression(pattern: "\\b(rm_conv_[a-z0-9_]+)\\(")
        let range = NSRange(header.startIndex..., in: header)
        var names: [String] = []
        for match in pattern.matches(in: header, range: range) {
            if let r = Range(match.range(at: 1), in: header), !names.contains(String(header[r])) {
                names.append(String(header[r]))
            }
        }
        return names
    }

    static func wrapperText() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathConv")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted()
            .map { try readText("swift/Sources/RiceMathConv/\($0)") }.joined(separator: "\n")
    }

    static func notInPackage() throws -> [String: String] {
        var found: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") { continue }
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            try require(cells.count == 2, "not-in-this-package.tsv needs function, tab, reason")
            found[cells[0]] = cells[1]
        }
        return found
    }

    /// Names the functions of the header that have no call and no reason.
    static func missing(names: [String], wrapper: String, reasons: [String: String]) -> [String] {
        names.filter { name in
            !wrapper.contains(name + "(") && reasons[name] == nil && reasons[String(name.dropFirst(8))] == nil
        }
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "the coverage test found no function in the header")
        let gaps = Self.missing(names: names, wrapper: try Self.wrapperText(), reasons: try Self.notInPackage())
        XCTAssertTrue(gaps.isEmpty, "functions with no Swift call and no reason: \(gaps.joined(separator: ", "))")
        print("Swift header coverage: \(names.count) functions read from the header")
    }

    func testAMissingFunctionIsNamed() throws {
        let gaps = Self.missing(names: ["rm_conv_new_thing", "rm_conv_fft_len"], wrapper: "rm_conv_fft_len(", reasons: [:])
        XCTAssertEqual(gaps, ["rm_conv_new_thing"])
        let excused = Self.missing(names: ["rm_conv_new_thing"], wrapper: "", reasons: ["rm_conv_new_thing": "reason"])
        XCTAssertTrue(excused.isEmpty)
    }

    func testPageHasNoPreparationLine() throws {
        let page = try readText("swift/README.md")
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
    }
}
