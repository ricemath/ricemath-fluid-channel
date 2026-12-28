import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    private func read(_ url: URL) throws -> String {
        try String(contentsOf: url, encoding: .utf8)
    }

    func testEveryCFunctionHasACallOrAReason() throws {
        let root = ReplayTests.root
        var names = Set<String>()
        let pattern = try NSRegularExpression(
            pattern: "^(?:int32_t|const char \\*)\\s*(rm_fluidchannel_\\w+)\\(", options: [.anchorsMatchLines])
        for header in [
            "ricemath_fluidchannel.h", "ricemath_fluidchannel_expansion.h",
            "ricemath_fluid_channel_uncertain.h",
        ] {
            let text = try read(root.appendingPathComponent("capi/include/\(header)"))
            for match in pattern.matches(in: text, range: NSRange(text.startIndex..., in: text)) {
                names.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")

        let sources = root.appendingPathComponent("swift/Sources/RiceMathFluidChannel")
        var code = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: sources.path)
        where file.hasSuffix(".swift") {
            code += try read(sources.appendingPathComponent(file))
        }
        let table = try read(root.appendingPathComponent("swift/not-in-this-package.tsv"))
        var reasons = [String: String]()
        for line in table.split(separator: "\n") where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "not-in-this-package.tsv: a line needs a function and a reason")
            if cells.count == 2 {
                reasons[cells[0]] = cells[1]
                XCTAssertTrue(names.contains(cells[0]), "\(cells[0]) is not a function of the C headers")
                XCTAssertFalse(code.contains(cells[0] + "("), "\(cells[0]) has a call and a reason")
            }
        }
        let missing = names.filter { !code.contains($0 + "(") && reasons[$0] == nil }.sorted()
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        print("CoverageTests: \(names.count - reasons.count) functions called, \(reasons.count) with a reason")
    }
}
