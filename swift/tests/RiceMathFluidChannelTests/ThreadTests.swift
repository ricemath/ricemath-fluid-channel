import Dispatch
import Foundation
import RiceMathFluidChannel
import XCTest

final class Collected: @unchecked Sendable {
    private let lock = NSLock()
    private var values = [Double]()
    private var failures = 0

    func add(_ value: Double) { lock.lock(); values.append(value); lock.unlock() }
    func fail() { lock.lock(); failures += 1; lock.unlock() }
    var all: [Double] { lock.lock(); defer { lock.unlock() }; return values }
    var failed: Int { lock.lock(); defer { lock.unlock() }; return failures }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameValuesAndErrors() throws {
        let expected = try manningDischarge(
            Section.trapezoid(bottomWidth: 2, sideSlope: 1.5), depth: 0.8, n: 0.03, slope: 0.001, k: 1)
        let collected = Collected()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<2000 {
                do {
                    collected.add(try manningDischarge(
                        Section.trapezoid(bottomWidth: 2, sideSlope: 1.5), depth: 0.8, n: 0.03,
                        slope: 0.001, k: 1))
                    _ = try flowArea(Section.rectangle(width: 2), depth: -1)
                    collected.fail()
                } catch let error as FluidChannelError {
                    if error.field != "depth" { collected.fail() }
                } catch {
                    collected.fail()
                }
            }
        }
        XCTAssertEqual(collected.failed, 0)
        XCTAssertEqual(collected.all.count, 8000)
        XCTAssertTrue(collected.all.allSatisfy { $0 == expected })
    }
}
