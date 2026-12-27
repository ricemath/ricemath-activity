// Copyright (c) 2026 Kevin J. Rice
import Dispatch
import Foundation
import RiceMathActivity
import Synchronization
import XCTest

final class ErrorTests: XCTestCase {
    func testRejectedInputThrowsWithKindAndField() {
        XCTAssertThrowsError(try margulesGibbsExcess(1.0, 1.0, -0.1)) { error in
            guard let error = error as? ActivityError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "x1")
            XCTAssertEqual(error.position, 2)
            XCTAssertFalse(error.reason.isEmpty)
            XCTAssertTrue(error.description.contains("invalid_input"))
        }
        XCTAssertThrowsError(try margulesGibbsExcess(Float(1), 1, -0.1)) { error in
            XCTAssertEqual((error as? ActivityError)?.kind, .invalidInput)
        }
    }

    func testKindsDecodeFromCodes() {
        XCTAssertEqual(ErrorKind(code: 1 + 256 * 3), .invalidInput)
        XCTAssertEqual(ErrorKind(code: 0), .ok)
        XCTAssertEqual(ErrorKind.badStdDev.name, "bad_std_dev")
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(gasConstant, 8.31446261815324)
    }

    func testBadModelShapeIsRejected() {
        let table = Interaction<Double>(n: 2, a: [0, 1, 1, 0])
        XCTAssertThrowsError(try wilsonGibbsExcess(table, 300, [0.5])) { error in
            XCTAssertNotNil(error as? ActivityError)
        }
    }
}

final class UncertainTests: XCTestCase {
    func testExactAndMeasuredInputs() throws {
        let plain = try margulesGibbsExcess(1.0, 1.0, 0.5)
        let exact = try margulesGibbsExcess(Measured(1.0), Measured(1.0), Measured(0.5))
        XCTAssertEqual(exact.value.bitPattern, plain.bitPattern)
        XCTAssertEqual(exact.stdDev, 0)
        XCTAssertEqual(exact.note, 0)
        XCTAssertTrue(exact.isAvailable)
        let spread = try margulesGibbsExcess(Measured(1.0, stdDev: 0.01), Measured(1.0), Measured(0.5))
        XCTAssertGreaterThan(spread.stdDev, 0)
        let both = try margulesLnGamma(Measured(1.0, stdDev: 0.01), Measured(1.0), Measured(0.5))
        XCTAssertEqual(both.count, 2)
        let single = try margulesGibbsExcess(Measured(Float(1), stdDev: 0.01), Measured(1), Measured(0.5))
        XCTAssertGreaterThan(single.stdDev, 0)
    }

    func testNearLimitNote() throws {
        let result = try margulesGibbsExcess(Measured(1.0), Measured(1.0), Measured(0.01, stdDev: 0.01))
        XCTAssertTrue(result.isNearLimit)
        XCTAssertFalse(result.noteDescription.isEmpty)
    }

    func testPropagateGivesGradientAndUsesCorrelation() throws {
        let independent = try margulesGibbsExcessPropagate([1.0, 1.0, 0.5], [0.01, 0.01, 0.0])
        XCTAssertEqual(independent.gradient.count, 3)
        let correlated = try margulesGibbsExcessPropagate(
            [1.0, 1.0, 0.5], [0.01, 0.01, 0.0],
            correlation: [[1, 0.5, 0], [0.5, 1, 0], [0, 0, 1]])
        XCTAssertNotEqual(independent.stdDev, correlated.stdDev)
    }

    func testBadStdDevAndBadCorrelation() {
        XCTAssertThrowsError(try margulesGibbsExcess(Measured(1.0, stdDev: -1), Measured(1.0), Measured(0.5))) { error in
            XCTAssertEqual((error as? ActivityError)?.kind, .badStdDev)
        }
        XCTAssertThrowsError(try margulesGibbsExcessPropagate([1.0, 1.0, 0.5], [0, 0, 0], correlation: [[1]])) { error in
            XCTAssertEqual((error as? ActivityError)?.kind, .badCorrelation)
        }
        XCTAssertThrowsError(try margulesGibbsExcessPropagate([1.0, 1.0, 0.5], [0, 0])) { error in
            XCTAssertEqual((error as? ActivityError)?.kind, .invalidInput)
        }
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGetTheSameResults() throws {
        let table = Interaction<Double>(n: 2, a: [0, 0.4, 0.3, 0], b: [0, 100, 150, 0], e: [0, 0, 0, 0], f: [0, 0, 0, 0])
        let model = Nrtl(tau: table, alpha: [0, 0.3, 0.3, 0])
        let expected = try nrtlLnGamma(model, 300, [0.3, 0.7])
        let failures = Mutex(0)
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            let thread = Thread {
                for _ in 0..<2000 {
                    let got = try? nrtlLnGamma(model, 300, [0.3, 0.7])
                    if got != expected { failures.withLock { $0 += 1 } }
                }
                group.leave()
            }
            thread.start()
        }
        group.wait()
        XCTAssertEqual(failures.withLock { $0 }, 0)
    }
}
