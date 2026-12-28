import Foundation
import XCTest

/// The root of the repository, from the place of this source file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Reads a text file of the repository; a missing file is a failure of the test.
func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
}

func dataLines(_ relative: String) throws -> [String] {
    try readText(relative).split(separator: "\n", omittingEmptySubsequences: true)
        .map(String.init).filter { !$0.hasPrefix("#") }
}

struct TestFault: Error, CustomStringConvertible {
    let description: String
    init(_ text: String) { description = text }
}

func require(_ ok: Bool, _ message: @autoclosure () -> String) throws {
    if !ok { throw TestFault(message()) }
}

func number(_ text: String) throws -> Double {
    switch text {
    case "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default:
        guard let value = Double(text) else { throw TestFault("not a number: \(text)") }
        return value
    }
}

func values(_ text: String) throws -> [Double] {
    if text.isEmpty || text == "empty" || text == "-" { return [] }
    return try text.split(separator: ",", omittingEmptySubsequences: false).map { try number(String($0)) }
}

/// The error bound of the Java replay: element bound or norm bound, and the route X bound.
func checkBound(
    _ actual: [Double], _ reference: String, _ tolerance: String, _ scales: String,
    single: Bool, routeX: String
) throws {
    let expected = try values(reference)
    let scale = try values(scales)
    try require(actual.count == expected.count, "result length")
    let eps = single ? 0x1p-23 : 0x1p-52
    let tiny = single ? Double(Float.leastNormalMagnitude) : Double.leastNormalMagnitude
    let parts = tolerance.split(separator: ":")
    guard parts.count == 2, let factor = Double(parts[1]) else { throw TestFault("tolerance") }
    let norm = parts[0] == "norm"
    let x = routeX == "-" ? expected : try values(routeX)
    var error = 0.0
    var divergence = 0.0
    for i in 0..<expected.count {
        if !expected[i].isFinite {
            let same = expected[i].isNaN ? actual[i].isNaN : actual[i] == expected[i]
            try require(same, "nonfinite result")
            continue
        }
        let bound = factor * (eps * scale[norm ? 0 : i] + tiny)
        try require(actual[i].isFinite, "finite result")
        let d = abs(actual[i] - expected[i])
        if norm {
            error = hypot(error, d)
            divergence = hypot(divergence, expected[i] - x[i])
        } else {
            try require(d <= bound, "element bound: \(d) > \(bound)")
            try require(
                !x[i].isFinite || abs(actual[i] - x[i]) <= bound + abs(x[i] - expected[i]),
                "route X element bound")
        }
    }
    if norm {
        let bound = factor * (eps * scale[0] + tiny)
        try require(error <= bound, "norm bound: \(error) > \(bound)")
        var dx = 0.0
        for i in 0..<expected.count where expected[i].isFinite { dx = hypot(dx, actual[i] - x[i]) }
        try require(dx <= bound + divergence, "route X norm bound")
    }
}
