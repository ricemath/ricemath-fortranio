import CRiceMathFortranIo

typealias Detail = rm_fortranio_detail
typealias CValue = rm_fortranio_value

private func string(from bytes: some Sequence<CChar>) -> String {
    var out: [UInt8] = []
    for c in bytes {
        if c == 0 { break }
        out.append(UInt8(bitPattern: c))
    }
    return String(decoding: out, as: UTF8.self)
}

private func makeError(_ status: Int32, _ detail: Detail) -> FortranioError {
    var d = detail
    let arg = withUnsafeBytes(of: &d.arg) { string(from: $0.bindMemory(to: CChar.self)) }
    let reason = withUnsafeBytes(of: &d.reason) { string(from: $0.bindMemory(to: CChar.self)) }
    return FortranioError(kind: FortranioErrorKind(status: status), arg: arg, position: d.position, reason: reason)
}

/// Runs one C call that fills a detail; throws when the status is not OK.
func run(_ body: (UnsafeMutablePointer<Detail>) -> Int32) throws {
    var detail = Detail()
    let status = withUnsafeMutablePointer(to: &detail) { body($0) }
    if status != RM_FORTRANIO_OK { throw makeError(status, detail) }
}

/// Runs a C call that writes into a caller buffer; grows the buffer once when it is too small.
func outBytes(
    _ body: (UnsafeMutablePointer<UInt8>, Int, UnsafeMutablePointer<Int>, UnsafeMutablePointer<Detail>) -> Int32
) throws -> [UInt8] {
    var cap = 512
    for _ in 0..<3 {
        var buffer = [UInt8](repeating: 0, count: cap + 1)
        var needed = 0
        var detail = Detail()
        let status = buffer.withUnsafeMutableBufferPointer { buf in
            withUnsafeMutablePointer(to: &needed) { n in
                withUnsafeMutablePointer(to: &detail) { d in body(buf.baseAddress!, cap, n, d) }
            }
        }
        if status == RM_FORTRANIO_OK { return Array(buffer.prefix(needed)) }
        if status == RM_FORTRANIO_LENGTH && needed > cap {
            cap = needed + 1
            continue
        }
        throw makeError(status, detail)
    }
    throw FortranioError(kind: .internal, arg: "out", position: 0, reason: "the buffer size did not settle")
}

/// Like `outBytes`, for a text that the library ends with a zero byte.
func outText(
    _ body: (UnsafeMutablePointer<CChar>, Int, UnsafeMutablePointer<Int>, UnsafeMutablePointer<Detail>) -> Int32
) throws -> String {
    var cap = 512
    for _ in 0..<3 {
        var buffer = [CChar](repeating: 0, count: cap + 1)
        var needed = 0
        var detail = Detail()
        let status = buffer.withUnsafeMutableBufferPointer { buf in
            withUnsafeMutablePointer(to: &needed) { n in
                withUnsafeMutablePointer(to: &detail) { d in body(buf.baseAddress!, cap, n, d) }
            }
        }
        if status == RM_FORTRANIO_OK { return string(from: buffer) }
        if status == RM_FORTRANIO_LENGTH && needed >= cap {
            cap = needed + 1
            continue
        }
        throw makeError(status, detail)
    }
    throw FortranioError(kind: .internal, arg: "out", position: 0, reason: "the buffer size did not settle")
}

/// Gives a pointer and a length for the UTF-8 bytes of a text.
func withText<T>(_ text: String, _ body: (UnsafePointer<CChar>, Int) -> T) -> T {
    let chars = Array(text.utf8CString)
    return chars.withUnsafeBufferPointer { body($0.baseAddress!, chars.count - 1) }
}

/// Gives a pointer and a length for bytes; an empty array gives a valid pointer and length 0.
func withData<T>(_ data: [UInt8], _ body: (UnsafePointer<UInt8>, Int) -> T) -> T {
    let bytes = data.isEmpty ? [0] : data
    return bytes.withUnsafeBufferPointer { body($0.baseAddress!, data.count) }
}

private func code(_ kind: ValueKind) -> Int32 {
    switch kind {
    case .int4: RM_FORTRANIO_KIND_INT4
    case .int8: RM_FORTRANIO_KIND_INT8
    case .real4: RM_FORTRANIO_KIND_REAL4
    case .real8: RM_FORTRANIO_KIND_REAL8
    case .complex4: RM_FORTRANIO_KIND_COMPLEX4
    case .complex8: RM_FORTRANIO_KIND_COMPLEX8
    case .logical: RM_FORTRANIO_KIND_LOGICAL
    case .text: RM_FORTRANIO_KIND_TEXT
    }
}

