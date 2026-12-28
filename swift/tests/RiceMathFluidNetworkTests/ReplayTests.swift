import XCTest
import RiceMathFluidNetwork

/// One row of a table of the repository: the function, the arguments, the result and its bound.
private struct Row {
    let function: String
    let input: [Double]
    let expected: Double
    let scale: Double
    let factor: Double
}

private func rows(of path: String) throws -> [Row] {
    var found: [Row] = []
    for line in try readRepositoryFile(path).split(separator: "\n", omittingEmptySubsequences: false) {
        if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
        let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        if f.count < 6 || f[2] != "-" { continue }
        let input = f[1].split(separator: ",").compactMap { Double($0) }
        guard let expected = Double(f[3]), let scale = Double(f[4]), let k = Double(f[5]) else {
            continue
        }
        found.append(Row(function: f[0], input: input, expected: expected, scale: scale, factor: k))
    }
    return found
}

final class ReplayTests: XCTestCase {
    /// The functions of the replay: a scalar result, or a pair that the first value selects.
    private let scalarNames: Set<String> = [
        "reynolds", "darcy_friction_factor", "churchill_friction_factor",
        "haaland_friction_factor", "hazen_williams_resistance",
    ]
    private let pairNames: Set<String> = [
        "hazen_williams_loss", "darcy_weisbach_loss", "colebrook_friction_factor", "manning_loss",
        "minor_loss", "emitter_flow", "pressure_demand",
    ]

    private func call64(_ name: String, _ a: [Double]) throws -> Double? {
        switch name {
        case "reynolds": return try reynolds(a[0], a[1], a[2])
        case "darcy_friction_factor": return try darcyFrictionFactor(a[0], a[1])
        case "churchill_friction_factor": return try churchillFrictionFactor(a[0], a[1])
        case "haaland_friction_factor": return try haalandFrictionFactor(a[0], a[1])
        case "hazen_williams_resistance": return try hazenWilliamsResistance(a[0], a[1], a[2])
        default: return nil
        }
    }

    private func pair64(_ name: String, _ a: [Double]) throws -> [Double]? {
        switch name {
        case "hazen_williams_loss": return try hazenWilliamsLoss(a[0], a[1], a[2], a[3])
        case "darcy_weisbach_loss": return try darcyWeisbachLoss(a[0], a[1], a[2], a[3], a[4])
        case "colebrook_friction_factor": return try colebrookFrictionFactor(a[0], a[1])
        case "manning_loss": return try manningLoss(a[0], a[1], a[2], a[3])
        case "minor_loss": return try minorLoss(a[0], a[1], a[2])
        case "emitter_flow": return try emitterFlow(a[0], a[1], a[2])
        case "pressure_demand": return try pressureDemand(a[0], a[1], a[2], a[3], a[4])
        default: return nil
        }
    }

    private func call32(_ name: String, _ d: [Double]) throws -> Double? {
        let a = d.map { Float($0) }
        switch name {
        case "reynolds": return Double(try reynolds(a[0], a[1], a[2]))
        case "darcy_friction_factor": return Double(try darcyFrictionFactor(a[0], a[1]))
        case "churchill_friction_factor": return Double(try churchillFrictionFactor(a[0], a[1]))
        case "haaland_friction_factor": return Double(try haalandFrictionFactor(a[0], a[1]))
        case "hazen_williams_resistance": return Double(try hazenWilliamsResistance(a[0], a[1], a[2]))
        default: return nil
        }
    }

    private func pair32(_ name: String, _ d: [Double]) throws -> [Double]? {
        let a = d.map { Float($0) }
        let out: [Float]?
        switch name {
        case "hazen_williams_loss": out = try hazenWilliamsLoss(a[0], a[1], a[2], a[3])
        case "darcy_weisbach_loss": out = try darcyWeisbachLoss(a[0], a[1], a[2], a[3], a[4])
        case "colebrook_friction_factor": out = try colebrookFrictionFactor(a[0], a[1])
        case "manning_loss": out = try manningLoss(a[0], a[1], a[2], a[3])
        case "minor_loss": out = try minorLoss(a[0], a[1], a[2])
        case "emitter_flow": out = try emitterFlow(a[0], a[1], a[2])
        case "pressure_demand": out = try pressureDemand(a[0], a[1], a[2], a[3], a[4])
        default: out = nil
        }
        return out?.map { Double($0) }
    }

    /// Replay one table; the bound is k * (eps * scale + tiny), as in the Java replay test.
    private func replay(_ path: String, single: Bool) throws -> Set<String> {
        let eps = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
        let tiny = single ? Double(Float.leastNormalMagnitude) : Double.leastNormalMagnitude
        var checked = 0
        var names: Set<String> = []
        for row in try rows(of: path) {
            var got: Double?
            if scalarNames.contains(row.function) {
                got = single ? try call32(row.function, row.input) : try call64(row.function, row.input)
            } else if pairNames.contains(row.function) {
                let rest = Array(row.input.dropFirst())
                let pair = single ? try pair32(row.function, rest) : try pair64(row.function, rest)
                got = pair?[Int(row.input[0])]
            }
            guard let value = got else { continue }
            let bound = row.factor * (eps * row.scale + tiny)
            XCTAssertLessThanOrEqual(abs(value - row.expected), bound,
                                     "\(row.function) \(row.input): got \(value), table \(row.expected)")
            names.insert(row.function)
            checked += 1
        }
        XCTAssertGreaterThanOrEqual(checked, 100, "only \(checked) rows of \(path) were replayed")
        print("replayed \(checked) rows of \(path)")
        return names
    }

    func testReplayDouble() throws {
        let done = try replay("tests/fixtures/values.tsv", single: false)
        try reportWithoutData(done)
    }

    func testReplayFloat() throws {
        _ = try replay("tests/fixtures/values_f32.tsv", single: true)
    }

    /// Name each function with no replay data; this is a note, not a failure.
    private func reportWithoutData(_ done: Set<String>) throws {
        let reasons = try functionsWithReason()
        for name in try cFunctionNames() where reasons[name] == nil {
            let base = name.replacingOccurrences(of: "rm_fluidnetwork_", with: "")
            if base.contains("_f32") || base.contains("_propagate") || name.hasPrefix("rm_fluid_network_") {
                continue
            }
            if !done.contains(base) {
                print("NO REPLAY DATA: \(base): the table has no row for it that this replay maps")
            }
        }
    }
}
