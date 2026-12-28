import CRiceMathConv

/// The kind of an error; the value is the low byte of the native error code.
public enum ConvErrorKind: Int32, Sendable, CaseIterable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// The error that a call throws when the library rejects an argument.
public struct ConvError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ConvErrorKind
    /// The native error code.
    public let code: Int32
    /// The one-based place of the argument in the C call; 0 when it is not known.
    public let position: Int
    /// The name of the argument.
    public let field: String
    /// The text of the fault.
    public let reason: String

    init(kind: ConvErrorKind, code: Int32, position: Int, field: String, reason: String) {
        self.kind = kind
        self.code = code
        self.position = position
        self.field = field
        self.reason = reason
    }

    init(code: Int32, detail: RmConvErrorDetail) {
        self.kind = ConvErrorKind(rawValue: rm_conv_error_kind(code)) ?? .unknownError
        self.code = code
        self.position = Int(UInt32(bitPattern: code) >> 8)
        self.field = text(of: detail.field)
        self.reason = text(of: detail.reason)
    }

    public var description: String {
        "\(kind) \(field): \(reason)"
    }
}

private func text<T>(of storage: T) -> String {
    withUnsafeBytes(of: storage) { raw in
        String(decoding: raw.prefix(while: { $0 != 0 }), as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmConvErrorDetail) throws {
    if code != 0 {
        throw ConvError(code: code, detail: detail)
    }
}

func requireCount(_ count: Int, _ expected: Int, _ field: String) throws {
    if count != expected {
        throw ConvError(
            kind: .invalidInput, code: ConvErrorKind.invalidInput.rawValue, position: 0,
            field: field, reason: "must have \(expected) values")
    }
}
