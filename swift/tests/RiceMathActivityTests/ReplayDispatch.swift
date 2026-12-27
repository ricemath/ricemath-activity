// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Copyright (c) 2026 Kevin J. Rice
import RiceMathActivity

func dispatch64(_ number: Int, _ c: Cursor) throws -> [Double] {
    func s() -> Double { c.scalar() }
    func v() -> [Double] { c.array() }
    func rest() -> [Double] { c.rest() }
    func tab() -> Interaction<Double> { c.interaction() }
    func nrtl() -> Nrtl<Double> { c.nrtl() }
    func uniquac() -> Uniquac<Double> { c.uniquac() }
    func regular() -> Regular<Double> { c.regular() }
    func unifac() -> Unifac<Double> { c.unifac() }
    func nan(_ x: [Double]) -> [Double] { [Double](repeating: .nan, count: x.count) }
    switch number {
    case 0: return try margulesLnGamma(s(), s(), s()).map(Double.init)
    case 1: return try [Double(margulesGibbsExcess(s(), s(), s()))]
    case 2: return try vanLaarLnGamma(s(), s(), s()).map(Double.init)
    case 3: return try [Double(vanLaarGibbsExcess(s(), s(), s()))]
    case 4: return try wilsonLnGamma(tab(), s(), rest()).map(Double.init)
    case 5: return try [Double(wilsonGibbsExcess(tab(), s(), rest()))]
    case 6: return try nrtlLnGamma(nrtl(), s(), rest()).map(Double.init)
    case 7: return try [Double(nrtlGibbsExcess(nrtl(), s(), rest()))]
    case 8: return try uniquacLnGamma(uniquac(), s(), rest()).map(Double.init)
    case 9: return try [Double(uniquacGibbsExcess(uniquac(), s(), rest()))]
    case 10: return try regularLnGamma(regular(), s(), rest()).map(Double.init)
    case 11: return try [Double(regularGibbsExcess(regular(), s(), rest()))]
    case 12: return try regularFloryHugginsLnGamma(regular(), s(), rest()).map(Double.init)
    case 13: return try [Double(regularFloryHugginsGibbsExcess(regular(), s(), rest()))]
    case 14: return try unifacLnGamma(unifac(), s(), rest()).map(Double.init)
    case 15: return try [Double(unifacGibbsExcess(unifac(), s(), rest()))]
    case 16: return try unifacDortmundLnGamma(unifac(), s(), rest()).map(Double.init)
    case 17: return try [Double(unifacDortmundGibbsExcess(unifac(), s(), rest()))]
    case 18: return try [Double(unifacWorkLen(Int(c.next()), Int(c.next())))]
    case 19: return try margulesLnGammaDx(s(), s(), s()).map(Double.init)
    case 20: return try [Double(margulesStability(s(), s(), s()))]
    case 21: return try vanLaarLnGammaDx(s(), s(), s()).map(Double.init)
    case 22: return try [Double(vanLaarStability(s(), s(), s()))]
    case 23: return try nrtlLnGammaDn(nrtl(), s(), rest()).map(Double.init)
    case 24: return try regularLnGammaDn(regular(), s(), rest()).map(Double.init)
    case 25: return try regularFloryHugginsLnGammaDn(regular(), s(), rest()).map(Double.init)
    case 26: return try uniquacLnGammaDn(uniquac(), s(), rest()).map(Double.init)
    case 27, 28:
        let psat = v()
        let x = v()
        try c.expectSlot()
        let pressure = number == 27
            ? try bubblePressure(psat, x, nan)
            : try dewPressure(psat, x, nan)
        return [Double(pressure.pressure)] + pressure.fractions.map(Double.init)
    case 29: return try [Double(dhllLnGamma(s(), s(), s(), s()))]
    case 30: return try [Double(edhLnGamma(s(), s(), s(), s(), s()))]
    case 31: return try [Double(daviesLnGamma(s(), s(), s(), s()))]
    case 32:
        return try [Double(pitzerLnGamma(s(), s(), s(), s(), s(), s(), s(), s(), s(), s()))]
    case 33:
        return try [Double(pitzerOsmoticCoefficient(
            s(), s(), s(), s(), s(), s(), s(), s(), s(), s()))]
    default: throw ReplayFailure.message("no replay call for number \(number)")
    }
}

