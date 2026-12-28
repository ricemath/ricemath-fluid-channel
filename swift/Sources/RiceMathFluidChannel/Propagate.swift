// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidChannel

/// Call rm_fluidchannel_flow_area_propagate.
public func flowAreaPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_flow_area_propagate(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_flow_area_propagate_f32.
public func flowAreaPropagate(_ section: SectionF32, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_flow_area_propagate_f32(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_wetted_perimeter_propagate.
public func wettedPerimeterPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_wetted_perimeter_propagate(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_wetted_perimeter_propagate_f32.
public func wettedPerimeterPropagate(_ section: SectionF32, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_wetted_perimeter_propagate_f32(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_top_width_propagate.
public func topWidthPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_top_width_propagate(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_top_width_propagate_f32.
public func topWidthPropagate(_ section: SectionF32, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_top_width_propagate_f32(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_hydraulic_radius_propagate.
public func hydraulicRadiusPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_hydraulic_radius_propagate(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_hydraulic_radius_propagate_f32.
public func hydraulicRadiusPropagate(_ section: SectionF32, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_hydraulic_radius_propagate_f32(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_centroid_depth_propagate.
public func centroidDepthPropagate(_ section: Section, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_centroid_depth_propagate(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_centroid_depth_propagate_f32.
public func centroidDepthPropagate(_ section: SectionF32, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 3, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 9, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 3)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_centroid_depth_propagate_f32(&c_section, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_specific_energy_propagate.
public func specificEnergyPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_energy_propagate(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_specific_energy_propagate_f32.
public func specificEnergyPropagate(_ section: SectionF32, depth: Float, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_energy_propagate_f32(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_specific_force_propagate.
public func specificForcePropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_force_propagate(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_specific_force_propagate_f32.
public func specificForcePropagate(_ section: SectionF32, depth: Float, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_specific_force_propagate_f32(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_sequent_depth_propagate.
public func sequentDepthPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_sequent_depth_propagate(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_sequent_depth_propagate_f32.
public func sequentDepthPropagate(_ section: SectionF32, depth: Float, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_sequent_depth_propagate_f32(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_froude_number_propagate.
public func froudeNumberPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_froude_number_propagate(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_froude_number_propagate_f32.
public func froudeNumberPropagate(_ section: SectionF32, depth: Float, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_froude_number_propagate_f32(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_energy_discharge_propagate.
public func energyDischargePropagate(_ section: Section, depth: Double, energy: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_energy_discharge_propagate(&c_section, depth, energy, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_energy_discharge_propagate_f32.
public func energyDischargePropagate(_ section: SectionF32, depth: Float, energy: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_energy_discharge_propagate_f32(&c_section, depth, energy, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_alternate_depth_propagate.
public func alternateDepthPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_alternate_depth_propagate(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_alternate_depth_propagate_f32.
public func alternateDepthPropagate(_ section: SectionF32, depth: Float, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_alternate_depth_propagate_f32(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_jump_head_loss_propagate.
public func jumpHeadLossPropagate(_ section: Section, depth: Double, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_jump_head_loss_propagate(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_jump_head_loss_propagate_f32.
public func jumpHeadLossPropagate(_ section: SectionF32, depth: Float, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_jump_head_loss_propagate_f32(&c_section, depth, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_critical_depth_propagate.
public func criticalDepthPropagate(_ section: Section, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_depth_propagate(&c_section, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_critical_depth_propagate_f32.
public func criticalDepthPropagate(_ section: SectionF32, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_depth_propagate_f32(&c_section, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_minimum_specific_energy_propagate.
public func minimumSpecificEnergyPropagate(_ section: Section, discharge: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_minimum_specific_energy_propagate(&c_section, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_minimum_specific_energy_propagate_f32.
public func minimumSpecificEnergyPropagate(_ section: SectionF32, discharge: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_minimum_specific_energy_propagate_f32(&c_section, discharge, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_max_discharge_at_energy_propagate.
public func maxDischargeAtEnergyPropagate(_ section: Section, energy: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_max_discharge_at_energy_propagate(&c_section, energy, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_max_discharge_at_energy_propagate_f32.
public func maxDischargeAtEnergyPropagate(_ section: SectionF32, energy: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_max_discharge_at_energy_propagate_f32(&c_section, energy, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_manning_discharge_propagate.
public func manningDischargePropagate(_ section: Section, depth: Double, n: Double, slope: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_discharge_propagate(&c_section, depth, n, slope, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_manning_discharge_propagate_f32.
public func manningDischargePropagate(_ section: SectionF32, depth: Float, n: Float, slope: Float, k: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_discharge_propagate_f32(&c_section, depth, n, slope, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_chezy_discharge_propagate.
public func chezyDischargePropagate(_ section: Section, depth: Double, c: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_discharge_propagate(&c_section, depth, c, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_chezy_discharge_propagate_f32.
public func chezyDischargePropagate(_ section: SectionF32, depth: Float, c: Float, slope: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_discharge_propagate_f32(&c_section, depth, c, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_critical_slope_propagate.
public func criticalSlopePropagate(_ section: Section, discharge: Double, n: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_slope_propagate(&c_section, discharge, n, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_critical_slope_propagate_f32.
public func criticalSlopePropagate(_ section: SectionF32, discharge: Float, n: Float, k: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_slope_propagate_f32(&c_section, discharge, n, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_manning_roughness_propagate.
public func manningRoughnessPropagate(_ section: Section, depth: Double, discharge: Double, slope: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_roughness_propagate(&c_section, depth, discharge, slope, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_manning_roughness_propagate_f32.
public func manningRoughnessPropagate(_ section: SectionF32, depth: Float, discharge: Float, slope: Float, k: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_manning_roughness_propagate_f32(&c_section, depth, discharge, slope, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_chezy_coefficient_propagate.
public func chezyCoefficientPropagate(_ section: Section, depth: Double, discharge: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_coefficient_propagate(&c_section, depth, discharge, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_chezy_coefficient_propagate_f32.
public func chezyCoefficientPropagate(_ section: SectionF32, depth: Float, discharge: Float, slope: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_coefficient_propagate_f32(&c_section, depth, discharge, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_mean_boundary_shear_stress_propagate.
public func meanBoundaryShearStressPropagate(_ section: Section, depth: Double, slope: Double, density: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_mean_boundary_shear_stress_propagate(&c_section, depth, slope, density, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_mean_boundary_shear_stress_propagate_f32.
public func meanBoundaryShearStressPropagate(_ section: SectionF32, depth: Float, slope: Float, density: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_mean_boundary_shear_stress_propagate_f32(&c_section, depth, slope, density, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_friction_slope_propagate.
public func frictionSlopePropagate(_ section: Section, depth: Double, discharge: Double, n: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_friction_slope_propagate(&c_section, depth, discharge, n, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_friction_slope_propagate_f32.
public func frictionSlopePropagate(_ section: SectionF32, depth: Float, discharge: Float, n: Float, k: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_friction_slope_propagate_f32(&c_section, depth, discharge, n, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_gvf_slope_propagate.
public func gvfSlopePropagate(_ section: Section, depth: Double, discharge: Double, n: Double, slope: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 8, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 64, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 8)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_gvf_slope_propagate(&c_section, depth, discharge, n, slope, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_gvf_slope_propagate_f32.
public func gvfSlopePropagate(_ section: SectionF32, depth: Float, discharge: Float, n: Float, slope: Float, k: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 8, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 64, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 8)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_gvf_slope_propagate_f32(&c_section, depth, discharge, n, slope, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_normal_depth_propagate.
public func normalDepthPropagate(_ section: Section, discharge: Double, n: Double, slope: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_normal_depth_propagate(&c_section, discharge, n, slope, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_normal_depth_propagate_f32.
public func normalDepthPropagate(_ section: SectionF32, discharge: Float, n: Float, slope: Float, k: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_normal_depth_propagate_f32(&c_section, discharge, n, slope, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_chezy_normal_depth_propagate.
public func chezyNormalDepthPropagate(_ section: Section, discharge: Double, c: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_normal_depth_propagate(&c_section, discharge, c, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_chezy_normal_depth_propagate_f32.
public func chezyNormalDepthPropagate(_ section: SectionF32, discharge: Float, c: Float, slope: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var c_section = section.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_chezy_normal_depth_propagate_f32(&c_section, discharge, c, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_standard_step_depth_propagate.
public func standardStepDepthPropagate(_ section: Section, _ reach: Reach, depth: Double, dx: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 9, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 81, field: "corr")
    }
    var c_section = section.c
    var c_reach = reach.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 9)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_depth_propagate(&c_section, &c_reach, depth, dx, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_standard_step_depth_propagate_f32.
public func standardStepDepthPropagate(_ section: SectionF32, _ reach: ReachF32, depth: Float, dx: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 9, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 81, field: "corr")
    }
    var c_section = section.c
    var c_reach = reach.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 9)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_standard_step_depth_propagate_f32(&c_section, &c_reach, depth, dx, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_full_flow_loss_propagate.
public func culvertFullFlowLossPropagate(_ culvert: Culvert, discharge: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 8, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 64, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 8)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_loss_propagate(&c_culvert, discharge, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_full_flow_loss_propagate_f32.
public func culvertFullFlowLossPropagate(_ culvert: CulvertF32, discharge: Float, k: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 8, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 64, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 8)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_loss_propagate_f32(&c_culvert, discharge, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_full_flow_discharge_propagate.
public func culvertFullFlowDischargePropagate(_ culvert: Culvert, loss: Double, k: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 8, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 64, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 8)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_discharge_propagate(&c_culvert, loss, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_full_flow_discharge_propagate_f32.
public func culvertFullFlowDischargePropagate(_ culvert: CulvertF32, loss: Float, k: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 8, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 64, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 8)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_full_flow_discharge_propagate_f32(&c_culvert, loss, k, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_outlet_control_headwater_propagate.
public func culvertOutletControlHeadwaterPropagate(_ culvert: Culvert, discharge: Double, k: Double, g: Double, outletDepth: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 10, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 100, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 10)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_headwater_propagate(&c_culvert, discharge, k, g, outletDepth, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_outlet_control_headwater_propagate_f32.
public func culvertOutletControlHeadwaterPropagate(_ culvert: CulvertF32, discharge: Float, k: Float, g: Float, outletDepth: Float, slope: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 10, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 100, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 10)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_headwater_propagate_f32(&c_culvert, discharge, k, g, outletDepth, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_outlet_control_discharge_propagate.
public func culvertOutletControlDischargePropagate(_ culvert: Culvert, headwater: Double, k: Double, g: Double, outletDepth: Double, slope: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 10, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 100, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 10)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_discharge_propagate(&c_culvert, headwater, k, g, outletDepth, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_culvert_outlet_control_discharge_propagate_f32.
public func culvertOutletControlDischargePropagate(_ culvert: CulvertF32, headwater: Float, k: Float, g: Float, outletDepth: Float, slope: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 10, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 100, field: "corr")
    }
    var c_culvert = culvert.c
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 10)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_culvert_outlet_control_discharge_propagate_f32(&c_culvert, headwater, k, g, outletDepth, slope, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_rectangular_weir_discharge_propagate.
public func rectangularWeirDischargePropagate(width: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_discharge_propagate(width, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_rectangular_weir_discharge_propagate_f32.
public func rectangularWeirDischargePropagate(width: Float, head: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_discharge_propagate_f32(width, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_v_notch_weir_discharge_propagate.
public func vNotchWeirDischargePropagate(angle: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_discharge_propagate(angle, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_v_notch_weir_discharge_propagate_f32.
public func vNotchWeirDischargePropagate(angle: Float, head: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_discharge_propagate_f32(angle, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_broad_crested_weir_discharge_propagate.
public func broadCrestedWeirDischargePropagate(width: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_broad_crested_weir_discharge_propagate(width, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_broad_crested_weir_discharge_propagate_f32.
public func broadCrestedWeirDischargePropagate(width: Float, head: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_broad_crested_weir_discharge_propagate_f32(width, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_rectangular_weir_head_propagate.
public func rectangularWeirHeadPropagate(width: Double, discharge: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_head_propagate(width, discharge, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_rectangular_weir_head_propagate_f32.
public func rectangularWeirHeadPropagate(width: Float, discharge: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_rectangular_weir_head_propagate_f32(width, discharge, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_trapezoidal_weir_discharge_propagate.
public func trapezoidalWeirDischargePropagate(width: Double, sideSlope: Double, head: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_discharge_propagate(width, sideSlope, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_trapezoidal_weir_discharge_propagate_f32.
public func trapezoidalWeirDischargePropagate(width: Float, sideSlope: Float, head: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_discharge_propagate_f32(width, sideSlope, head, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_trapezoidal_weir_head_propagate.
public func trapezoidalWeirHeadPropagate(width: Double, sideSlope: Double, discharge: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_head_propagate(width, sideSlope, discharge, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_trapezoidal_weir_head_propagate_f32.
public func trapezoidalWeirHeadPropagate(width: Float, sideSlope: Float, discharge: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_trapezoidal_weir_head_propagate_f32(width, sideSlope, discharge, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_v_notch_weir_head_propagate.
public func vNotchWeirHeadPropagate(angle: Double, discharge: Double, cd: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_head_propagate(angle, discharge, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_v_notch_weir_head_propagate_f32.
public func vNotchWeirHeadPropagate(angle: Float, discharge: Float, cd: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 4, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 16, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 4)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_v_notch_weir_head_propagate_f32(angle, discharge, cd, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_area_propagate.
public func parabolaAreaPropagate(c: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_area_propagate(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_area_propagate_f32.
public func parabolaAreaPropagate(c: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_area_propagate_f32(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_wetted_perimeter_propagate.
public func parabolaWettedPerimeterPropagate(c: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_wetted_perimeter_propagate(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_wetted_perimeter_propagate_f32.
public func parabolaWettedPerimeterPropagate(c: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_wetted_perimeter_propagate_f32(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_top_width_propagate.
public func parabolaTopWidthPropagate(c: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_top_width_propagate(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_top_width_propagate_f32.
public func parabolaTopWidthPropagate(c: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_top_width_propagate_f32(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_hydraulic_radius_propagate.
public func parabolaHydraulicRadiusPropagate(c: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_hydraulic_radius_propagate(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_parabola_hydraulic_radius_propagate_f32.
public func parabolaHydraulicRadiusPropagate(c: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 2, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 4, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 2)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_parabola_hydraulic_radius_propagate_f32(c, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_flow_area_propagate.
public func compoundFlowAreaPropagate(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_flow_area_propagate(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_flow_area_propagate_f32.
public func compoundFlowAreaPropagate(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_flow_area_propagate_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_wetted_perimeter_propagate.
public func compoundWettedPerimeterPropagate(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_wetted_perimeter_propagate(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_wetted_perimeter_propagate_f32.
public func compoundWettedPerimeterPropagate(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_wetted_perimeter_propagate_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_top_width_propagate.
public func compoundTopWidthPropagate(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_top_width_propagate(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_top_width_propagate_f32.
public func compoundTopWidthPropagate(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_top_width_propagate_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_hydraulic_radius_propagate.
public func compoundHydraulicRadiusPropagate(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_hydraulic_radius_propagate(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_hydraulic_radius_propagate_f32.
public func compoundHydraulicRadiusPropagate(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_hydraulic_radius_propagate_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_conveyance_dcm_propagate.
public func compoundConveyanceDcmPropagate(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, nMain: Double, nPlain: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 9, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 81, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 9)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_dcm_propagate(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_conveyance_dcm_propagate_f32.
public func compoundConveyanceDcmPropagate(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, nMain: Float, nPlain: Float, k: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 9, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 81, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 9)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_dcm_propagate_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_conveyance_scm_propagate.
public func compoundConveyanceScmPropagate(bottomWidth: Double, sideSlope: Double, bankHeight: Double, leftWidth: Double, rightWidth: Double, depth: Double, nMain: Double, nPlain: Double, k: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 9, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 81, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 9)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_scm_propagate(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_compound_conveyance_scm_propagate_f32.
public func compoundConveyanceScmPropagate(bottomWidth: Float, sideSlope: Float, bankHeight: Float, leftWidth: Float, rightWidth: Float, depth: Float, nMain: Float, nPlain: Float, k: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 9, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 81, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 9)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_compound_conveyance_scm_propagate_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_shields_parameter_propagate.
public func shieldsParameterPropagate(shearStress: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_shields_parameter_propagate(shearStress, sedimentDensity, waterDensity, grainDiameter, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_shields_parameter_propagate_f32.
public func shieldsParameterPropagate(shearStress: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_shields_parameter_propagate_f32(shearStress, sedimentDensity, waterDensity, grainDiameter, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_critical_shear_stress_propagate.
public func criticalShearStressPropagate(criticalShields: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_shear_stress_propagate(criticalShields, sedimentDensity, waterDensity, grainDiameter, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_critical_shear_stress_propagate_f32.
public func criticalShearStressPropagate(criticalShields: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 5, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 25, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 5)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_critical_shear_stress_propagate_f32(criticalShields, sedimentDensity, waterDensity, grainDiameter, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_bedload_mpm_propagate.
public func bedloadMpmPropagate(shearStress: Double, criticalShields: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_mpm_propagate(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_bedload_mpm_propagate_f32.
public func bedloadMpmPropagate(shearStress: Float, criticalShields: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 6, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 36, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 6)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_mpm_propagate_f32(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_bedload_eb_propagate.
public func bedloadEbPropagate(shearStress: Double, criticalShields: Double, sedimentDensity: Double, waterDensity: Double, grainDiameter: Double, g: Double, viscosity: Double, stdDev: [Double], correlation: [Double]? = nil) throws -> Propagated {
    try requireCount(stdDev.count, expected: 7, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 49, field: "corr")
    }
    var outValue: Double = 0
    var outStdDev: Double = 0
    var outNote: Int32 = 0
    var outGrad = [Double](repeating: 0, count: 7)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_eb_propagate(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return Propagated(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}

/// Call rm_fluidchannel_bedload_eb_propagate_f32.
public func bedloadEbPropagate(shearStress: Float, criticalShields: Float, sedimentDensity: Float, waterDensity: Float, grainDiameter: Float, g: Float, viscosity: Float, stdDev: [Float], correlation: [Float]? = nil) throws -> PropagatedF32 {
    try requireCount(stdDev.count, expected: 7, field: "std_dev")
    if let matrix = correlation {
        try requireCount(matrix.count, expected: 49, field: "corr")
    }
    var outValue: Float = 0
    var outStdDev: Float = 0
    var outNote: Int32 = 0
    var outGrad = [Float](repeating: 0, count: 7)
    var detail = rm_fluidchannel_error_detail()
    let code = rm_fluidchannel_bedload_eb_propagate_f32(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity, stdDev, correlation, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    try check(code, detail)
    return PropagatedF32(value: outValue, stdDev: outStdDev, note: Note(code: outNote), gradient: outGrad)
}
