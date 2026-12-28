import CRiceMathConv

/// A value with its standard uncertainty, in the unit of the value.
public struct Uncertain<Value: Sendable>: Sendable {
    /// The value.
    public var value: Value
    /// The standard deviation of the value.
    public var standardDeviation: Value

    public init(value: Value, standardDeviation: Value) {
        self.value = value
        self.standardDeviation = standardDeviation
    }
}

/// One peak found in a curve (double precision).
public struct Peak: Sendable, Equatable {
    public var index = 0
    public var position = 0.0
    public var height = 0.0
    public var fitHeight = 0.0
    public var prominence = 0.0
    public var leftBase = 0
    public var rightBase = 0
    public var width = 0.0
    public var leftX = 0.0
    public var rightX = 0.0

    public init() {}

    init(_ c: RmConvPeak) {
        index = c.index
        position = c.position
        height = c.height
        fitHeight = c.fit_height
        prominence = c.prominence
        leftBase = c.left_base
        rightBase = c.right_base
        width = c.width
        leftX = c.left_x
        rightX = c.right_x
    }

    var c: RmConvPeak {
        RmConvPeak(
            index: index, position: position, height: height, fit_height: fitHeight,
            prominence: prominence, left_base: leftBase, right_base: rightBase, width: width,
            left_x: leftX, right_x: rightX)
    }
}

/// One peak found in a curve (single precision).
public struct PeakF32: Sendable, Equatable {
    public var index = 0
    public var position: Float = 0
    public var height: Float = 0
    public var fitHeight: Float = 0
    public var prominence: Float = 0
    public var leftBase = 0
    public var rightBase = 0
    public var width: Float = 0
    public var leftX: Float = 0
    public var rightX: Float = 0

    public init() {}

    init(_ c: RmConvPeak_f32) {
        index = c.index
        position = c.position
        height = c.height
        fitHeight = c.fit_height
        prominence = c.prominence
        leftBase = c.left_base
        rightBase = c.right_base
        width = c.width
        leftX = c.left_x
        rightX = c.right_x
    }

    var c: RmConvPeak_f32 {
        RmConvPeak_f32(
            index: index, position: position, height: height, fit_height: fitHeight,
            prominence: prominence, left_base: leftBase, right_base: rightBase, width: width,
            left_x: leftX, right_x: rightX)
    }
}

func withComplex64(
    _ buffer: inout [Double], _ body: (UnsafeMutablePointer<RmConvComplex>, Int) -> Int32
) -> Int32 {
    let count = buffer.count / 2
    if count == 0 {
        var dummy = RmConvComplex(re: 0, im: 0)
        return body(&dummy, 0)
    }
    return buffer.withUnsafeMutableBytes { raw in
        body(raw.baseAddress!.assumingMemoryBound(to: RmConvComplex.self), count)
    }
}

func withComplex32(
    _ buffer: inout [Float], _ body: (UnsafeMutablePointer<RmConvComplex_f32>, Int) -> Int32
) -> Int32 {
    let count = buffer.count / 2
    if count == 0 {
        var dummy = RmConvComplex_f32(re: 0, im: 0)
        return body(&dummy, 0)
    }
    return buffer.withUnsafeMutableBytes { raw in
        body(raw.baseAddress!.assumingMemoryBound(to: RmConvComplex_f32.self), count)
    }
}
