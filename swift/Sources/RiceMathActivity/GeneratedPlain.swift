// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Copyright (c) 2026 Kevin J. Rice
import CRiceMathActivity

/// Margules activity logarithms (no unit). Calls `rm_activity_margules_ln_gamma`.
public func margulesLnGamma(_ a12: Double, _ a21: Double, _ x1: Double) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Double)
    let status = rm_activity_margules_ln_gamma(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Margules activity logarithms (no unit). Calls `rm_activity_margules_ln_gamma_f32`.
public func margulesLnGamma(_ a12: Float, _ a21: Float, _ x1: Float) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Float)
    let status = rm_activity_margules_ln_gamma_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Margules excess Gibbs energy gE/(R t) (no unit). Calls `rm_activity_margules_gibbs_excess`.
public func margulesGibbsExcess(_ a12: Double, _ a21: Double, _ x1: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_margules_gibbs_excess(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Margules excess Gibbs energy gE/(R t) (no unit). Calls `rm_activity_margules_gibbs_excess_f32`.
public func margulesGibbsExcess(_ a12: Float, _ a21: Float, _ x1: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_margules_gibbs_excess_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Van Laar activity logarithms (no unit). Calls `rm_activity_van_laar_ln_gamma`.
public func vanLaarLnGamma(_ a12: Double, _ a21: Double, _ x1: Double) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Double)
    let status = rm_activity_van_laar_ln_gamma(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Van Laar activity logarithms (no unit). Calls `rm_activity_van_laar_ln_gamma_f32`.
public func vanLaarLnGamma(_ a12: Float, _ a21: Float, _ x1: Float) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Float)
    let status = rm_activity_van_laar_ln_gamma_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Van Laar excess Gibbs energy gE/(R t) (no unit). Calls `rm_activity_van_laar_gibbs_excess`.
public func vanLaarGibbsExcess(_ a12: Double, _ a21: Double, _ x1: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_van_laar_gibbs_excess(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Van Laar excess Gibbs energy gE/(R t) (no unit). Calls `rm_activity_van_laar_gibbs_excess_f32`.
public func vanLaarGibbsExcess(_ a12: Float, _ a21: Float, _ x1: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_van_laar_gibbs_excess_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Wilson activity logarithms (no unit), t in K. Calls `rm_activity_wilson_ln_gamma`.
public func wilsonLnGamma(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_wilson_ln_gamma(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Wilson activity logarithms (no unit), t in K. Calls `rm_activity_wilson_ln_gamma_f32`.
public func wilsonLnGamma(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_wilson_ln_gamma_f32(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Wilson excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_wilson_gibbs_excess`.
public func wilsonGibbsExcess(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_wilson_gibbs_excess(arena.model(lambda), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Wilson excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_wilson_gibbs_excess_f32`.
public func wilsonGibbsExcess(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_wilson_gibbs_excess_f32(arena.model(lambda), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// NRTL activity logarithms (no unit), t in K. Calls `rm_activity_nrtl_ln_gamma`.
public func nrtlLnGamma(_ model: Nrtl<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_nrtl_ln_gamma(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// NRTL activity logarithms (no unit), t in K. Calls `rm_activity_nrtl_ln_gamma_f32`.
public func nrtlLnGamma(_ model: Nrtl<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_nrtl_ln_gamma_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// NRTL excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_nrtl_gibbs_excess`.
public func nrtlGibbsExcess(_ model: Nrtl<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_nrtl_gibbs_excess(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// NRTL excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_nrtl_gibbs_excess_f32`.
public func nrtlGibbsExcess(_ model: Nrtl<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_nrtl_gibbs_excess_f32(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIQUAC activity logarithms (no unit), t in K. Calls `rm_activity_uniquac_ln_gamma`.
public func uniquacLnGamma(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_uniquac_ln_gamma(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIQUAC activity logarithms (no unit), t in K. Calls `rm_activity_uniquac_ln_gamma_f32`.
public func uniquacLnGamma(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_uniquac_ln_gamma_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIQUAC excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_uniquac_gibbs_excess`.
public func uniquacGibbsExcess(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_uniquac_gibbs_excess(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIQUAC excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_uniquac_gibbs_excess_f32`.
public func uniquacGibbsExcess(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_uniquac_gibbs_excess_f32(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Regular solution activity logarithms (no unit), t in K. Calls `rm_activity_regular_ln_gamma`.
public func regularLnGamma(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_regular_ln_gamma(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution activity logarithms (no unit), t in K. Calls `rm_activity_regular_ln_gamma_f32`.
public func regularLnGamma(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_regular_ln_gamma_f32(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_regular_gibbs_excess`.
public func regularGibbsExcess(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_regular_gibbs_excess(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Regular solution excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_regular_gibbs_excess_f32`.
public func regularGibbsExcess(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_regular_gibbs_excess_f32(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Regular solution with Flory-Huggins activity logarithms (no unit), t in K. Calls `rm_activity_regular_flory_huggins_ln_gamma`.
public func regularFloryHugginsLnGamma(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_regular_flory_huggins_ln_gamma(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution with Flory-Huggins activity logarithms (no unit), t in K. Calls `rm_activity_regular_flory_huggins_ln_gamma_f32`.
public func regularFloryHugginsLnGamma(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_regular_flory_huggins_ln_gamma_f32(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution with Flory-Huggins excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_regular_flory_huggins_gibbs_excess`.
public func regularFloryHugginsGibbsExcess(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_regular_flory_huggins_gibbs_excess(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Regular solution with Flory-Huggins excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_regular_flory_huggins_gibbs_excess_f32`.
public func regularFloryHugginsGibbsExcess(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_regular_flory_huggins_gibbs_excess_f32(arena.model(model), t, arena.input(x), x.count, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIFAC activity logarithms (no unit), t in K. Calls `rm_activity_unifac_ln_gamma`.
public func unifacLnGamma(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_unifac_ln_gamma(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIFAC activity logarithms (no unit), t in K. Calls `rm_activity_unifac_ln_gamma_f32`.
public func unifacLnGamma(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_unifac_ln_gamma_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIFAC excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_unifac_gibbs_excess`.
public func unifacGibbsExcess(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_unifac_gibbs_excess(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIFAC excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_unifac_gibbs_excess_f32`.
public func unifacGibbsExcess(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_unifac_gibbs_excess_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Dortmund UNIFAC activity logarithms (no unit), t in K. Calls `rm_activity_unifac_dortmund_ln_gamma`.
public func unifacDortmundLnGamma(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_unifac_dortmund_ln_gamma(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Dortmund UNIFAC activity logarithms (no unit), t in K. Calls `rm_activity_unifac_dortmund_ln_gamma_f32`.
public func unifacDortmundLnGamma(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_unifac_dortmund_ln_gamma_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Dortmund UNIFAC excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_unifac_dortmund_gibbs_excess`.
public func unifacDortmundGibbsExcess(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_unifac_dortmund_gibbs_excess(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Dortmund UNIFAC excess Gibbs energy gE/(R t) (no unit), t in K. Calls `rm_activity_unifac_dortmund_gibbs_excess_f32`.
public func unifacDortmundGibbsExcess(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_unifac_dortmund_gibbs_excess_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// unifac work len Calls `rm_activity_unifac_work_len`.
public func unifacWorkLen(_ n: Int, _ g: Int) throws -> Int {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Int)
    let status = rm_activity_unifac_work_len(n, g, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_margules_ln_gamma_dx`.
public func margulesLnGammaDx(_ a12: Double, _ a21: Double, _ x1: Double) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Double)
    let status = rm_activity_margules_ln_gamma_dx(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_margules_ln_gamma_dx_f32`.
public func margulesLnGammaDx(_ a12: Float, _ a21: Float, _ x1: Float) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Float)
    let status = rm_activity_margules_ln_gamma_dx_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_margules_stability`.
public func margulesStability(_ a12: Double, _ a21: Double, _ x1: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_margules_stability(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_margules_stability_f32`.
public func margulesStability(_ a12: Float, _ a21: Float, _ x1: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_margules_stability_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_van_laar_ln_gamma_dx`.
public func vanLaarLnGammaDx(_ a12: Double, _ a21: Double, _ x1: Double) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Double)
    let status = rm_activity_van_laar_ln_gamma_dx(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_van_laar_ln_gamma_dx_f32`.
public func vanLaarLnGammaDx(_ a12: Float, _ a21: Float, _ x1: Float) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(2, 0 as Float)
    let status = rm_activity_van_laar_ln_gamma_dx_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return array(out, 2)
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_van_laar_stability`.
public func vanLaarStability(_ a12: Double, _ a21: Double, _ x1: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_van_laar_stability(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Binary composition derivative or stability (dimensionless). Calls `rm_activity_van_laar_stability_f32`.
public func vanLaarStability(_ a12: Float, _ a21: Float, _ x1: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_van_laar_stability_f32(a12, a21, x1, out, &detail)
    try check(status, detail)
    return out[0]
}

/// NRTL composition derivatives (no unit), t in K. Calls `rm_activity_nrtl_ln_gamma_dn`.
public func nrtlLnGammaDn(_ model: Nrtl<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_nrtl_ln_gamma_dn(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// NRTL composition derivatives (no unit), t in K. Calls `rm_activity_nrtl_ln_gamma_dn_f32`.
public func nrtlLnGammaDn(_ model: Nrtl<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_nrtl_ln_gamma_dn_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution composition derivatives (no unit), t in K. Calls `rm_activity_regular_ln_gamma_dn`.
public func regularLnGammaDn(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_regular_ln_gamma_dn(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution composition derivatives (no unit), t in K. Calls `rm_activity_regular_ln_gamma_dn_f32`.
public func regularLnGammaDn(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_regular_ln_gamma_dn_f32(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution composition derivatives (no unit), t in K. Calls `rm_activity_regular_flory_huggins_ln_gamma_dn`.
public func regularFloryHugginsLnGammaDn(_ model: Regular<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_regular_flory_huggins_ln_gamma_dn(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Regular solution composition derivatives (no unit), t in K. Calls `rm_activity_regular_flory_huggins_ln_gamma_dn_f32`.
public func regularFloryHugginsLnGammaDn(_ model: Regular<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_regular_flory_huggins_ln_gamma_dn_f32(arena.model(model), t, arena.input(x), x.count, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIQUAC composition derivatives (no unit), t in K. Calls `rm_activity_uniquac_ln_gamma_dn`.
public func uniquacLnGammaDn(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_uniquac_ln_gamma_dn(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIQUAC composition derivatives (no unit), t in K. Calls `rm_activity_uniquac_ln_gamma_dn_f32`.
public func uniquacLnGammaDn(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_uniquac_ln_gamma_dn_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Bubble pressure and vapor fractions, in the caller pressure unit. Calls `rm_activity_bubble_pressure`.
public func bubblePressure(_ psat: [Double], _ x: [Double], _ lnGamma: @escaping ([Double]) -> [Double]) throws -> Pressure<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let yLength = psat.count
    let y = arena.output(yLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = withCallback(lnGamma) { callback in rm_activity_bubble_pressure(arena.input(psat), psat.count, arena.input(x), x.count, callback, y, yLength, out, &detail) }
    try check(status, detail)
    return Pressure(pressure: out[0], fractions: array(y, yLength))
}

/// Bubble pressure and vapor fractions, in the caller pressure unit. Calls `rm_activity_bubble_pressure_f32`.
public func bubblePressure(_ psat: [Float], _ x: [Float], _ lnGamma: @escaping ([Float]) -> [Float]) throws -> Pressure<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let yLength = psat.count
    let y = arena.output(yLength, 0 as Float)
    let out = arena.output(1, 0 as Float)
    let status = withCallback(lnGamma) { callback in rm_activity_bubble_pressure_f32(arena.input(psat), psat.count, arena.input(x), x.count, callback, y, yLength, out, &detail) }
    try check(status, detail)
    return Pressure(pressure: out[0], fractions: array(y, yLength))
}

/// Dew pressure and liquid fractions, in the caller pressure unit. Calls `rm_activity_dew_pressure`.
public func dewPressure(_ psat: [Double], _ y: [Double], _ lnGamma: @escaping ([Double]) -> [Double]) throws -> Pressure<Double> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * psat.count + 4
    let work = arena.output(workLength, 0 as Double)
    let xLength = psat.count
    let x = arena.output(xLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = withCallback(lnGamma) { callback in rm_activity_dew_pressure(arena.input(psat), psat.count, arena.input(y), y.count, callback, work, workLength, x, xLength, out, &detail) }
    try check(status, detail)
    return Pressure(pressure: out[0], fractions: array(x, xLength))
}

/// Dew pressure and liquid fractions, in the caller pressure unit. Calls `rm_activity_dew_pressure_f32`.
public func dewPressure(_ psat: [Float], _ y: [Float], _ lnGamma: @escaping ([Float]) -> [Float]) throws -> Pressure<Float> {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * psat.count + 4
    let work = arena.output(workLength, 0 as Float)
    let xLength = psat.count
    let x = arena.output(xLength, 0 as Float)
    let out = arena.output(1, 0 as Float)
    let status = withCallback(lnGamma) { callback in rm_activity_dew_pressure_f32(arena.input(psat), psat.count, arena.input(y), y.count, callback, work, workLength, x, xLength, out, &detail) }
    try check(status, detail)
    return Pressure(pressure: out[0], fractions: array(x, xLength))
}

/// Debye-Hueckel limiting-law ln gamma (no unit). Calls `rm_activity_dhll_ln_gamma`.
public func dhllLnGamma(_ a: Double, _ zPlus: Double, _ zMinus: Double, _ ionicStrength: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_dhll_ln_gamma(a, zPlus, zMinus, ionicStrength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Debye-Hueckel limiting-law ln gamma (no unit). Calls `rm_activity_dhll_ln_gamma_f32`.
public func dhllLnGamma(_ a: Float, _ zPlus: Float, _ zMinus: Float, _ ionicStrength: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_dhll_ln_gamma_f32(a, zPlus, zMinus, ionicStrength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Extended Debye-Hueckel ln gamma (no unit). Calls `rm_activity_edh_ln_gamma`.
public func edhLnGamma(_ a: Double, _ ba: Double, _ zPlus: Double, _ zMinus: Double, _ ionicStrength: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_edh_ln_gamma(a, ba, zPlus, zMinus, ionicStrength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Extended Debye-Hueckel ln gamma (no unit). Calls `rm_activity_edh_ln_gamma_f32`.
public func edhLnGamma(_ a: Float, _ ba: Float, _ zPlus: Float, _ zMinus: Float, _ ionicStrength: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_edh_ln_gamma_f32(a, ba, zPlus, zMinus, ionicStrength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Davies ln gamma (no unit). Calls `rm_activity_davies_ln_gamma`.
public func daviesLnGamma(_ a: Double, _ zPlus: Double, _ zMinus: Double, _ ionicStrength: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_davies_ln_gamma(a, zPlus, zMinus, ionicStrength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Davies ln gamma (no unit). Calls `rm_activity_davies_ln_gamma_f32`.
public func daviesLnGamma(_ a: Float, _ zPlus: Float, _ zMinus: Float, _ ionicStrength: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_davies_ln_gamma_f32(a, zPlus, zMinus, ionicStrength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Pitzer mean ionic ln gamma of one salt (no unit). Calls `rm_activity_pitzer_ln_gamma`.
public func pitzerLnGamma(_ aPhi: Double, _ beta0: Double, _ beta1: Double, _ cPhi: Double, _ alpha: Double, _ zM: Double, _ zX: Double, _ nuM: Double, _ nuX: Double, _ molality: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_pitzer_ln_gamma(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Pitzer mean ionic ln gamma of one salt (no unit). Calls `rm_activity_pitzer_ln_gamma_f32`.
public func pitzerLnGamma(_ aPhi: Float, _ beta0: Float, _ beta1: Float, _ cPhi: Float, _ alpha: Float, _ zM: Float, _ zX: Float, _ nuM: Float, _ nuX: Float, _ molality: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_pitzer_ln_gamma_f32(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Pitzer osmotic coefficient of one salt (no unit). Calls `rm_activity_pitzer_osmotic_coefficient`.
public func pitzerOsmoticCoefficient(_ aPhi: Double, _ beta0: Double, _ beta1: Double, _ cPhi: Double, _ alpha: Double, _ zM: Double, _ zX: Double, _ nuM: Double, _ nuX: Double, _ molality: Double) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_pitzer_osmotic_coefficient(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Pitzer osmotic coefficient of one salt (no unit). Calls `rm_activity_pitzer_osmotic_coefficient_f32`.
public func pitzerOsmoticCoefficient(_ aPhi: Float, _ beta0: Float, _ beta1: Float, _ cPhi: Float, _ alpha: Float, _ zM: Float, _ zX: Float, _ nuM: Float, _ nuX: Float, _ molality: Float) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_pitzer_osmotic_coefficient_f32(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Temperature derivatives (1/K), t in K. Calls `rm_activity_wilson_ln_gamma_dt`.
public func wilsonLnGammaDt(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_wilson_ln_gamma_dt(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Temperature derivatives (1/K), t in K. Calls `rm_activity_wilson_ln_gamma_dt_f32`.
public func wilsonLnGammaDt(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_wilson_ln_gamma_dt_f32(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Molar excess enthalpy (J/mol), t in K. Calls `rm_activity_wilson_excess_enthalpy`.
public func wilsonExcessEnthalpy(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_wilson_excess_enthalpy(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Molar excess enthalpy (J/mol), t in K. Calls `rm_activity_wilson_excess_enthalpy_f32`.
public func wilsonExcessEnthalpy(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_wilson_excess_enthalpy_f32(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Composition derivative matrix (dimensionless), t in K. Calls `rm_activity_wilson_ln_gamma_dn`.
public func wilsonLnGammaDn(_ lambda: Interaction<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_wilson_ln_gamma_dn(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Composition derivative matrix (dimensionless), t in K. Calls `rm_activity_wilson_ln_gamma_dn_f32`.
public func wilsonLnGammaDn(_ lambda: Interaction<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_wilson_ln_gamma_dn_f32(arena.model(lambda), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Temperature derivatives (1/K), t in K. Calls `rm_activity_nrtl_ln_gamma_dt`.
public func nrtlLnGammaDt(_ model: Nrtl<Double>, _ t: Double, _ x: [Double], _ alphaDt: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_nrtl_ln_gamma_dt(arena.model(model), t, arena.input(x), x.count, arena.input(alphaDt), alphaDt.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Temperature derivatives (1/K), t in K. Calls `rm_activity_nrtl_ln_gamma_dt_f32`.
public func nrtlLnGammaDt(_ model: Nrtl<Float>, _ t: Float, _ x: [Float], _ alphaDt: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_nrtl_ln_gamma_dt_f32(arena.model(model), t, arena.input(x), x.count, arena.input(alphaDt), alphaDt.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Molar excess enthalpy (J/mol), t in K. Calls `rm_activity_nrtl_excess_enthalpy`.
public func nrtlExcessEnthalpy(_ model: Nrtl<Double>, _ t: Double, _ x: [Double], _ alphaDt: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_nrtl_excess_enthalpy(arena.model(model), t, arena.input(x), x.count, arena.input(alphaDt), alphaDt.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Molar excess enthalpy (J/mol), t in K. Calls `rm_activity_nrtl_excess_enthalpy_f32`.
public func nrtlExcessEnthalpy(_ model: Nrtl<Float>, _ t: Float, _ x: [Float], _ alphaDt: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_nrtl_excess_enthalpy_f32(arena.model(model), t, arena.input(x), x.count, arena.input(alphaDt), alphaDt.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Temperature derivatives (1/K), t in K. Calls `rm_activity_uniquac_ln_gamma_dt`.
public func uniquacLnGammaDt(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_uniquac_ln_gamma_dt(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Temperature derivatives (1/K), t in K. Calls `rm_activity_uniquac_ln_gamma_dt_f32`.
public func uniquacLnGammaDt(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_uniquac_ln_gamma_dt_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Molar excess enthalpy (J/mol), t in K. Calls `rm_activity_uniquac_excess_enthalpy`.
public func uniquacExcessEnthalpy(_ model: Uniquac<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_uniquac_excess_enthalpy(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Molar excess enthalpy (J/mol), t in K. Calls `rm_activity_uniquac_excess_enthalpy_f32`.
public func uniquacExcessEnthalpy(_ model: Uniquac<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = 4 * x.count + 4
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_uniquac_excess_enthalpy_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIFAC temperature derivatives (1/K), t in K. Calls `rm_activity_unifac_ln_gamma_dt`.
public func unifacLnGammaDt(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_unifac_ln_gamma_dt(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIFAC temperature derivatives (1/K), t in K. Calls `rm_activity_unifac_ln_gamma_dt_f32`.
public func unifacLnGammaDt(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_unifac_ln_gamma_dt_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIFAC molar excess enthalpy (J/mol), t in K. Calls `rm_activity_unifac_excess_enthalpy`.
public func unifacExcessEnthalpy(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_unifac_excess_enthalpy(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIFAC molar excess enthalpy (J/mol), t in K. Calls `rm_activity_unifac_excess_enthalpy_f32`.
public func unifacExcessEnthalpy(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_unifac_excess_enthalpy_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// UNIFAC composition derivative matrix (dimensionless), t in K. Calls `rm_activity_unifac_ln_gamma_dn`.
public func unifacLnGammaDn(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_unifac_ln_gamma_dn(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// UNIFAC composition derivative matrix (dimensionless), t in K. Calls `rm_activity_unifac_ln_gamma_dn_f32`.
public func unifacLnGammaDn(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_unifac_ln_gamma_dn_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Dortmund UNIFAC temperature derivatives (1/K), t in K. Calls `rm_activity_unifac_dortmund_ln_gamma_dt`.
public func unifacDortmundLnGammaDt(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_unifac_dortmund_ln_gamma_dt(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Dortmund UNIFAC temperature derivatives (1/K), t in K. Calls `rm_activity_unifac_dortmund_ln_gamma_dt_f32`.
public func unifacDortmundLnGammaDt(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_unifac_dortmund_ln_gamma_dt_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Dortmund UNIFAC molar excess enthalpy (J/mol), t in K. Calls `rm_activity_unifac_dortmund_excess_enthalpy`.
public func unifacDortmundExcessEnthalpy(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> Double {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Double)
    let status = rm_activity_unifac_dortmund_excess_enthalpy(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Dortmund UNIFAC molar excess enthalpy (J/mol), t in K. Calls `rm_activity_unifac_dortmund_excess_enthalpy_f32`.
public func unifacDortmundExcessEnthalpy(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> Float {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let out = arena.output(1, 0 as Float)
    let status = rm_activity_unifac_dortmund_excess_enthalpy_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, &detail)
    try check(status, detail)
    return out[0]
}

/// Dortmund UNIFAC composition derivative matrix (dimensionless), t in K. Calls `rm_activity_unifac_dortmund_ln_gamma_dn`.
public func unifacDortmundLnGammaDn(_ model: Unifac<Double>, _ t: Double, _ x: [Double]) throws -> [Double] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Double)
    let status = rm_activity_unifac_dortmund_ln_gamma_dn(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// Dortmund UNIFAC composition derivative matrix (dimensionless), t in K. Calls `rm_activity_unifac_dortmund_ln_gamma_dn_f32`.
public func unifacDortmundLnGammaDn(_ model: Unifac<Float>, _ t: Float, _ x: [Float]) throws -> [Float] {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let workLength = x.count + 8 * model.groups.r.count + 8
    let work = arena.output(workLength, 0 as Double)
    let outLength = x.count * x.count
    let out = arena.output(outLength, 0 as Float)
    let status = rm_activity_unifac_dortmund_ln_gamma_dn_f32(arena.model(model), t, arena.input(x), x.count, work, workLength, out, outLength, &detail)
    try check(status, detail)
    return array(out, outLength)
}

/// unifac dt work len Calls `rm_activity_unifac_dt_work_len`.
public func unifacDtWorkLen(_ g: Int) throws -> Int {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Int)
    let status = rm_activity_unifac_dt_work_len(g, out, &detail)
    try check(status, detail)
    return out[0]
}

/// unifac dn work len Calls `rm_activity_unifac_dn_work_len`.
public func unifacDnWorkLen(_ g: Int) throws -> Int {
    let arena = Arena()
    var detail = rm_activity_error_detail()
    let out = arena.output(1, 0 as Int)
    let status = rm_activity_unifac_dn_work_len(g, out, &detail)
    try check(status, detail)
    return out[0]
}
