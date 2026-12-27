// Copyright (c) 2026 Kevin J. Rice
import XCTest

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the headers have no function names")
        let omitted = try readText("swift/not-in-this-package.tsv")
        let missing = missingNames(names, source: try wrapperSource(), omitted: omitted)
        XCTAssertEqual(missing, [], "no Swift call and no line in swift/not-in-this-package.tsv")
        let known = Set(names)
        for line in omitted.split(separator: "\n") where !line.hasPrefix("#") {
            let name = String(line.split(separator: "\t").first ?? "")
            XCTAssertTrue(known.contains(name), "the table of omitted functions names \(name), which is not in the headers")
        }
    }

    func testAMissingFunctionIsNamed() {
        let missing = missingNames(
            ["rm_activity_known", "rm_activity_new_one", "rm_activity_listed"],
            source: "rm_activity_known(a)", omitted: "# header\nrm_activity_listed\twhy")
        XCTAssertEqual(missing, ["rm_activity_new_one"])
    }

    func testWrapperHasBothWidthsAndUncertainForms() throws {
        let source = try wrapperSource()
        for name in ["margulesLnGamma", "margulesGibbsExcess", "bubblePressure", "pitzerLnGamma"] {
            XCTAssertTrue(source.contains("public func \(name)("), name)
        }
        XCTAssertTrue(source.contains("_ x1: Float"))
        XCTAssertTrue(source.contains("MeasuredResult<Double>"))
        XCTAssertTrue(source.contains("Propagate("))
    }
}
