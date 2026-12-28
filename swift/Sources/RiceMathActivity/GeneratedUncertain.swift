// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Copyright (c) 2026 Kevin J. Rice
import CRiceMathActivity

/// Uncertain Margules ln gamma. Calls `rm_activity_margules_ln_gamma_u`.
public func margulesLnGamma(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out())
    let status = rm_activity_margules_ln_gamma_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain Margules ln gamma. Calls `rm_activity_margules_ln_gamma_propagate`.
public func margulesLnGammaPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Double)
    let outStdDev = arena.output(2, 0 as Double)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Double)
    let status = rm_activity_margules_ln_gamma_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain Margules ln gamma. Calls `rm_activity_margules_ln_gamma_f32_u`.
public func margulesLnGamma(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out_f32())
    let status = rm_activity_margules_ln_gamma_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain Margules ln gamma. Calls `rm_activity_margules_ln_gamma_f32_propagate`.
public func margulesLnGammaPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Float)
    let outStdDev = arena.output(2, 0 as Float)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Float)
    let status = rm_activity_margules_ln_gamma_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain Margules excess Gibbs energy. Calls `rm_activity_margules_gibbs_excess_u`.
public func margulesGibbsExcess(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_margules_gibbs_excess_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Margules excess Gibbs energy. Calls `rm_activity_margules_gibbs_excess_propagate`.
public func margulesGibbsExcessPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_margules_gibbs_excess_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Margules excess Gibbs energy. Calls `rm_activity_margules_gibbs_excess_f32_u`.
public func margulesGibbsExcess(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_margules_gibbs_excess_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Margules excess Gibbs energy. Calls `rm_activity_margules_gibbs_excess_f32_propagate`.
public func margulesGibbsExcessPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_margules_gibbs_excess_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Margules ln gamma derivative. Calls `rm_activity_margules_ln_gamma_dx_u`.
public func margulesLnGammaDx(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out())
    let status = rm_activity_margules_ln_gamma_dx_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain Margules ln gamma derivative. Calls `rm_activity_margules_ln_gamma_dx_propagate`.
public func margulesLnGammaDxPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Double)
    let outStdDev = arena.output(2, 0 as Double)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Double)
    let status = rm_activity_margules_ln_gamma_dx_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain Margules ln gamma derivative. Calls `rm_activity_margules_ln_gamma_dx_f32_u`.
public func margulesLnGammaDx(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out_f32())
    let status = rm_activity_margules_ln_gamma_dx_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain Margules ln gamma derivative. Calls `rm_activity_margules_ln_gamma_dx_f32_propagate`.
public func margulesLnGammaDxPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Float)
    let outStdDev = arena.output(2, 0 as Float)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Float)
    let status = rm_activity_margules_ln_gamma_dx_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain Margules stability. Calls `rm_activity_margules_stability_u`.
public func margulesStability(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_margules_stability_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Margules stability. Calls `rm_activity_margules_stability_propagate`.
public func margulesStabilityPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_margules_stability_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Margules stability. Calls `rm_activity_margules_stability_f32_u`.
public func margulesStability(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_margules_stability_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Margules stability. Calls `rm_activity_margules_stability_f32_propagate`.
public func margulesStabilityPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_margules_stability_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain van Laar ln gamma. Calls `rm_activity_van_laar_ln_gamma_u`.
public func vanLaarLnGamma(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out())
    let status = rm_activity_van_laar_ln_gamma_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain van Laar ln gamma. Calls `rm_activity_van_laar_ln_gamma_propagate`.
public func vanLaarLnGammaPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Double)
    let outStdDev = arena.output(2, 0 as Double)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Double)
    let status = rm_activity_van_laar_ln_gamma_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain van Laar ln gamma. Calls `rm_activity_van_laar_ln_gamma_f32_u`.
