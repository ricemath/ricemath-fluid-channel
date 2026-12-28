// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidChannel

public struct Section: Sendable, Equatable {
    public var width: Double
    public var bottomWidth: Double
    public var sideSlope: Double
    public var diameter: Double
    public var kind: Int32
    public init(width: Double = 0, bottomWidth: Double = 0, sideSlope: Double = 0, diameter: Double = 0, kind: Int32 = 0) {
        self.width = width
        self.bottomWidth = bottomWidth
        self.sideSlope = sideSlope
        self.diameter = diameter
        self.kind = kind
    }
    public static func rectangle(width: Double) -> Section {
        Section(width: width, kind: 0)
    }
    public static func trapezoid(bottomWidth: Double, sideSlope: Double) -> Section {
        Section(bottomWidth: bottomWidth, sideSlope: sideSlope, kind: 1)
    }
    public static func triangle(sideSlope: Double) -> Section {
        Section(sideSlope: sideSlope, kind: 2)
    }
    public static func circle(diameter: Double) -> Section {
        Section(diameter: diameter, kind: 3)
    }
    var c: rm_fluidchannel_section { rm_fluidchannel_section(width: width, bottom_width: bottomWidth, side_slope: sideSlope, diameter: diameter, kind: kind) }
}

public struct Reach: Sendable, Equatable {
    public var discharge: Double
    public var n: Double
    public var slope: Double
    public var k: Double
    public var g: Double
    public init(discharge: Double = 0, n: Double = 0, slope: Double = 0, k: Double = 0, g: Double = 0) {
        self.discharge = discharge
        self.n = n
        self.slope = slope
        self.k = k
        self.g = g
    }
    var c: rm_fluidchannel_reach { rm_fluidchannel_reach(discharge: discharge, n: n, slope: slope, k: k, g: g) }
}

public struct Culvert: Sendable, Equatable {
    public var diameter: Double
    public var span: Double
    public var rise: Double
    public var length: Double
    public var n: Double
    public var entranceLoss: Double
    public var barrel: Int32
    public init(diameter: Double = 0, span: Double = 0, rise: Double = 0, length: Double = 0, n: Double = 0, entranceLoss: Double = 0, barrel: Int32 = 0) {
        self.diameter = diameter
        self.span = span
        self.rise = rise
        self.length = length
        self.n = n
        self.entranceLoss = entranceLoss
        self.barrel = barrel
    }
    public static func circular(diameter: Double, length: Double, n: Double, entranceLoss: Double) -> Culvert {
        Culvert(diameter: diameter, length: length, n: n, entranceLoss: entranceLoss, barrel: 0)
    }
    public static func box(span: Double, rise: Double, length: Double, n: Double, entranceLoss: Double) -> Culvert {
        Culvert(span: span, rise: rise, length: length, n: n, entranceLoss: entranceLoss, barrel: 1)
    }
    var c: rm_fluidchannel_culvert { rm_fluidchannel_culvert(diameter: diameter, span: span, rise: rise, length: length, n: n, entrance_loss: entranceLoss, barrel: barrel) }
}

public struct SectionF32: Sendable, Equatable {
    public var width: Float
    public var bottomWidth: Float
    public var sideSlope: Float
    public var diameter: Float
    public var kind: Int32
    public init(width: Float = 0, bottomWidth: Float = 0, sideSlope: Float = 0, diameter: Float = 0, kind: Int32 = 0) {
        self.width = width
        self.bottomWidth = bottomWidth
        self.sideSlope = sideSlope
        self.diameter = diameter
        self.kind = kind
    }
    public static func rectangle(width: Float) -> SectionF32 {
        SectionF32(width: width, kind: 0)
    }
    public static func trapezoid(bottomWidth: Float, sideSlope: Float) -> SectionF32 {
        SectionF32(bottomWidth: bottomWidth, sideSlope: sideSlope, kind: 1)
    }
    public static func triangle(sideSlope: Float) -> SectionF32 {
        SectionF32(sideSlope: sideSlope, kind: 2)
    }
    public static func circle(diameter: Float) -> SectionF32 {
        SectionF32(diameter: diameter, kind: 3)
    }
    var c: rm_fluidchannel_section_f32 { rm_fluidchannel_section_f32(width: width, bottom_width: bottomWidth, side_slope: sideSlope, diameter: diameter, kind: kind) }
}

public struct ReachF32: Sendable, Equatable {
    public var discharge: Float
    public var n: Float
    public var slope: Float
    public var k: Float
    public var g: Float
    public init(discharge: Float = 0, n: Float = 0, slope: Float = 0, k: Float = 0, g: Float = 0) {
        self.discharge = discharge
        self.n = n
        self.slope = slope
        self.k = k
        self.g = g
    }
    var c: rm_fluidchannel_reach_f32 { rm_fluidchannel_reach_f32(discharge: discharge, n: n, slope: slope, k: k, g: g) }
}

