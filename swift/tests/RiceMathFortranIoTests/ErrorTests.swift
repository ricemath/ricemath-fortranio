import XCTest

@testable import RiceMathFortranIo

/// Input that the C library rejects gives a Swift error; the process goes on.
final class ErrorTests: XCTestCase {
    func testBadRealGivesInvalidInput() {
        XCTAssertThrowsError(try Fortranio.parseRealFree("abc")) { error in
            let e = error as? FortranioError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.arg, "text")
            XCTAssertEqual(e?.position, 0)
            XCTAssertFalse(e?.reason.isEmpty ?? true)
        }
    }

    func testOverflow() {
        XCTAssertThrowsError(try Fortranio.parseIntField("99999999999999999999", w: 20)) { error in
            XCTAssertEqual((error as? FortranioError)?.kind, .overflow)
        }
    }

    func testBadMarker() {
        XCTAssertThrowsError(try RecordReader([1, 2, 3], marker: 5, endian: .little)) { error in
            XCTAssertNotEqual((error as? FortranioError)?.kind, .internal)
        }
    }

    func testBadFormat() {
        XCTAssertThrowsError(try Format("(I5")) { error in
            XCTAssertEqual((error as? FortranioError)?.kind, .invalidInput)
        }
    }

    func testProcessGoesOn() throws {
        XCTAssertThrowsError(try Fortranio.parseRealFree("abc"))
        XCTAssertEqual(try Fortranio.parseRealFree("2.5"), 2.5)
    }

    func testLongOutputGrowsBuffer() throws {
        let long = String(repeating: "x", count: 3000)
        XCTAssertEqual(try Fortranio.trim(long + "   "), long)
    }
}
