import CRiceMathFortranIo

/// Reads and writes the numbers and text of Fortran programs. Each function calls the C library.
public enum Fortranio {
    // MARK: Numbers

    /// Reads a real in list-directed form (`1.5D-3`, `1.5+3`, `inf`).
    public static func parseRealFree(_ text: String) throws -> Double {
        var out = 0.0
        try run { d in withText(text) { p, n in rm_fortranio_parse_real_free(p, n, &out, d) } }
        return out
    }

    /// Reads a real in list-directed form, rounded once to `Float`.
    public static func parseRealFree(_ text: String, as _: Float.Type) throws -> Float {
        var out: Float = 0
        try run { d in withText(text) { p, n in rm_fortranio_parse_real_free_f32(p, n, &out, d) } }
        return out
    }

    /// Reads an `Fw.d` field of width `w`; `scale` is the `P` factor.
    public static func parseRealField(
        _ text: String, w: Int, d places: Int, scale: Int32 = 0, blanks: Blanks = .null
    ) throws -> Double {
        var out = 0.0
        let z: Int32 = blanks == .zero ? 1 : 0
        try run { d in
            withText(text) { p, n in rm_fortranio_parse_real_field(p, n, w, places, scale, z, &out, d) }
        }
        return out
    }

    /// Reads an `Fw.d` field of width `w`, as `Float`.
    public static func parseRealField(
        _ text: String, w: Int, d places: Int, scale: Int32 = 0, blanks: Blanks = .null, as _: Float.Type
    ) throws -> Float {
        var out: Float = 0
        let z: Int32 = blanks == .zero ? 1 : 0
        try run { d in
            withText(text) { p, n in rm_fortranio_parse_real_field_f32(p, n, w, places, scale, z, &out, d) }
        }
        return out
    }

    /// Reads an `Iw` field.
    public static func parseIntField(_ text: String, w: Int, blanks: Blanks = .null) throws -> Int64 {
        var out: Int64 = 0
        let z: Int32 = blanks == .zero ? 1 : 0
        try run { d in withText(text) { p, n in rm_fortranio_parse_int_field(p, n, w, z, &out, d) } }
        return out
    }

    /// Reads a `Bw`, `Ow` or `Zw` field; `radix` is 2, 8 or 16.
    public static func parseRadixField(
        _ text: String, w: Int, radix: UInt32, blanks: Blanks = .null
    ) throws -> UInt64 {
        var out: UInt64 = 0
        let z: Int32 = blanks == .zero ? 1 : 0
        try run { d in withText(text) { p, n in rm_fortranio_parse_radix_field(p, n, w, radix, z, &out, d) } }
        return out
    }

    /// Reads an `Lw` field.
    public static func parseLogicalField(_ text: String, w: Int) throws -> Bool {
        var out: Int32 = 0
        try run { d in withText(text) { p, n in rm_fortranio_parse_logical_field(p, n, w, &out, d) } }
        return out != 0
    }

    /// Exact digits of `x` with `d` places after the point.
    public static func digitsFixed(_ x: Double, d places: Int) throws -> String {
        try outText { out, cap, needed, det in rm_fortranio_digits_fixed(x, places, out, cap, needed, det) }
    }

    /// `n` significant digits of `x` and the decimal exponent.
    public static func digitsExp(_ x: Double, n: Int) throws -> DigitsExp {
        var exponent: Int32 = 0
        let digits = try outText { out, cap, needed, det in
            withUnsafeMutablePointer(to: &exponent) { e in
                rm_fortranio_digits_exp(x, n, out, cap, needed, e, det)
            }
        }
        return DigitsExp(digits: digits, exponent: exponent)
    }

    // MARK: Text

    /// Replaces tabs by blanks to the next multiple of 8 columns.
    public static func expandTabs(_ text: String) throws -> String {
        try outText { out, cap, needed, det in
            withText(text) { p, n in rm_fortranio_expand_tabs(p, n, out, cap, needed, det) }
        }
    }