func dispatch32(_ number: Int, _ c: Cursor) throws -> [Double] {
    func s() -> Float { c.scalar() }
    func v() -> [Float] { c.array() }
    func rest() -> [Float] { c.rest() }
    func tab() -> Interaction<Float> { c.interaction() }
    func nrtl() -> Nrtl<Float> { c.nrtl() }
    func uniquac() -> Uniquac<Float> { c.uniquac() }
    func regular() -> Regular<Float> { c.regular() }
    func unifac() -> Unifac<Float> { c.unifac() }
    func nan(_ x: [Float]) -> [Float] { [Float](repeating: .nan, count: x.count) }
    switch number {
    case 0: return try margulesLnGamma(s(), s(), s()).map(Double.init)
    case 1: return try [Double(margulesGibbsExcess(s(), s(), s()))]
    case 2: return try vanLaarLnGamma(s(), s(), s()).map(Double.init)
    case 3: return try [Double(vanLaarGibbsExcess(s(), s(), s()))]
    case 4: return try wilsonLnGamma(tab(), s(), rest()).map(Double.init)
    case 5: return try [Double(wilsonGibbsExcess(tab(), s(), rest()))]
    case 6: return try nrtlLnGamma(nrtl(), s(), rest()).map(Double.init)
    case 7: return try [Double(nrtlGibbsExcess(nrtl(), s(), rest()))]
    case 8: return try uniquacLnGamma(uniquac(), s(), rest()).map(Double.init)
    case 9: return try [Double(uniquacGibbsExcess(uniquac(), s(), rest()))]
    case 10: return try regularLnGamma(regular(), s(), rest()).map(Double.init)
    case 11: return try [Double(regularGibbsExcess(regular(), s(), rest()))]
    case 12: return try regularFloryHugginsLnGamma(regular(), s(), rest()).map(Double.init)
    case 13: return try [Double(regularFloryHugginsGibbsExcess(regular(), s(), rest()))]
    case 14: return try unifacLnGamma(unifac(), s(), rest()).map(Double.init)
    case 15: return try [Double(unifacGibbsExcess(unifac(), s(), rest()))]
    case 16: return try unifacDortmundLnGamma(unifac(), s(), rest()).map(Double.init)
    case 17: return try [Double(unifacDortmundGibbsExcess(unifac(), s(), rest()))]
    case 18: return try [Double(unifacWorkLen(Int(c.next()), Int(c.next())))]
    case 19: return try margulesLnGammaDx(s(), s(), s()).map(Double.init)
    case 20: return try [Double(margulesStability(s(), s(), s()))]
    case 21: return try vanLaarLnGammaDx(s(), s(), s()).map(Double.init)
    case 22: return try [Double(vanLaarStability(s(), s(), s()))]
    case 23: return try nrtlLnGammaDn(nrtl(), s(), rest()).map(Double.init)
    case 24: return try regularLnGammaDn(regular(), s(), rest()).map(Double.init)
    case 25: return try regularFloryHugginsLnGammaDn(regular(), s(), rest()).map(Double.init)
    case 26: return try uniquacLnGammaDn(uniquac(), s(), rest()).map(Double.init)
    case 27, 28:
        let psat = v()
        let x = v()
        try c.expectSlot()
        let pressure = number == 27
            ? try bubblePressure(psat, x, nan)
            : try dewPressure(psat, x, nan)
        return [Double(pressure.pressure)] + pressure.fractions.map(Double.init)
    case 29: return try [Double(dhllLnGamma(s(), s(), s(), s()))]
    case 30: return try [Double(edhLnGamma(s(), s(), s(), s(), s()))]
    case 31: return try [Double(daviesLnGamma(s(), s(), s(), s()))]
    case 32:
        return try [Double(pitzerLnGamma(s(), s(), s(), s(), s(), s(), s(), s(), s(), s()))]
    case 33:
        return try [Double(pitzerOsmoticCoefficient(
            s(), s(), s(), s(), s(), s(), s(), s(), s(), s()))]
    default: throw ReplayFailure.message("no replay call for number \(number)")
    }
}
