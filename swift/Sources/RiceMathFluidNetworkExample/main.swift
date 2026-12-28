import RiceMathFluidNetwork

func round6(_ x: Double) -> Double { (x * 1e6).rounded() / 1e6 }

// Flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130.
let loss = try hazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
print("loss \(round6(loss[0])) m, slope \(round6(loss[1]))")

// A value with a standard deviation gives a result with a standard deviation and a note.
let re = try reynolds(
    Measured(value: 0.1, stdDev: 0.005), Measured(value: 0.2, stdDev: 0.001),
    Measured(value: 1e-6, stdDev: 1e-8))
print("Reynolds \(round6(re.value)) +/- \(round6(re.stdDev)), note \(re.note)")

do {
    _ = try workLen(Int.max, Int.max)
} catch let error as FluidNetworkError {
    print("rejected: \(error.kind)")
}