/// Makes the C values for a write and frees their text buffers after the body.
func withValues<T>(_ values: [Value], _ body: (UnsafePointer<CValue>, Int) -> T) -> T {
    var texts: [UnsafeMutablePointer<CChar>] = []
    defer { for t in texts { t.deallocate() } }
    var cvalues: [CValue] = []
    for v in values {
        var c = CValue(kind: 0, i: 0, re: 0, im: 0, text: nil, text_len: 0)
        switch v {
        case .int4(let x): c.kind = RM_FORTRANIO_KIND_INT4; c.i = Int64(x)
        case .int8(let x): c.kind = RM_FORTRANIO_KIND_INT8; c.i = x
        case .real4(let x): c.kind = RM_FORTRANIO_KIND_REAL4; c.re = Double(x)
        case .real8(let x): c.kind = RM_FORTRANIO_KIND_REAL8; c.re = x
        case .complex4(let r, let i): c.kind = RM_FORTRANIO_KIND_COMPLEX4; c.re = Double(r); c.im = Double(i)
        case .complex8(let r, let i): c.kind = RM_FORTRANIO_KIND_COMPLEX8; c.re = r; c.im = i
        case .logical(let b): c.kind = RM_FORTRANIO_KIND_LOGICAL; c.i = b ? 1 : 0
        case .text(let s):
            let bytes = Array(s.utf8)
            let p = UnsafeMutablePointer<CChar>.allocate(capacity: bytes.count + 1)
            for (k, b) in bytes.enumerated() { p[k] = CChar(bitPattern: b) }
            p[bytes.count] = 0
            texts.append(p)
            c.kind = RM_FORTRANIO_KIND_TEXT
            c.text = p
            c.text_len = bytes.count
        }
        cvalues.append(c)
    }
    if cvalues.isEmpty { cvalues.append(CValue(kind: 0, i: 0, re: 0, im: 0, text: nil, text_len: 0)) }
    return cvalues.withUnsafeBufferPointer { body($0.baseAddress!, values.count) }
}

/// Makes C values to read into, runs the body, and converts the values that the library set.
func readValues(
    _ kinds: [ValueKind],
    _ body: (UnsafeMutablePointer<CValue>, Int) throws -> [UInt8]?
) throws -> (values: [Value], extra: [UInt8]?) {
    var texts: [UnsafeMutablePointer<CChar>] = []
    defer { for t in texts { t.deallocate() } }
    var cvalues: [CValue] = []
    for k in kinds {
        var c = CValue(kind: code(k), i: 0, re: 0, im: 0, text: nil, text_len: 0)
        if case .text(let width) = k {
            let p = UnsafeMutablePointer<CChar>.allocate(capacity: width + 1)
            p.initialize(repeating: 0, count: width + 1)
            texts.append(p)
            c.text = p
            c.text_len = width
        }
        cvalues.append(c)
    }
    if cvalues.isEmpty { cvalues.append(CValue(kind: 0, i: 0, re: 0, im: 0, text: nil, text_len: 0)) }
    let extra = try cvalues.withUnsafeMutableBufferPointer { try body($0.baseAddress!, kinds.count) }
    var out: [Value] = []
    for (k, kind) in kinds.enumerated() {
        let c = cvalues[k]
        switch kind {
        case .int4: out.append(.int4(Int32(truncatingIfNeeded: c.i)))
        case .int8: out.append(.int8(c.i))
        case .real4: out.append(.real4(Float(c.re)))
        case .real8: out.append(.real8(c.re))
        case .complex4: out.append(.complex4(Float(c.re), Float(c.im)))
        case .complex8: out.append(.complex8(c.re, c.im))
        case .logical: out.append(.logical(c.i != 0))
        case .text(let width):
            let bytes = (0..<width).map { UInt8(bitPattern: c.text[$0]) }
            out.append(.text(String(decoding: bytes, as: UTF8.self)))
        }
    }
    return (out, extra)
}

func withOptions<T>(_ options: CompareOptions?, _ body: (UnsafePointer<rm_fortranio_compare_options>?) -> T) -> T {
    guard let o = options else { return body(nil) }
    var c = rm_fortranio_compare_options(
        abs_tol: o.absTol, rel_tol: o.relTol, printed_digits: o.printedDigits,
        nan_equal: o.nanEqual ? 1 : 0, exact_blanks: o.exactBlanks ? 1 : 0)
    return withUnsafePointer(to: &c) { body($0) }
}