public func vanLaarLnGamma(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out_f32())
    let status = rm_activity_van_laar_ln_gamma_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain van Laar ln gamma. Calls `rm_activity_van_laar_ln_gamma_f32_propagate`.
public func vanLaarLnGammaPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Float)
    let outStdDev = arena.output(2, 0 as Float)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Float)
    let status = rm_activity_van_laar_ln_gamma_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain van Laar excess Gibbs energy. Calls `rm_activity_van_laar_gibbs_excess_u`.
public func vanLaarGibbsExcess(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_van_laar_gibbs_excess_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain van Laar excess Gibbs energy. Calls `rm_activity_van_laar_gibbs_excess_propagate`.
public func vanLaarGibbsExcessPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_van_laar_gibbs_excess_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain van Laar excess Gibbs energy. Calls `rm_activity_van_laar_gibbs_excess_f32_u`.
public func vanLaarGibbsExcess(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_van_laar_gibbs_excess_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain van Laar excess Gibbs energy. Calls `rm_activity_van_laar_gibbs_excess_f32_propagate`.
public func vanLaarGibbsExcessPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_van_laar_gibbs_excess_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain van Laar ln gamma derivative. Calls `rm_activity_van_laar_ln_gamma_dx_u`.
public func vanLaarLnGammaDx(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out())
    let status = rm_activity_van_laar_ln_gamma_dx_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain van Laar ln gamma derivative. Calls `rm_activity_van_laar_ln_gamma_dx_propagate`.
public func vanLaarLnGammaDxPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> [MeasuredResult<Double>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Double)
    let outStdDev = arena.output(2, 0 as Double)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Double)
    let status = rm_activity_van_laar_ln_gamma_dx_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Double>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain van Laar ln gamma derivative. Calls `rm_activity_van_laar_ln_gamma_dx_f32_u`.
public func vanLaarLnGammaDx(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, rm_measured_out_f32())
    let status = rm_activity_van_laar_ln_gamma_dx_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: []) }
}

/// Uncertain van Laar ln gamma derivative. Calls `rm_activity_van_laar_ln_gamma_dx_f32_propagate`.
public func vanLaarLnGammaDxPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> [MeasuredResult<Float>] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(2, 0 as Float)
    let outStdDev = arena.output(2, 0 as Float)
    let outNote = arena.output(2, 0 as Int32)
    let outGrad = arena.output(2 * n, 0 as Float)
    let status = rm_activity_van_laar_ln_gamma_dx_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return (0..<2).map { i in MeasuredResult<Float>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], gradient: array(outGrad + i * n, n)) }
}

