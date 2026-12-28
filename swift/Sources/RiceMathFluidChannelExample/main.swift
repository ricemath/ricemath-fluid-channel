import RiceMathFluidChannel

let channel = Section.trapezoid(bottomWidth: 2.0, sideSlope: 1.5)
do {
    let flow = try manningDischarge(channel, depth: 0.8, n: 0.03, slope: 0.001, k: 1.0)
    print("discharge: \((flow * 1000).rounded() / 1000)")
    let measured = try manningDischarge(
        MeasuredSection(bottomWidth: Measured(2.0, stdDev: 0.02), sideSlope: Measured(1.5), kind: 1),
        depth: Measured(0.8, stdDev: 0.04), n: Measured(0.03, stdDev: 0.003),
        slope: Measured(0.001), k: Measured(1.0))
    print("note: \(measured.note.text)")
    _ = try flowArea(channel, depth: -1.0)
} catch let error as FluidChannelError {
    print("error: \(error.kindName) at \(error.field)")
}
