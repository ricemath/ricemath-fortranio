import Foundation
import XCTest

@testable import RiceMathFortranIo

/// Replays the gfortran data of tests/data, as the Java tests do, with the same tolerance: bit for bit.
final class ReplayTests: XCTestCase {
    private func real8(_ last: String, _ line: String, _ fn: () throws -> Double) {
        if last == "ERR" {
            XCTAssertThrowsError(try fn(), line)
        } else if last == "NAN" {
            XCTAssertTrue(((try? fn()) ?? 0).isNaN, line)
        } else {
            XCTAssertEqual((try? fn())?.bitPattern, UInt64(last, radix: 16), line)
        }
    }

    private func real4(_ last: String, _ line: String, _ fn: () throws -> Float) {
        if last == "ERR" {
            XCTAssertThrowsError(try fn(), line)
        } else if last == "NAN" {
            XCTAssertTrue(((try? fn()) ?? 0).isNaN, line)
        } else {
            XCTAssertEqual((try? fn())?.bitPattern, UInt32(last, radix: 16), line)
        }
    }

    private func scalar<T: Equatable>(_ last: String, _ line: String, _ want: T?, _ fn: () throws -> T) {
        if last == "ERR" {
            XCTAssertThrowsError(try fn(), line)
        } else {
            XCTAssertEqual(try? fn(), want, line)
        }
    }

    func testNumberReading() {
        var n = 0
        for line in lines("numread.out") where !line.isEmpty {
            n += 1
            let p = line.components(separatedBy: "|")
            let last = p[p.count - 1]
            switch p[0] {
            case "FREE": real8(last, line) { try Fortranio.parseRealFree(p[1]) }
            case "FREE4": real4(last, line) { try Fortranio.parseRealFree(p[1], as: Float.self) }
            case "FIELD":
                real8(last, line) {
                    try Fortranio.parseRealField(
                        p[5], w: Int(p[3])!, d: Int(p[4])!, scale: Int32(p[2])!, blanks: blanks(p[1]))
                }
            case "INT":
                scalar(last, line, Int64(last)) {
                    try Fortranio.parseIntField(p[3], w: Int(p[2])!, blanks: blanks(p[1]))
                }
            case "RADIX":
                scalar(last, line, UInt64(last, radix: 16)) {
                    try Fortranio.parseRadixField(p[3], w: Int(p[2])!, radix: UInt32(p[1])!)
                }
            case "LOGICAL":
                scalar(last, line, last == "T") { try Fortranio.parseLogicalField(p[2], w: Int(p[1])!) }
            case "FIXED":
                let want = p[3].hasSuffix(".") ? String(p[3].dropLast()) : p[3]
                XCTAssertEqual(try? Fortranio.digitsFixed(bits8(p[1]), d: Int(p[2])!), want, line)
            case "EXP":
                let me = p[3].components(separatedBy: "E")
                let got = try? Fortranio.digitsExp(bits8(p[1]), n: Int(p[2])!)
                XCTAssertEqual(got?.digits, me[0].replacingOccurrences(of: ".", with: ""), line)
                XCTAssertEqual(got?.exponent, Int32(me[1]), line)
            default: XCTFail("unexpected numread kind: \(line)")
            }
        }
        XCTAssertGreaterThan(n, 1000, "numread lines")
    }

    private func decode(_ item: String) -> Value {
        let c = item.firstIndex(of: ":")!
        let tag = String(item[..<c])
        let x = String(item[item.index(after: c)...])
        let parts = x.components(separatedBy: ":")
        switch tag {
        case "I4": return .int4(Int32(x)!)
        case "I8": return .int8(Int64(x)!)
        case "R4": return .real4(bits4(x))
        case "R8": return .real8(bits8(x))
        case "L": return .logical(x == "T")
        case "A": return .text(x)
        case "C4": return .complex4(bits4(parts[0]), bits4(parts[1]))
        case "C8": return .complex8(bits8(parts[0]), bits8(parts[1]))
        default: XCTFail("unknown tag \(tag)"); return .int4(0)
        }
    }

    private func spec(_ s: String) -> [Value] {
        s == "NONE" ? [] : s.components(separatedBy: ";").map(decode)
    }

    func testFormatWrite() throws {
        var fmt: [String] = [], spc: [String] = []
        var want: [[String]?] = []
        for line in lines("fmtwrite.out") where !line.isEmpty {
            let p = line.split(separator: "|", maxSplits: 3, omittingEmptySubsequences: false).map(String.init)
            let text = p.count > 3 ? p[3] : ""
            if p[2] == "ERR" {
                fmt.append(p[0]); spc.append(p[1]); want.append(nil)
            } else if p[2] == "1" {
                fmt.append(p[0]); spc.append(p[1]); want.append([text])
            } else {
                want[want.count - 1]?.append(text)
            }
        }
        XCTAssertGreaterThan(fmt.count, 1000, "fmtwrite cases")
        for k in 0..<fmt.count {
            let what = "\(fmt[k]) | \(spc[k])"
            if let w = want[k] {
                let f = try Format("(" + fmt[k] + ")")
                XCTAssertEqual(try f.write(spec(spc[k])), w.joined(separator: "\n") + "\n", what)
            } else {
                XCTAssertThrowsError(try Format("(" + fmt[k] + ")").write(spec(spc[k])), what)
            }
        }
    }