    /// Removes the blanks at the end, as Fortran `TRIM` does.
    public static func trim(_ text: String) throws -> String {
        try outText { out, cap, needed, det in
            withText(text) { p, n in rm_fortranio_trim(p, n, out, cap, needed, det) }
        }
    }

    // MARK: Lists

    /// Reads list-directed text into values of the given kinds.
    public static func listRead(_ text: String, decimalComma: Bool = false, expecting kinds: [ValueKind]) throws
        -> ListResult
    {
        var defaulted = [UInt8](repeating: 0, count: max(kinds.count, 1))
        let (values, _) = try readValues(kinds) { vals, n in
            try run { d in
                withText(text) { p, len in
                    defaulted.withUnsafeMutableBufferPointer { f in
                        rm_fortranio_list_read(p, len, decimalComma ? 1 : 0, vals, n, f.baseAddress, d)
                    }
                }
            }
            return nil
        }
        return ListResult(values: values, defaulted: defaulted.prefix(kinds.count).map { $0 != 0 })
    }

    /// Writes values in list-directed form, as gfortran does. `lineLength` 0 is the default.
    public static func listWrite(_ values: [Value], lineLength: Int = 0) throws -> String {
        try outText { out, cap, needed, det in
            withValues(values) { v, n in rm_fortranio_list_write(v, n, lineLength, out, cap, needed, det) }
        }
    }

    // MARK: Comparison

    /// Compares two texts by their numbers. `nil` options mean exact numbers.
    public static func compareText(_ a: String, _ b: String, options: CompareOptions? = nil) throws
        -> CompareReport
    {
        var equal: Int32 = 0
        let text = try outText { out, cap, needed, det in
            withText(a) { pa, na in
                withText(b) { pb, nb in
                    withOptions(options) { o in
                        rm_fortranio_compare_text(pa, na, pb, nb, o, out, cap, needed, &equal, det)
                    }
                }
            }
        }
        return CompareReport(equal: equal != 0, text: text)
    }

    /// Compares two column-major arrays of `Double`.
    public static func compareArrays(
        _ a: [Double], _ b: [Double], shape: [Int], options: CompareOptions? = nil
    ) throws -> CompareReport {
        var equal: Int32 = 0
        let text = try outText { out, cap, needed, det in
            a.withUnsafeBufferPointer { pa in
                b.withUnsafeBufferPointer { pb in
                    shape.withUnsafeBufferPointer { ps in
                        withOptions(options) { o in
                            rm_fortranio_compare_arrays(
                                pa.baseAddress, pb.baseAddress, a.count, ps.baseAddress, shape.count, o,
                                out, cap, needed, &equal, det)
                        }
                    }
                }
            }
        }
        return CompareReport(equal: equal != 0, text: text)
    }

    /// Compares two column-major arrays of `Float`.
    public static func compareArrays(
        _ a: [Float], _ b: [Float], shape: [Int], options: CompareOptions? = nil
    ) throws -> CompareReport {
        var equal: Int32 = 0
        let text = try outText { out, cap, needed, det in
            a.withUnsafeBufferPointer { pa in
                b.withUnsafeBufferPointer { pb in
                    shape.withUnsafeBufferPointer { ps in
                        withOptions(options) { o in
                            rm_fortranio_compare_arrays_f32(
                                pa.baseAddress, pb.baseAddress, a.count, ps.baseAddress, shape.count, o,
                                out, cap, needed, &equal, det)
                        }
                    }
                }
            }
        }
        return CompareReport(equal: equal != 0, text: text)
    }

    /// Replays recorded calls against their own recorded outputs.
    public static func replayReport(_ cases: [UInt8], absTol: Double, relTol: Double) throws -> CompareReport {
        var equal: Int32 = 0
        let text = try outText { out, cap, needed, det in
            withData(cases) { p, n in
                rm_fortranio_replay_report(p, n, absTol, relTol, out, cap, needed, &equal, det)
            }
        }
        return CompareReport(equal: equal != 0, text: text)
    }
}

