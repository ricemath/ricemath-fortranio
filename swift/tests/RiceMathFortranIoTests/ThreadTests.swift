import Foundation
import XCTest

@testable import RiceMathFortranIo

/// Four threads call the library at the same time.
final class ThreadTests: XCTestCase {
    func testFourThreads() {
        let bad = Tally()
        let done = Tally()
        DispatchQueue.concurrentPerform(iterations: 4) { id in
            for k in 0..<500 {
                let want = Double(id * 1000 + k) + 0.5
                do {
                    if try Fortranio.parseRealFree("\(want)") != want { bad.add() }
                    let s = try Format("(F10.2)").write([.real8(want)])
                    if Double(s.trimmingCharacters(in: .whitespacesAndNewlines)) != want { bad.add() }
                } catch {
                    bad.add()
                }
            }
            done.add()
        }
        XCTAssertEqual(done.count, 4)
        XCTAssertEqual(bad.count, 0, "wrong results from threads")
    }
}
