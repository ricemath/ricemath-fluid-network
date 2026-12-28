import Dispatch
import Foundation
import RiceMathFluidNetwork
import XCTest

private final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Int: String] = [:]

    func set(_ index: Int, _ text: String) {
        lock.lock()
        values[index] = text
        lock.unlock()
    }

    func get(_ index: Int) -> String? {
        lock.lock()
        defer { lock.unlock() }
        return values[index]
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsKeepTheirOwnErrors() {
        let results = Results()
        DispatchQueue.concurrentPerform(iterations: 4) { index in
            var text = "ok"
            for step in 0..<2000 {
                do {
                    if (step + index) % 2 == 0 {
                        _ = try reynolds(0.1, 0.2, 1e-6)
                    } else {
                        _ = try reynolds(0.1, -0.2 * Double(index + 1), 1e-6)
                        text = "no error"
                    }
                } catch let error as FluidNetworkError {
                    if error.kind != .invalidInput || error.argumentPosition != 2 {
                        text = "wrong detail \(error.kind) \(error.argumentPosition)"
                    }
                } catch {
                    text = "wrong error type"
                }
            }
            results.set(index, text)
        }
        for index in 0..<4 {
            XCTAssertEqual(results.get(index), "ok", "thread \(index)")
        }
    }
}
