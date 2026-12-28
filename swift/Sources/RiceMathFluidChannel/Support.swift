import CRiceMathFluidChannel

/// The kind of an error of the C library.
public enum FluidChannelErrorKind: Int32, Sendable, Equatable {
    case invalidInput = 1
    case outOfRange = 2
    case noValue = 3
    case noConvergence = 4
    case nullPointer = 5
    case panic = 6
    case unknownError = 7
}

/// An error of the C library: the kind, the input that caused it and a reason.
public struct FluidChannelError: Error, Sendable, Equatable {
    /// The kind of the error.
    public let kind: FluidChannelErrorKind
    /// The raw status code of the C library.
    public let code: Int32
    /// The zero-based position of the C parameter that caused the error, or nil.
    public let position: Int?
    /// The name of the input that caused the error, or an empty text.
    public let field: String
    /// The reason text of the C library, or an empty text.
    public let reason: String

    init(code: Int32, detail: rm_fluidchannel_error_detail) {
        let kindNumber = rm_fluidchannel_error_kind(code)
        self.code = code
        kind = FluidChannelErrorKind(rawValue: kindNumber) ?? .unknownError
        position = code >> 8 == 0 ? nil : Int(code >> 8) - 1
        field = text(of: detail.field)
        reason = text(of: detail.reason)
    }

    init(kind: FluidChannelErrorKind, field: String, reason: String) {
        self.kind = kind
        code = kind.rawValue
        position = nil
        self.field = field
        self.reason = reason
    }

    /// The name of the kind, as the C library writes it.
    public var kindName: String {
        String(cString: rm_fluidchannel_error_kind_name(code))
    }
}

/// The profile class of a water surface: M1 to A3.
public enum ProfileClass: Int32, Sendable, Equatable {
    case m1 = 1, m2, m3, s1, s2, s3, c1, c3, h2, h3, a2, a3

    static func checked(_ value: Int32) throws -> ProfileClass {
        guard let found = ProfileClass(rawValue: value) else {
            throw FluidChannelError(
                kind: .unknownError, field: "out", reason: "unknown profile class")
        }
        return found
    }
}

/// A note of an uncertain result: nothing to report, near a limit, or not available.
public struct Note: Sendable, Equatable {
    /// The raw note code: 0 for no note.
    public let code: Int32

    public init(code: Int32) {
        self.code = code
    }

    /// The text of the note, for example "near_limit: input 2"; "no note" for 0.
    public var text: String {
        String(cString: rm_fluidchannel_note_text(code))
    }

    /// True when an input is near a limit of its range.
    public var isNearLimit: Bool { code & 255 == 1 }

    /// True when the value and the standard deviation are not available (NaN).
    public var isUnavailable: Bool { code & 255 == 2 }

    /// The zero-based position of the input that the note names, or nil.
    public var inputPosition: Int? { code >> 8 == 0 ? nil : Int(code >> 8) - 1 }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_fluidchannel_version())
}

func text<T>(of characters: T) -> String {
    withUnsafeBytes(of: characters) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: rm_fluidchannel_error_detail) throws {
    if code != 0 {
        throw FluidChannelError(code: code, detail: detail)
    }
}

func requireCount(_ count: Int, expected: Int, field: String) throws {
    if count != expected {
        throw FluidChannelError(
            kind: .invalidInput, field: field, reason: "expected \(expected) values")
    }
}
