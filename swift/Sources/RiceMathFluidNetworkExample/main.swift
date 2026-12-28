import Foundation
import RiceMathFluidNetwork

// Flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130.
let loss = try hazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
print(String(format: "loss %.6f m, slope %.6f", loss[0], loss[1]))

// A value with a standard deviation gives a result with a standard deviation and a note.
let re = try reynolds(
    Measured(value: 0.1, stdDev: 0.005), Measured(value: 0.2, stdDev: 0.001),
    Measured(value: 1e-6, stdDev: 1e-8))
print(String(format: "Reynolds %.1f +/- %.1f, note %d", re.value, re.stdDev, re.note))

do {
    _ = try workLen(Int.max, Int.max)
} catch let error as FluidNetworkError {
    print("rejected: \(error.kind)")
}
