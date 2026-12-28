import Foundation
import XCTest

@testable import RiceMathFortranIo

/// Finds the root of the repository: the folder above this file that has tests/data/VERSION.
func repoRoot(_ file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file).deletingLastPathComponent()
    for _ in 0..<8 {
        if FileManager.default.fileExists(atPath: url.appendingPathComponent("tests/data/VERSION").path) {
            return url
        }
        url = url.deletingLastPathComponent()
    }
    XCTFail("the repository root was not found above \(file)")
    return url
}

/// Reads a text file; a missing file is a failure.
func readText(_ url: URL) -> String {
    do {
        return try String(contentsOf: url, encoding: .utf8)
    } catch {
        XCTFail("cannot read \(url.lastPathComponent): \(error)")
        return ""
    }
}

/// The lines of a file, as `Files.readAllLines` gives them: no empty last line.
func lines(_ name: String) -> [String] {
    var out = readText(repoRoot().appendingPathComponent("tests/data/\(name)")).components(separatedBy: "\n")
    if out.last == "" { out.removeLast() }
    return out
}

func bits8(_ hex: String) -> Double { Double(bitPattern: UInt64(hex, radix: 16) ?? 0) }
func bits4(_ hex: String) -> Float { Float(bitPattern: UInt32(hex, radix: 16) ?? 0) }

func parseHex(_ hex: String) -> [UInt8] {
    var out: [UInt8] = []
    var it = hex.makeIterator()
    while let a = it.next(), let b = it.next() {
        out.append(UInt8(String([a, b]), radix: 16) ?? 0)
    }
    return out
}

func blanks(_ code: String) -> Blanks { code == "Z" ? .zero : .null }

/// Counts the comparisons that ran, so that a test with no comparison fails.
final class Tally: @unchecked Sendable {
    private let lock = NSLock()
    private var n = 0
    func add(_ k: Int = 1) { lock.lock(); n += k; lock.unlock() }
    var count: Int { lock.lock(); defer { lock.unlock() }; return n }
}