public struct CulvertF32: Sendable, Equatable {
    public var diameter: Float
    public var span: Float
    public var rise: Float
    public var length: Float
    public var n: Float
    public var entranceLoss: Float
    public var barrel: Int32
    public init(diameter: Float = 0, span: Float = 0, rise: Float = 0, length: Float = 0, n: Float = 0, entranceLoss: Float = 0, barrel: Int32 = 0) {
        self.diameter = diameter
        self.span = span
        self.rise = rise
        self.length = length
        self.n = n
        self.entranceLoss = entranceLoss
        self.barrel = barrel
    }
    public static func circular(diameter: Float, length: Float, n: Float, entranceLoss: Float) -> CulvertF32 {
        CulvertF32(diameter: diameter, length: length, n: n, entranceLoss: entranceLoss, barrel: 0)
    }
    public static func box(span: Float, rise: Float, length: Float, n: Float, entranceLoss: Float) -> CulvertF32 {
        CulvertF32(span: span, rise: rise, length: length, n: n, entranceLoss: entranceLoss, barrel: 1)
    }
    var c: rm_fluidchannel_culvert_f32 { rm_fluidchannel_culvert_f32(diameter: diameter, span: span, rise: rise, length: length, n: n, entrance_loss: entranceLoss, barrel: barrel) }
}

public struct MeasuredSection: Sendable, Equatable {
    public var width: Measured
    public var bottomWidth: Measured
    public var sideSlope: Measured
    public var diameter: Measured
    public var kind: Int32
    public init(width: Measured = Measured(0), bottomWidth: Measured = Measured(0), sideSlope: Measured = Measured(0), diameter: Measured = Measured(0), kind: Int32 = 0) {
        self.width = width
        self.bottomWidth = bottomWidth
        self.sideSlope = sideSlope
        self.diameter = diameter
        self.kind = kind
    }
    public static func rectangle(width: Measured) -> MeasuredSection {
        MeasuredSection(width: width, kind: 0)
    }
    public static func trapezoid(bottomWidth: Measured, sideSlope: Measured) -> MeasuredSection {
        MeasuredSection(bottomWidth: bottomWidth, sideSlope: sideSlope, kind: 1)
    }
    public static func triangle(sideSlope: Measured) -> MeasuredSection {
        MeasuredSection(sideSlope: sideSlope, kind: 2)
    }
    public static func circle(diameter: Measured) -> MeasuredSection {
        MeasuredSection(diameter: diameter, kind: 3)
    }
    var c: rm_fluidchannel_section_u { rm_fluidchannel_section_u(width: width.c, bottom_width: bottomWidth.c, side_slope: sideSlope.c, diameter: diameter.c, kind: kind) }
}

public struct MeasuredReach: Sendable, Equatable {
    public var discharge: Measured
    public var n: Measured
    public var slope: Measured
    public var k: Measured
    public var g: Measured
    public init(discharge: Measured = Measured(0), n: Measured = Measured(0), slope: Measured = Measured(0), k: Measured = Measured(0), g: Measured = Measured(0)) {
        self.discharge = discharge
        self.n = n
        self.slope = slope
        self.k = k
        self.g = g
    }
    var c: rm_fluidchannel_reach_u { rm_fluidchannel_reach_u(discharge: discharge.c, n: n.c, slope: slope.c, k: k.c, g: g.c) }
}

public struct MeasuredCulvert: Sendable, Equatable {
    public var diameter: Measured
    public var span: Measured
    public var rise: Measured
    public var length: Measured
    public var n: Measured
    public var entranceLoss: Measured
    public var barrel: Int32
    public init(diameter: Measured = Measured(0), span: Measured = Measured(0), rise: Measured = Measured(0), length: Measured = Measured(0), n: Measured = Measured(0), entranceLoss: Measured = Measured(0), barrel: Int32 = 0) {
        self.diameter = diameter
        self.span = span
        self.rise = rise
        self.length = length
        self.n = n
        self.entranceLoss = entranceLoss
        self.barrel = barrel
    }
    public static func circular(diameter: Measured, length: Measured, n: Measured, entranceLoss: Measured) -> MeasuredCulvert {
        MeasuredCulvert(diameter: diameter, length: length, n: n, entranceLoss: entranceLoss, barrel: 0)
    }
    public static func box(span: Measured, rise: Measured, length: Measured, n: Measured, entranceLoss: Measured) -> MeasuredCulvert {
        MeasuredCulvert(span: span, rise: rise, length: length, n: n, entranceLoss: entranceLoss, barrel: 1)
    }
    var c: rm_fluidchannel_culvert_u { rm_fluidchannel_culvert_u(diameter: diameter.c, span: span.c, rise: rise.c, length: length.c, n: n.c, entrance_loss: entranceLoss.c, barrel: barrel) }
}

