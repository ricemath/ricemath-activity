// Copyright (c) 2026 Kevin J. Rice
import Foundation
import RiceMathActivity
import XCTest

private let replayNames = [
    "margulesLnGamma", "margulesGibbsExcess", "vanLaarLnGamma", "vanLaarGibbsExcess",
    "wilsonLnGamma", "wilsonGibbsExcess", "nrtlLnGamma", "nrtlGibbsExcess",
    "uniquacLnGamma", "uniquacGibbsExcess", "regularLnGamma", "regularGibbsExcess",
    "regularFloryHugginsLnGamma", "regularFloryHugginsGibbsExcess", "unifacLnGamma",
    "unifacGibbsExcess", "unifacDortmundLnGamma", "unifacDortmundGibbsExcess",
    "unifacWorkLen", "margulesLnGammaDx", "margulesStability", "vanLaarLnGammaDx",
    "vanLaarStability", "nrtlLnGammaDn", "regularLnGammaDn", "regularFloryHugginsLnGammaDn",
    "uniquacLnGammaDn", "bubblePressure", "dewPressure", "dhllLnGamma", "edhLnGamma",
    "daviesLnGamma", "pitzerLnGamma", "pitzerOsmoticCoefficient",
]

final class ReplayTests: XCTestCase {
    /// Replays the reference calls: every result has the bits of the reference, or the error of the reference.
    func testReferenceCallsMatchBitsAndErrors() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_REPLAY_TSV"] else {
            XCTFail("the variable RICEMATH_REPLAY_TSV is not set")
            return
        }
        let text: String
        do { text = try String(contentsOfFile: path, encoding: .utf8) } catch {
            XCTFail("cannot read the reference calls at \(path): \(error)")
            return
        }
        let lines = text.split(separator: "\n", omittingEmptySubsequences: true).map(String.init)
        var covered = Set<String>()
        var count = 0
        for line in lines where !line.hasPrefix("END ") {
            let row = line.components(separatedBy: "\t")
            XCTAssertEqual(row.count, 8, "bad reference row")
            guard row.count == 8, row[0] == "R", let number = Int(row[2]), let wanted = Int32(row[6]) else {
                XCTFail("bad reference row: \(line)")
                return
            }
            let single = row[1] == "f32"
            let cursor = Cursor(row[4])
            let context = "\(replayNames[number]) \(row[1]) case \(row[3])"
            do {
                let got = single ? try dispatch32(number, cursor) : try dispatch64(number, cursor)
                let expected = decodeBits(row[5])
                XCTAssertEqual(wanted, 0, "\(context): status")
                XCTAssertEqual(got.count, expected.count, "\(context): shape")
                XCTAssertTrue(cursor.atEnd, "\(context): unused input slots")
                for (index, value) in got.enumerated() where index < expected.count {
                    XCTAssertEqual(value.bitPattern, expected[index].bitPattern, "\(context) index \(index): \(value) != \(expected[index])")
                }
            } catch let error as ActivityError {
                let field = error.field.isEmpty ? "-" : error.field
                XCTAssertEqual(error.kind.rawValue, wanted, "\(context): \(error)")
                XCTAssertEqual(field, row[7], "\(context): \(error)")
            }
            covered.insert("\(row[1]):\(number)")
            count += 1
        }
        XCTAssertEqual(lines.last, "END \(count)", "reference count")
        for index in replayNames.indices {
            XCTAssertTrue(covered.contains("f64:\(index)"), "uncovered reference function \(replayNames[index])")
            if index < 29 {
                XCTAssertTrue(covered.contains("f32:\(index)"), "uncovered float reference function \(replayNames[index])")
            }
        }
        XCTAssertGreaterThan(count, 100)
        print("replay: \(count) calls match the reference bits and errors")
        try reportFunctionsWithoutReplay()
    }

    private func reportFunctionsWithoutReplay() throws {
        let replayed = Set(replayNames)
        let names = publicFunctionNames(try wrapperSource())
        for name in names.sorted() where !replayed.contains(name) {
            print("replay: no replay data for \(name): the reference stream has no call for it")
        }
    }

    private func numbers(_ text: String) -> [Double] {
        if text == "-" { return [] }
        return text.split(separator: ",").map { item in
            switch item {
            case "nan": return Double.nan
            case "inf": return Double.infinity
            case "-inf": return -Double.infinity
            default: return Double(item) ?? .nan
            }
        }
    }

    private func pressure<T: Scalar>(
        _ row: [String], _ model: [String: [Double]], as _: T.Type,
        solve: (Interaction<T>, T, [T], [T], [T]) throws -> [T]
    ) throws -> [Double] {
        let empty: [Double] = []
        let n = Int(model["n"]?[0] ?? 0)
        let table = Interaction<T>(
            n: n, a: (model["a"] ?? empty).map { T($0) }, b: (model["b"] ?? empty).map { T($0) },
            e: (model["e"] ?? empty).map { T($0) }, f: (model["f"] ?? empty).map { T($0) })
        let result = try solve(table, T(Double(row[2]) ?? .nan), numbers(row[3]).map { T($0) },
                               (model["psat"] ?? empty).map { T($0) }, [])
        return result.map { Double($0) }
    }

    private func solve64(_ row: [String], _ model: [String: [Double]]) throws -> [Double] {
        try pressure(row, model, as: Double.self) { table, t, input, psat, _ in
            let callback: ([Double]) -> [Double] = { x in
                (try? wilsonLnGamma(table, t, x)) ?? [Double](repeating: .nan, count: x.count)
            }
            let result = row[0] == "dew_pressure"
                ? try dewPressure(psat, input, callback) : try bubblePressure(psat, input, callback)
            return [result.pressure] + result.fractions
        }
    }

    private func solve32(_ row: [String], _ model: [String: [Double]]) throws -> [Double] {
        try pressure(row, model, as: Float.self) { table, t, input, psat, _ in
            let callback: ([Float]) -> [Float] = { x in
                (try? wilsonLnGamma(table, t, x)) ?? [Float](repeating: .nan, count: x.count)
            }
            let result = row[0] == "dew_pressure"
                ? try dewPressure(psat, input, callback) : try bubblePressure(psat, input, callback)
            return [result.pressure] + result.fractions
        }
    }

    /// Replays the successful pressure rows at the recorded tolerance of each row.
    func testPressureRowsMeetTheRecordedTolerance() throws {
        var cases: [String: [String: [Double]]] = [:]
        for line in try readText("tests/fixtures/cases.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.hasPrefix("case") { continue }
            let row = line.components(separatedBy: "\t")
            guard row.count >= 3 else { continue }
            cases[row[0], default: [:]][row[1]] = numbers(row[2])
        }
        var count = 0
        for single in [false, true] {
            var cache: [String: [Double]] = [:]
            let file = single ? "values_f32.tsv" : "values.tsv"
            for line in try readText("tests/fixtures/\(file)").split(separator: "\n") {
                guard line.hasPrefix("bubble_pressure\t") || line.hasPrefix("dew_pressure\t") else { continue }
                let row = line.components(separatedBy: "\t")
                guard row.count >= 9, row[5] == "-", let model = cases[row[1]] else { continue }
                let key = row[0...3].joined(separator: "\t")
                if cache[key] == nil {
                    cache[key] = single ? try solve32(row, model) : try solve64(row, model)
                }
                let got = cache[key]![Int(row[4]) ?? 0]
                let want = Double(row[6]) ?? .nan
                let ulp = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
                let bound = (Double(row[8]) ?? 0) * ulp * (Double(row[7]) ?? 0)
                XCTAssertTrue(got.isFinite && abs(got - want) <= bound, "\(file): \(line) got=\(got) bound=\(bound)")
                count += 1
            }
        }
        XCTAssertGreaterThanOrEqual(count, 400, "incomplete pressure data")
        print("replay: \(count) pressure values at the recorded tolerances")
    }
}