/// Uncertain van Laar stability. Calls `rm_activity_van_laar_stability_u`.
public func vanLaarStability(_ a12: Measured<Double>, _ a21: Measured<Double>, _ x1: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_van_laar_stability_u(rm_measured(value: a12.value, std_dev: a12.stdDev), rm_measured(value: a21.value, std_dev: a21.stdDev), rm_measured(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain van Laar stability. Calls `rm_activity_van_laar_stability_propagate`.
public func vanLaarStabilityPropagate(_ value: [Double], _ stdDev: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_van_laar_stability_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain van Laar stability. Calls `rm_activity_van_laar_stability_f32_u`.
public func vanLaarStability(_ a12: Measured<Float>, _ a21: Measured<Float>, _ x1: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_van_laar_stability_f32_u(rm_measured_f32(value: a12.value, std_dev: a12.stdDev), rm_measured_f32(value: a21.value, std_dev: a21.stdDev), rm_measured_f32(value: x1.value, std_dev: x1.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain van Laar stability. Calls `rm_activity_van_laar_stability_f32_propagate`.
public func vanLaarStabilityPropagate(_ value: [Float], _ stdDev: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_van_laar_stability_f32_propagate(arena.input(value), arena.input(stdDev), flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Debye-Hueckel limiting law ln gamma. Calls `rm_activity_dhll_ln_gamma_u`.
public func dhllLnGamma(_ a: Measured<Double>, _ zPlus: Double, _ zMinus: Double, _ ionicStrength: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_dhll_ln_gamma_u(rm_measured(value: a.value, std_dev: a.stdDev), zPlus, zMinus, rm_measured(value: ionicStrength.value, std_dev: ionicStrength.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Debye-Hueckel limiting law ln gamma. Calls `rm_activity_dhll_ln_gamma_propagate`.
public func dhllLnGammaPropagate(_ value: [Double], _ stdDev: [Double], _ zPlus: Double, _ zMinus: Double, correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_dhll_ln_gamma_propagate(arena.input(value), arena.input(stdDev), zPlus, zMinus, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Debye-Hueckel limiting law ln gamma. Calls `rm_activity_dhll_ln_gamma_f32_u`.
public func dhllLnGamma(_ a: Measured<Float>, _ zPlus: Float, _ zMinus: Float, _ ionicStrength: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_dhll_ln_gamma_f32_u(rm_measured_f32(value: a.value, std_dev: a.stdDev), zPlus, zMinus, rm_measured_f32(value: ionicStrength.value, std_dev: ionicStrength.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Debye-Hueckel limiting law ln gamma. Calls `rm_activity_dhll_ln_gamma_f32_propagate`.
public func dhllLnGammaPropagate(_ value: [Float], _ stdDev: [Float], _ zPlus: Float, _ zMinus: Float, correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_dhll_ln_gamma_f32_propagate(arena.input(value), arena.input(stdDev), zPlus, zMinus, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Davies ln gamma. Calls `rm_activity_davies_ln_gamma_u`.
public func daviesLnGamma(_ a: Measured<Double>, _ zPlus: Double, _ zMinus: Double, _ ionicStrength: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_davies_ln_gamma_u(rm_measured(value: a.value, std_dev: a.stdDev), zPlus, zMinus, rm_measured(value: ionicStrength.value, std_dev: ionicStrength.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Davies ln gamma. Calls `rm_activity_davies_ln_gamma_propagate`.
public func daviesLnGammaPropagate(_ value: [Double], _ stdDev: [Double], _ zPlus: Double, _ zMinus: Double, correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_davies_ln_gamma_propagate(arena.input(value), arena.input(stdDev), zPlus, zMinus, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Davies ln gamma. Calls `rm_activity_davies_ln_gamma_f32_u`.
public func daviesLnGamma(_ a: Measured<Float>, _ zPlus: Float, _ zMinus: Float, _ ionicStrength: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_davies_ln_gamma_f32_u(rm_measured_f32(value: a.value, std_dev: a.stdDev), zPlus, zMinus, rm_measured_f32(value: ionicStrength.value, std_dev: ionicStrength.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Davies ln gamma. Calls `rm_activity_davies_ln_gamma_f32_propagate`.
public func daviesLnGammaPropagate(_ value: [Float], _ stdDev: [Float], _ zPlus: Float, _ zMinus: Float, correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_davies_ln_gamma_f32_propagate(arena.input(value), arena.input(stdDev), zPlus, zMinus, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain extended Debye-Hueckel ln gamma. Calls `rm_activity_edh_ln_gamma_u`.
public func edhLnGamma(_ a: Measured<Double>, _ ba: Measured<Double>, _ zPlus: Double, _ zMinus: Double, _ ionicStrength: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_edh_ln_gamma_u(rm_measured(value: a.value, std_dev: a.stdDev), rm_measured(value: ba.value, std_dev: ba.stdDev), zPlus, zMinus, rm_measured(value: ionicStrength.value, std_dev: ionicStrength.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain extended Debye-Hueckel ln gamma. Calls `rm_activity_edh_ln_gamma_propagate`.
public func edhLnGammaPropagate(_ value: [Double], _ stdDev: [Double], _ zPlus: Double, _ zMinus: Double, correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_edh_ln_gamma_propagate(arena.input(value), arena.input(stdDev), zPlus, zMinus, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain extended Debye-Hueckel ln gamma. Calls `rm_activity_edh_ln_gamma_f32_u`.
public func edhLnGamma(_ a: Measured<Float>, _ ba: Measured<Float>, _ zPlus: Float, _ zMinus: Float, _ ionicStrength: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_edh_ln_gamma_f32_u(rm_measured_f32(value: a.value, std_dev: a.stdDev), rm_measured_f32(value: ba.value, std_dev: ba.stdDev), zPlus, zMinus, rm_measured_f32(value: ionicStrength.value, std_dev: ionicStrength.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain extended Debye-Hueckel ln gamma. Calls `rm_activity_edh_ln_gamma_f32_propagate`.
public func edhLnGammaPropagate(_ value: [Float], _ stdDev: [Float], _ zPlus: Float, _ zMinus: Float, correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_edh_ln_gamma_f32_propagate(arena.input(value), arena.input(stdDev), zPlus, zMinus, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Pitzer mean ionic ln gamma. Calls `rm_activity_pitzer_ln_gamma_u`.
public func pitzerLnGamma(_ aPhi: Measured<Double>, _ beta0: Measured<Double>, _ beta1: Measured<Double>, _ cPhi: Measured<Double>, _ alpha: Measured<Double>, _ zM: Double, _ zX: Double, _ nuM: Double, _ nuX: Double, _ molality: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_pitzer_ln_gamma_u(rm_measured(value: aPhi.value, std_dev: aPhi.stdDev), rm_measured(value: beta0.value, std_dev: beta0.stdDev), rm_measured(value: beta1.value, std_dev: beta1.stdDev), rm_measured(value: cPhi.value, std_dev: cPhi.stdDev), rm_measured(value: alpha.value, std_dev: alpha.stdDev), zM, zX, nuM, nuX, rm_measured(value: molality.value, std_dev: molality.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Pitzer mean ionic ln gamma. Calls `rm_activity_pitzer_ln_gamma_propagate`.
public func pitzerLnGammaPropagate(_ value: [Double], _ stdDev: [Double], _ zM: Double, _ zX: Double, _ nuM: Double, _ nuX: Double, correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_pitzer_ln_gamma_propagate(arena.input(value), arena.input(stdDev), zM, zX, nuM, nuX, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Pitzer mean ionic ln gamma. Calls `rm_activity_pitzer_ln_gamma_f32_u`.
public func pitzerLnGamma(_ aPhi: Measured<Float>, _ beta0: Measured<Float>, _ beta1: Measured<Float>, _ cPhi: Measured<Float>, _ alpha: Measured<Float>, _ zM: Float, _ zX: Float, _ nuM: Float, _ nuX: Float, _ molality: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_pitzer_ln_gamma_f32_u(rm_measured_f32(value: aPhi.value, std_dev: aPhi.stdDev), rm_measured_f32(value: beta0.value, std_dev: beta0.stdDev), rm_measured_f32(value: beta1.value, std_dev: beta1.stdDev), rm_measured_f32(value: cPhi.value, std_dev: cPhi.stdDev), rm_measured_f32(value: alpha.value, std_dev: alpha.stdDev), zM, zX, nuM, nuX, rm_measured_f32(value: molality.value, std_dev: molality.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Pitzer mean ionic ln gamma. Calls `rm_activity_pitzer_ln_gamma_f32_propagate`.
public func pitzerLnGammaPropagate(_ value: [Float], _ stdDev: [Float], _ zM: Float, _ zX: Float, _ nuM: Float, _ nuX: Float, correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_pitzer_ln_gamma_f32_propagate(arena.input(value), arena.input(stdDev), zM, zX, nuM, nuX, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Pitzer osmotic coefficient. Calls `rm_activity_pitzer_osmotic_coefficient_u`.
public func pitzerOsmoticCoefficient(_ aPhi: Measured<Double>, _ beta0: Measured<Double>, _ beta1: Measured<Double>, _ cPhi: Measured<Double>, _ alpha: Measured<Double>, _ zM: Double, _ zX: Double, _ nuM: Double, _ nuX: Double, _ molality: Measured<Double>) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out())
    let status = rm_activity_pitzer_osmotic_coefficient_u(rm_measured(value: aPhi.value, std_dev: aPhi.stdDev), rm_measured(value: beta0.value, std_dev: beta0.stdDev), rm_measured(value: beta1.value, std_dev: beta1.stdDev), rm_measured(value: cPhi.value, std_dev: cPhi.stdDev), rm_measured(value: alpha.value, std_dev: alpha.stdDev), zM, zX, nuM, nuX, rm_measured(value: molality.value, std_dev: molality.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Pitzer osmotic coefficient. Calls `rm_activity_pitzer_osmotic_coefficient_propagate`.
public func pitzerOsmoticCoefficientPropagate(_ value: [Double], _ stdDev: [Double], _ zM: Double, _ zX: Double, _ nuM: Double, _ nuX: Double, correlation: [[Double]]? = nil) throws -> MeasuredResult<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Double)
    let outStdDev = arena.output(1, 0 as Double)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Double)
    let status = rm_activity_pitzer_osmotic_coefficient_propagate(arena.input(value), arena.input(stdDev), zM, zX, nuM, nuX, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Double>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}

/// Uncertain Pitzer osmotic coefficient. Calls `rm_activity_pitzer_osmotic_coefficient_f32_u`.
public func pitzerOsmoticCoefficient(_ aPhi: Measured<Float>, _ beta0: Measured<Float>, _ beta1: Measured<Float>, _ cPhi: Measured<Float>, _ alpha: Measured<Float>, _ zM: Float, _ zX: Float, _ nuM: Float, _ nuX: Float, _ molality: Measured<Float>) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, rm_measured_out_f32())
    let status = rm_activity_pitzer_osmotic_coefficient_f32_u(rm_measured_f32(value: aPhi.value, std_dev: aPhi.stdDev), rm_measured_f32(value: beta0.value, std_dev: beta0.stdDev), rm_measured_f32(value: beta1.value, std_dev: beta1.stdDev), rm_measured_f32(value: cPhi.value, std_dev: cPhi.stdDev), rm_measured_f32(value: alpha.value, std_dev: alpha.stdDev), zM, zX, nuM, nuX, rm_measured_f32(value: molality.value, std_dev: molality.stdDev), out, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: out[0].value, stdDev: out[0].std_dev, note: out[0].note, gradient: [])
}

/// Uncertain Pitzer osmotic coefficient. Calls `rm_activity_pitzer_osmotic_coefficient_f32_propagate`.
public func pitzerOsmoticCoefficientPropagate(_ value: [Float], _ stdDev: [Float], _ zM: Float, _ zX: Float, _ nuM: Float, _ nuX: Float, correlation: [[Float]]? = nil) throws -> MeasuredResult<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let n = value.count
    guard stdDev.count == n else {
        throw ActivityError(kind: .invalidInput, field: "std_dev",
                            reason: "std_dev needs one entry for each real input")
    }
    let flat = try flatten(correlation, n)
    let outValue = arena.output(1, 0 as Float)
    let outStdDev = arena.output(1, 0 as Float)
    let outNote = arena.output(1, 0 as Int32)
    let outGrad = arena.output(1 * n, 0 as Float)
    let status = rm_activity_pitzer_osmotic_coefficient_f32_propagate(arena.input(value), arena.input(stdDev), zM, zX, nuM, nuX, flat.isEmpty ? nil : arena.input(flat), outValue, outStdDev, outNote, outGrad, &detail)
    try check(status, detail)
    return MeasuredResult<Float>(value: outValue[0], stdDev: outStdDev[0], note: outNote[0], gradient: array(outGrad, n))
}
