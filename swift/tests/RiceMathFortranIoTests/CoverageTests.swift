import Foundation
import XCTest

@testable import RiceMathFortranIo

/// Every function of the C headers has a call in the wrapper, or a reason in swift/not-in-this-package.tsv,
/// and a line on swift/README.md.
final class CoverageTests: XCTestCase {
    private func names(in header: String) -> [String] {
        let re = try! NSRegularExpression(pattern: "(?m)^(?:int32_t|void) rm_fortranio_(\\w+)\\(")
        let ns = header as NSString
        return re.matches(in: header, range: NSRange(location: 0, length: ns.length)).map {
            ns.substring(with: $0.range(at: 1))
        }
    }

    func testEveryFunctionIsCalledOrExcused() throws {
        let root = repoRoot()
        let headerPath = ProcessInfo.processInfo.environment["RICEMATH_FORTRANIO_HEADER"]
            ?? root.appendingPathComponent("capi/include/ricemath_fortranio.h").path
        let functions = names(in: readText(URL(fileURLWithPath: headerPath)))
        XCTAssertFalse(functions.isEmpty, "no function was found in the header \(headerPath)")

        let sources = root.appendingPathComponent("swift/Sources/RiceMathFortranIo")
        let files = try FileManager.default.contentsOfDirectory(atPath: sources.path).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no Swift source was found")
        let code = files.map { readText(sources.appendingPathComponent($0)) }.joined(separator: "\n")

        var excused: [String: String] = [:]
        for (n, line) in readText(root.appendingPathComponent("swift/not-in-this-package.tsv"))
            .components(separatedBy: "\n").enumerated() where n > 0 && !line.isEmpty
        {
            let cols = line.components(separatedBy: "\t")
            XCTAssertEqual(cols.count, 2, "swift/not-in-this-package.tsv line \(n + 1) needs function, tab, reason")
            if cols.count == 2 { excused[cols[0]] = cols[1] }
        }
        let page = readText(root.appendingPathComponent("swift/README.md"))
        for f in functions {
            let called = code.contains("rm_fortranio_\(f)(")
            let reason = excused["rm_fortranio_\(f)"] ?? excused[f]
            XCTAssertTrue(called || reason != nil, "no Swift call and no reason for rm_fortranio_\(f)")
            XCTAssertTrue(
                page.contains("`rm_fortranio_\(f)`"), "swift/README.md has no line for rm_fortranio_\(f)")
            if !called, let r = reason { XCTAssertFalse(r.isEmpty, "empty reason for rm_fortranio_\(f)") }
        }
        print("COVERAGE: \(functions.count) functions in the header checked")
    }
}
