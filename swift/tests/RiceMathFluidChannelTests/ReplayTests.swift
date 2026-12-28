import Foundation
import RiceMathFluidChannel
import XCTest

/// The arguments of one row of the replay data files.
final class ReplayArguments {
    private let parts: [String]
    private let texts: [String]
    private let stepCount: Int
    private var cursor = 0
    private(set) var bad = false

    init(variant: String, texts: [String]) {
        let pieces = variant.split(separator: "@", omittingEmptySubsequences: false).map(String.init)
        parts = pieces[0].split(separator: "/").map(String.init)
        stepCount = pieces.count > 1 ? Int(pieces[1]) ?? 0 : 0
        self.texts = texts
    }

    private func number(_ text: String) -> Double {
        switch text {
        case "nan": return .nan
        case "inf": return .infinity
        case "-inf": return -.infinity
        default:
            guard let value = Double(text) else {
                bad = true
                return .nan
            }
            return value
        }
    }

    private func part(_ index: Int) -> Double {
        number(index < parts.count ? parts[index] : "-")
    }

    func d() -> Double {
        defer { cursor += 1 }
        return number(texts[cursor])
    }

    func f() -> Float { Float(d()) }
    func lead() -> Double { number(texts[0]) }
    func steps() -> UInt32 { UInt32(stepCount) }

    func section() -> Section {
        switch parts[0] {
        case "rect": return .rectangle(width: part(1))
        case "trap": return .trapezoid(bottomWidth: part(1), sideSlope: part(2))
        case "tri": return .triangle(sideSlope: part(1))
        case "circ": return .circle(diameter: part(1))
        default:
            bad = true
            return .rectangle(width: .nan)
        }
    }

    func sectionF() -> SectionF32 {
        let s = section()
        return SectionF32(
            width: Float(s.width), bottomWidth: Float(s.bottomWidth),
            sideSlope: Float(s.sideSlope), diameter: Float(s.diameter), kind: s.kind)
    }

    func reach() -> Reach {
        Reach(discharge: d(), n: d(), slope: d(), k: d(), g: d())
    }

    func reachF() -> ReachF32 {
        ReachF32(discharge: f(), n: f(), slope: f(), k: f(), g: f())
    }

    func culvert() -> Culvert {
        let length = number(texts[1]), n = number(texts[2]), loss = number(texts[3])
        cursor = 4
        if parts[0] == "box" {
            return .box(span: part(1), rise: part(2), length: length, n: n, entranceLoss: loss)
        }
        return .circular(diameter: part(1), length: length, n: n, entranceLoss: loss)
    }

    func culvertF() -> CulvertF32 {
        let c = culvert()
        return CulvertF32(
            diameter: Float(c.diameter), span: Float(c.span), rise: Float(c.rise),
            length: Float(c.length), n: Float(c.n), entranceLoss: Float(c.entranceLoss),
            barrel: c.barrel)
    }
}

final class ReplayTests: XCTestCase {
    static let root = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    private func replay(
        _ name: String, table: [String: @Sendable (ReplayArguments) throws -> Double],
        epsilon: Double
    ) throws -> (values: Int, errors: Int, seen: Set<String>) {
        let url = Self.root.appendingPathComponent("tests/fixtures/\(name)")
        let text = try String(contentsOf: url, encoding: .utf8)
        var values = 0, errors = 0, failures = 0
        var seen = Set<String>()
        for line in text.split(separator: "\n", omittingEmptySubsequences: false) {
            if line.isEmpty || line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let label = "\(name) \(c[0]) \(c[1]) \(c[2...9].joined(separator: ","))"
            guard let entry = table[c[0]] else {
                XCTFail("\(label): no Swift call in the replay table")
                failures += 1
                continue
            }
            seen.insert(c[0])
            let args = ReplayArguments(variant: c[1], texts: Array(c[2...9]))
            var result: Double?
            var failure: FluidChannelError?
            do { result = try entry(args) } catch let e as FluidChannelError { failure = e }
            if args.bad { XCTFail("\(label): the row cannot be read") }
            if c[10] != "-" {
                let want = c[10].split(separator: ":").map(String.init)
                let kind = failure.map { "\($0.kind)".lowercased() }
                if kind != want[0].lowercased() || (want.count > 1 && failure?.field != want[1]) {
                    failures += 1
                    if failures < 20 { XCTFail("\(label): expected error \(c[10]), got \(String(describing: failure))") }
                }
                errors += 1
            } else if c[11] != "-" {
                let got = result ?? .nan
                let expected = args.parseExpected(c[11])
                let tolerance = args.parseExpected(c[14]) * epsilon * args.parseExpected(c[13])
                if failure != nil || !(abs(got - expected) <= tolerance) {
                    failures += 1
                    if failures < 20 { XCTFail("\(label): got \(got) expected \(expected) tolerance \(tolerance) \(String(describing: failure))") }
                }
                values += 1
            }
        }
        return (values, errors, seen)
    }

    func testReplayOfTheJavaData() throws {
        let double = try replay("values.tsv", table: replayDouble, epsilon: Double.ulpOfOne)
        let float = try replay("values_f32.tsv", table: replayFloat, epsilon: Double(Float.ulpOfOne))
        XCTAssertGreaterThan(double.values + float.values, 1000)
        XCTAssertGreaterThan(double.errors + float.errors, 100)
        for name in replayDouble.keys.sorted() where !double.seen.contains(name) {
            print("no replay data: \(name): values.tsv has no row for it")
        }
        for name in replayFloat.keys.sorted() where !float.seen.contains(name) {
            print("no replay data: \(name) (Float): values_f32.tsv has no row for it")
        }
        print("ReplayTests: \(double.values) Double and \(float.values) Float values, "
            + "\(double.errors + float.errors) errors agree")
    }
}

extension ReplayArguments {
    func parseExpected(_ text: String) -> Double {
        ReplayArguments(variant: "x", texts: [text] + Array(repeating: "-", count: 8)).lead()
    }
}
