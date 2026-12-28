import RiceMathFluidChannel
import XCTest

final class MeasuredTests: XCTestCase {
    func testMeasuredValueEqualsPlainValue() throws {
        let plain = try manningDischarge(Section.trapezoid(bottomWidth: 2, sideSlope: 1.5),
            depth: 0.8, n: 0.03, slope: 0.001, k: 1)
        let measured = try manningDischarge(
            MeasuredSection.trapezoid(bottomWidth: Measured(2), sideSlope: Measured(1.5)),
            depth: Measured(0.8, stdDev: 0.04), n: Measured(0.03), slope: Measured(0.001), k: Measured(1))
        XCTAssertEqual(measured.value, plain, accuracy: 1e-12)
        XCTAssertGreaterThan(measured.stdDev, 0)
        XCTAssertEqual(measured.note.code, 0)
    }

    func testZeroDeviationGivesZero() throws {
        let r = try flowArea(MeasuredSection.rectangle(width: Measured(2)), depth: Measured(1))
        XCTAssertEqual(r.value, 2, accuracy: 1e-12)
        XCTAssertEqual(r.stdDev, 0, accuracy: 1e-15)
    }

    func testFloatMeasured() throws {
        let r = try flowArea(MeasuredSectionF32.rectangle(width: MeasuredF32(2)),
            depth: MeasuredF32(1, stdDev: 0.1))
        XCTAssertEqual(r.value, 2, accuracy: 1e-5)
        XCTAssertEqual(r.stdDev, 0.2, accuracy: 1e-4)
    }

    func testPropagateAgreesWithMeasuredAndGivesAGradient() throws {
        let section = Section.trapezoid(bottomWidth: 2, sideSlope: 1.5)
        let std = [0.02, 0.0, 0.04, 0.003, 0.0, 0.0]
        let p = try manningDischargePropagate(
            section, depth: 0.8, n: 0.03, slope: 0.001, k: 1, stdDev: std)
        let m = try manningDischarge(
            MeasuredSection.trapezoid(bottomWidth: Measured(2, stdDev: 0.02), sideSlope: Measured(1.5)),
            depth: Measured(0.8, stdDev: 0.04), n: Measured(0.03, stdDev: 0.003),
            slope: Measured(0.001), k: Measured(1))
        XCTAssertEqual(p.value, m.value, accuracy: 1e-12)
        XCTAssertEqual(p.stdDev, m.stdDev, accuracy: 1e-9)
        XCTAssertEqual(p.gradient.count, 6)
    }

    func testPropagateWithReachAndCorrelation() throws {
        let reach = Reach(discharge: 1, n: 0.013, slope: 0.0001, k: 1, g: 9.80665)
        let std = [Double](repeating: 0, count: 9)
        var corr = [Double](repeating: 0, count: 81)
        for i in 0..<9 { corr[i * 10] = 1 }
        let p = try standardStepDepthPropagate(
            Section.rectangle(width: 3), reach, depth: 0.6, dx: 10, stdDev: std, correlation: corr)
        let plain = try standardStepDepth(Section.rectangle(width: 3), reach, depth: 0.6, dx: 10)
        XCTAssertEqual(p.value, plain, accuracy: 1e-12)
        XCTAssertEqual(p.gradient.count, 9)
    }

    func testProfileClassAndStations() throws {
        let reach = Reach(discharge: 1, n: 0.013, slope: 0.0001, k: 1, g: 9.80665)
        let depths = try standardStepProfile(
            Section.rectangle(width: 3), reach, depth: 0.6, stations: [5, 10, 20])
        XCTAssertEqual(depths.count, 3)
        let c = try profileClass(Section.rectangle(width: 3), depth: 0.6, discharge: 1, n: 0.013,
            slope: 0.0001, k: 1, g: 9.80665)
        XCTAssertTrue([.m1, .m2, .m3].contains(c), "a mild slope gives an M profile")
    }
}
