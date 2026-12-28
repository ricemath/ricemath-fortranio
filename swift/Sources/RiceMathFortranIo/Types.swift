import CRiceMathFortranIo

/// The kind of an error reported by the C library.
public enum FortranioErrorKind: Sendable, Equatable {
    case invalidInput
    case length
    case overflow
    case nullPointer
    case `internal`

    init(status: Int32) {
        switch status {
        case 1: self = .invalidInput
        case 2: self = .length
        case 3: self = .overflow
        case 4: self = .nullPointer
        default: self = .internal
        }
    }
}

/// An error of the library. The process goes on after it.
public struct FortranioError: Error, Sendable, Equatable {
    /// The kind of the error.
    public let kind: FortranioErrorKind
    /// The name of the argument at fault, for example `text`.
    public let arg: String
    /// The byte offset in the input; 0 when it does not apply.
    public let position: UInt64
    /// A short explanation.
    public let reason: String
}

/// Whether a blank field is read as null or as zero.
public enum Blanks: Sendable, Equatable {
    case null
    case zero
}

/// The byte order of the record markers of an unformatted file.
public enum Endian: Sendable, Equatable {
    case little
    case big
}

/// The kind of a value to read.
public enum ValueKind: Sendable, Equatable {
    case int4, int8, real4, real8, complex4, complex8, logical
    case text(width: Int)
}

/// A value of a Fortran program.
public enum Value: Sendable, Equatable {
    case int4(Int32)
    case int8(Int64)
    case real4(Float)
    case real8(Double)
    case complex4(Float, Float)
    case complex8(Double, Double)
    case logical(Bool)
    case text(String)
}

/// The digits of a number in exponent form and its decimal exponent.
public struct DigitsExp: Sendable, Equatable {
    public let digits: String
    public let exponent: Int32
}

/// The options of a comparison. The default is exact numbers.
public struct CompareOptions: Sendable, Equatable {
    public var absTol: Double
    public var relTol: Double
    public var printedDigits: Int32
    public var nanEqual: Bool
    public var exactBlanks: Bool

    public init(absTol: Double = 0, relTol: Double = 0, printedDigits: Int32 = 0,
                nanEqual: Bool = false, exactBlanks: Bool = false) {
        self.absTol = absTol
        self.relTol = relTol
        self.printedDigits = printedDigits
        self.nanEqual = nanEqual
        self.exactBlanks = exactBlanks
    }
}

/// The result of a comparison or a replay.
public struct CompareReport: Sendable, Equatable {
    public let equal: Bool
    public let text: String
}

/// The result of a list-directed read.
public struct ListResult: Sendable, Equatable {
    public let values: [Value]
    /// For each value: true when a null item left it unset.
    public let defaulted: [Bool]
}