/// A parsed FORMAT text. The C object is freed when the value goes away.
public final class Format {
    private let handle: OpaquePointer

    /// Parses a FORMAT text such as `(I5,F8.3)`.
    public init(_ text: String) throws {
        var out: OpaquePointer?
        try run { d in withText(text) { p, n in rm_fortranio_format_parse(p, n, &out, d) } }
        guard let h = out else {
            throw FortranioError(kind: .nullPointer, arg: "out", position: 0, reason: "no format handle")
        }
        handle = h
    }

    deinit { rm_fortranio_format_free(handle) }

    /// Reads values from records joined by newlines.
    public func read(_ records: String, expecting kinds: [ValueKind]) throws -> [Value] {
        let (values, _) = try readValues(kinds) { vals, n in
            try run { d in withText(records) { p, len in rm_fortranio_format_read(handle, p, len, vals, n, d) } }
            return nil
        }
        return values
    }

    /// Writes values; each record ends with a newline.
    public func write(_ values: [Value]) throws -> String {
        try outText { out, cap, needed, det in
            withValues(values) { v, n in rm_fortranio_format_write(handle, v, n, out, cap, needed, det) }
        }
    }
}

/// A reader of the records of an unformatted sequential file.
public final class RecordReader {
    private let handle: OpaquePointer

    /// Opens a reader on a copy of `data`. `marker` is 4 or 8.
    public init(_ data: [UInt8], marker: Int32, endian: Endian) throws {
        var out: OpaquePointer?
        try run { d in
            withData(data) { p, n in rm_fortranio_records_new(p, n, marker, endian == .big ? 1 : 0, &out, d) }
        }
        guard let h = out else {
            throw FortranioError(kind: .nullPointer, arg: "out", position: 0, reason: "no reader handle")
        }
        handle = h
    }

    deinit { rm_fortranio_records_free(handle) }

    /// Returns the next record, or `nil` at the end of the data.
    public func next() throws -> [UInt8]? {
        var cap = 256
        for _ in 0..<3 {
            var buffer = [UInt8](repeating: 0, count: cap)
            var needed = 0
            var has: Int32 = 0
            var detail = Detail()
            let status = buffer.withUnsafeMutableBufferPointer { b in
                rm_fortranio_records_next(handle, b.baseAddress, cap, &needed, &has, &detail)
            }
            if status == RM_FORTRANIO_OK { return has == 0 ? nil : Array(buffer.prefix(needed)) }
            if status == RM_FORTRANIO_LENGTH && needed > cap {
                cap = needed
                continue
            }
            try run { _ in status }
        }
        throw FortranioError(kind: .internal, arg: "out", position: 0, reason: "the buffer size did not settle")
    }
}

/// A writer of the records of an unformatted sequential file.
public final class RecordWriter {
    private let handle: OpaquePointer

    /// Opens a writer. `marker` is 4 or 8.
    public init(marker: Int32, endian: Endian) throws {
        var out: OpaquePointer?
        try run { d in rm_fortranio_writer_new(marker, endian == .big ? 1 : 0, &out, d) }
        guard let h = out else {
            throw FortranioError(kind: .nullPointer, arg: "out", position: 0, reason: "no writer handle")
        }
        handle = h
    }

    deinit { rm_fortranio_writer_free(handle) }

    /// Appends one record.
    public func write(_ data: [UInt8]) throws {
        try run { d in withData(data) { p, n in rm_fortranio_writer_write(handle, p, n, d) } }
    }

    /// Returns the bytes written so far.
    public func bytes() throws -> [UInt8] {
        try outBytes { out, cap, needed, det in rm_fortranio_writer_bytes(handle, out, cap, needed, det) }
    }
}
