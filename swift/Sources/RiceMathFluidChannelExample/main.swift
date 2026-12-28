import Foundation
import RiceMathFluidChannel

func round3(_ value: Double) -> Double { (value * 1000).rounded() / 1000 }

let channel = Section.trapezoid(bottomWidth: 2.0, sideSlope: 1.5)
do {
    let flow = try manningDischarge(channel, depth: 0.8, n: 0.03, slope: 0.001, k: 1.0)
    print("discharge: \(round3(flow))")
    let measured = try manningDischarge(
        MeasuredSection.trapezoid(bottomWidth: Measured(2.0, stdDev: 0.02), sideSlope: Measured(1.5)),
        depth: Measured(0.8, stdDev: 0.04), n: Measured(0.03, stdDev: 0.003),
        slope: Measured(0.001), k: Measured(1.0))
    print("measured: \(round3(measured.value)) +/- \(round3(measured.stdDev))")
    print("note: \(measured.note.text)")
    _ = try flowArea(channel, depth: -1.0)
} catch let error as FluidChannelError {
    print("error: \(error.kindName) at \(error.field)")
}