public struct MeasuredSectionF32: Sendable, Equatable {
    public var width: MeasuredF32
    public var bottomWidth: MeasuredF32
    public var sideSlope: MeasuredF32
    public var diameter: MeasuredF32
    public var kind: Int32
    public init(width: MeasuredF32 = MeasuredF32(0), bottomWidth: MeasuredF32 = MeasuredF32(0), sideSlope: MeasuredF32 = MeasuredF32(0), diameter: MeasuredF32 = MeasuredF32(0), kind: Int32 = 0) {
        self.width = width
        self.bottomWidth = bottomWidth
        self.sideSlope = sideSlope
        self.diameter = diameter
        self.kind = kind
    }
    public static func rectangle(width: MeasuredF32) -> MeasuredSectionF32 {
        MeasuredSectionF32(width: width, kind: 0)
    }
    public static func trapezoid(bottomWidth: MeasuredF32, sideSlope: MeasuredF32) -> MeasuredSectionF32 {
        MeasuredSectionF32(bottomWidth: bottomWidth, sideSlope: sideSlope, kind: 1)
    }
    public static func triangle(sideSlope: MeasuredF32) -> MeasuredSectionF32 {
        MeasuredSectionF32(sideSlope: sideSlope, kind: 2)
    }
    public static func circle(diameter: MeasuredF32) -> MeasuredSectionF32 {
        MeasuredSectionF32(diameter: diameter, kind: 3)
    }
    var c: rm_fluidchannel_section_f32_u { rm_fluidchannel_section_f32_u(width: width.c, bottom_width: bottomWidth.c, side_slope: sideSlope.c, diameter: diameter.c, kind: kind) }
}

public struct MeasuredReachF32: Sendable, Equatable {
    public var discharge: MeasuredF32
    public var n: MeasuredF32
    public var slope: MeasuredF32
    public var k: MeasuredF32
    public var g: MeasuredF32
    public init(discharge: MeasuredF32 = MeasuredF32(0), n: MeasuredF32 = MeasuredF32(0), slope: MeasuredF32 = MeasuredF32(0), k: MeasuredF32 = MeasuredF32(0), g: MeasuredF32 = MeasuredF32(0)) {
        self.discharge = discharge
        self.n = n
        self.slope = slope
        self.k = k
        self.g = g
    }
    var c: rm_fluidchannel_reach_f32_u { rm_fluidchannel_reach_f32_u(discharge: discharge.c, n: n.c, slope: slope.c, k: k.c, g: g.c) }
}

public struct MeasuredCulvertF32: Sendable, Equatable {
    public var diameter: MeasuredF32
    public var span: MeasuredF32
    public var rise: MeasuredF32
    public var length: MeasuredF32
    public var n: MeasuredF32
    public var entranceLoss: MeasuredF32
    public var barrel: Int32
    public init(diameter: MeasuredF32 = MeasuredF32(0), span: MeasuredF32 = MeasuredF32(0), rise: MeasuredF32 = MeasuredF32(0), length: MeasuredF32 = MeasuredF32(0), n: MeasuredF32 = MeasuredF32(0), entranceLoss: MeasuredF32 = MeasuredF32(0), barrel: Int32 = 0) {
        self.diameter = diameter
        self.span = span
        self.rise = rise
        self.length = length
        self.n = n
        self.entranceLoss = entranceLoss
        self.barrel = barrel
    }
    public static func circular(diameter: MeasuredF32, length: MeasuredF32, n: MeasuredF32, entranceLoss: MeasuredF32) -> MeasuredCulvertF32 {
        MeasuredCulvertF32(diameter: diameter, length: length, n: n, entranceLoss: entranceLoss, barrel: 0)
    }
    public static func box(span: MeasuredF32, rise: MeasuredF32, length: MeasuredF32, n: MeasuredF32, entranceLoss: MeasuredF32) -> MeasuredCulvertF32 {
        MeasuredCulvertF32(span: span, rise: rise, length: length, n: n, entranceLoss: entranceLoss, barrel: 1)
    }
    var c: rm_fluidchannel_culvert_f32_u { rm_fluidchannel_culvert_f32_u(diameter: diameter.c, span: span.c, rise: rise.c, length: length.c, n: n.c, entrance_loss: entranceLoss.c, barrel: barrel) }
}

public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note
    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = Note(code: c.note)
    }
}

public struct Propagated: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note
    public let gradient: [Double]
    init(value: Double, stdDev: Double, note: Note, gradient: [Double]) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }
}

public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

public struct MeasuredResultF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note
    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = Note(code: c.note)
    }
}

public struct PropagatedF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note
    public let gradient: [Float]
    init(value: Float, stdDev: Float, note: Note, gradient: [Float]) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }
}
