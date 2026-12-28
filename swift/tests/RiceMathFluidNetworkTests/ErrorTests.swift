import XCTest
import RiceMathFluidNetwork

final class ErrorTests: XCTestCase {
    func testAnInvalidInputThrowsItsKind() {
        XCTAssertThrowsError(try workLen(Int.max, Int.max)) { error in
            guard let e = error as? FluidNetworkError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
        }
        XCTAssertThrowsError(try reynolds(0.1, -0.2, 1e-6)) { error in
            guard let e = error as? FluidNetworkError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.argumentPosition, 2)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testArraysOfDifferentLengthThrow() {
        XCTAssertThrowsError(try nodeMix([1.0, 2.0], [1.0])) { error in
            XCTAssertEqual((error as? FluidNetworkError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try pumpGain([1.0, 2.0], 1.0, 0.1)) { error in
            XCTAssertEqual((error as? FluidNetworkError)?.found, 2)
        }
    }

    func testFixedTextFunctions() {
        XCTAssertFalse(version().isEmpty)
        XCTAssertFalse(errorKindName(1).isEmpty)
        XCTAssertFalse(noteText(1).isEmpty)
    }

    func testFloatAndDoubleAgree() throws {
        let d = try hazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
        let f = try hazenWilliamsLoss(Float(0.3), 1000, Float(0.3), 130)
        XCTAssertEqual(Double(f[0]), d[0], accuracy: 1e-3 * abs(d[0]))
        XCTAssertEqual(try flowUnitFactor(0), Double(try flowUnitFactorF32(0)), accuracy: 1e-6)
    }

    func testTankAndCurveCalls() throws {
        let tank = Tank(elevation: 10, initLevel: 2, minLevel: 0.5, maxLevel: 5, diameter: 4)
        XCTAssertEqual(try tankArea(tank), Double.pi * 4, accuracy: 1e-9)
        let curve: [Double] = [0, 0, 1, 10, 2, 40]
        XCTAssertEqual(try curveTankVolume(curve, 1.0), 10, accuracy: 1e-9)
        XCTAssertEqual(try inpPatternRead("[PATTERNS]\nP1 1.0 2.0 3.0\n", "P1", capacity: 8), [1, 2, 3])
    }
}

final class MeasuredTests: XCTestCase {
    func testAMeasuredCallGivesTheValueOfThePlainCall() throws {
        let plain = try reynolds(0.1, 0.2, 1e-6)
        let result = try reynolds(
            Measured(value: 0.1, stdDev: 0.005), Measured(value: 0.2, stdDev: 0.001),
            Measured(value: 1e-6, stdDev: 1e-8))
        XCTAssertEqual(result.value, plain, accuracy: 1e-9 * plain)
        XCTAssertGreaterThan(result.stdDev, 0)
        XCTAssertEqual(result.note, 0)
        XCTAssertFalse(result.noteText.isEmpty)
    }

    func testPropagateAgreesWithTheMeasuredCall() throws {
        let measured = try reynolds(
            Measured(value: 0.1, stdDev: 0.005), Measured(value: 0.2, stdDev: 0.001),
            Measured(value: 1e-6, stdDev: 1e-8))
        let out = try reynoldsPropagate(
            values: [0.1, 0.2, 1e-6], stdDevs: [0.005, 0.001, 1e-8], withGradient: true)
        XCTAssertEqual(out.values[0], measured.value, accuracy: 1e-9 * measured.value)
        XCTAssertEqual(out.stdDevs[0], measured.stdDev, accuracy: 1e-9 * measured.stdDev)
        XCTAssertEqual(out.gradient?.count, 3)
        XCTAssertThrowsError(try reynoldsPropagate(values: [0.1], stdDevs: [0.1]))
    }

    func testFloatMeasuredCall() throws {
        let result = try reynolds(
            MeasuredF32(value: 0.1, stdDev: 0.005), MeasuredF32(value: 0.2, stdDev: 0.001),
            MeasuredF32(value: 1e-6, stdDev: 1e-8))
        XCTAssertGreaterThan(result.value, 0)
        let two = try hazenWilliamsLoss(
            Measured(value: 0.3, stdDev: 0.01), Measured(value: 1000, stdDev: 1),
            Measured(value: 0.3, stdDev: 0.001), Measured(value: 130, stdDev: 1))
        XCTAssertGreaterThan(two.first.value, 0)
    }
}