    func testListWrite() throws {
        var specs: [String] = []
        var want: [[String]] = []
        for line in lines("listout.out") {
            if line.hasPrefix("#") {
                specs.append(String(line.dropFirst())); want.append([])
            } else {
                want[want.count - 1].append(line)
            }
        }
        XCTAssertGreaterThan(specs.count, 100, "listout cases")
        for k in 0..<specs.count {
            XCTAssertEqual(try Fortranio.listWrite(spec(specs[k])), want[k].joined(separator: "\n") + "\n", specs[k])
        }
    }

    func testUnformatted() throws {
        let variants: [(String, Int32, Endian)] = [
            ("m4le", 4, .little), ("m8le", 8, .little), ("m4be", 4, .big), ("m8be", 8, .big),
        ]
        for (name, marker, endian) in variants {
            var table: [String: [UInt8]] = [:]
            for line in lines("unfmt_\(name).out") {
                let p = line.split(whereSeparator: { $0 == " " || $0 == "\t" }).map(String.init)
                if p.count < 2 { continue }
                let key = p[0] + " " + p[1]
                table[key, default: []] += p.count > 2 ? parseHex(p[2]) : []
            }
            let file = try XCTUnwrap(table["FILE SEQ"], name)
            var recs: [[UInt8]] = []
            let r = try RecordReader(file, marker: marker, endian: endian)
            while let rec = try r.next() { recs.append(rec) }
            XCTAssertEqual(recs.count, 6, "\(name) record count")
            for (k, rec) in recs.enumerated() {
                XCTAssertEqual(rec, table["DATA S\(k + 1)"], "\(name) record \(k + 1)")
            }
            let w = try RecordWriter(marker: marker, endian: endian)
            for rec in recs { try w.write(rec) }
            let again = try RecordReader(try w.bytes(), marker: marker, endian: endian)
            for (k, rec) in recs.enumerated() { XCTAssertEqual(try again.next(), rec, "\(name) rewrite \(k)") }
            XCTAssertNil(try again.next(), "\(name) rewrite end")
        }
    }

    func testCompareAndCapture() throws {
        let text = readText(repoRoot().appendingPathComponent("tests/data/compare.out"))
        XCTAssertTrue(try Fortranio.compareText(text, text, options: CompareOptions(nanEqual: true)).equal)
        XCTAssertFalse(try Fortranio.compareText(text, text, options: CompareOptions(nanEqual: false)).equal)
        var files: [String: [UInt8]] = [:]
        var cur: String?
        for ln in lines("capture.out") {
            if ln.hasPrefix("FILE ") {
                cur = ln.split(separator: " ").map(String.init)[1]
                files[cur!] = []
            } else if let c = cur, !ln.trimmingCharacters(in: .whitespaces).isEmpty {
                files[c, default: []] += parseHex(ln.trimmingCharacters(in: .whitespaces))
            }
        }
        XCTAssertNotNil(files["A"]); XCTAssertNotNil(files["B"])
        for (name, bytes) in files {
            let rep = try Fortranio.replayReport(bytes, absTol: 1e-12, relTol: 1e-12)
            XCTAssertTrue(rep.equal, "capture \(name): \(rep.text)")
        }
        let a = [1.0, 2.0, 3.0, 4.0], b = [1.0, 2.0, 3.0, 4.0 + 1e-3]
        XCTAssertFalse(try Fortranio.compareArrays(a, b, shape: [2, 2]).equal)
        XCTAssertTrue(try Fortranio.compareArrays(a, b, shape: [2, 2], options: CompareOptions(absTol: 1e-2)).equal)
        XCTAssertTrue(try Fortranio.compareArrays([Float(1), 2], [Float(1), 2], shape: [2]).equal)
    }

    func testListReadAndText() throws {
        let r = try Fortranio.listRead("1 2 3", expecting: [.real8, .real8, .real8])
        XCTAssertEqual(r.values[2], .real8(3.0))
        XCTAssertFalse(r.defaulted[0])
        let f = try Format("(F6.2/F5.0)")
        XCTAssertEqual(try f.read("1234\n12+3", expecting: [.real8, .real8]), [.real8(12.34), .real8(12000.0)])
        XCTAssertEqual(try Fortranio.trim("ab   "), "ab")
        XCTAssertEqual(try Fortranio.expandTabs("a\tb"), "a       b")
        let t = try Format("(A4)").read("abcd", expecting: [.text(width: 4)])
        XCTAssertEqual(t, [.text("abcd")])
    }

    /// Functions with no replay data in tests/data are named here; this is not a failure.
    func testNamesWhatHasNoReplayData() {
        print("NO REPLAY DATA: parseRealField (Float): tests/data has FIELD lines in Double only; "
            + "the Float form is tested with one example in this package")
        XCTAssertEqual(try? Fortranio.parseRealField("12345", w: 5, d: 2, as: Float.self), 123.45)
    }
}
