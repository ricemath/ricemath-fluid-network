// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathFluidNetwork

/// The kind of an error of the library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case singular = 2
    case noConvergence = 3
    case noValue = 4
    case parse = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8
}

/// The error that a call throws when the library rejects it.
public struct FluidNetworkError: Error, Sendable {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The place of the faulty argument, counted from 1, or 0.
    public let argumentPosition: Int
    /// A count that the library expected, when it gives one.
    public let expected: Int?
    /// A count that the library found, when it gives one.
    public let found: Int?
    /// An index, when the library gives one.
    public let index: Int?
    /// A value that the library expected, when it gives one.
    public let expectedValue: Double?
    /// A value that the library found, when it gives one.
    public let foundValue: Double?
    /// The name of the field of the error.
    public let field: String
    /// The reason of the error.
    public let reason: String
}

/// The result of a call with arrays of values and standard deviations.
public struct Propagation<T: Sendable>: Sendable {
    /// The values of the outputs.
    public let values: [T]
    /// The standard deviations of the outputs.
    public let stdDevs: [T]
    /// The note of each output; 0 means no note.
    public let notes: [Int32]
    /// The gradient, one row for each output, when it was asked for.
    public let gradient: [T]?
}

func textOf<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmFluidnetworkErrorDetail) throws {
    if code == 0 { return }
    let set = detail.set
    throw FluidNetworkError(
        kind: ErrorKind(rawValue: code & 0xff) ?? .unknownError,
        argumentPosition: Int(code >> 8),
        expected: set & 1 != 0 ? Int(clamping: detail.expected) : nil,
        found: set & 2 != 0 ? Int(clamping: detail.found) : nil,
        index: set & 4 != 0 ? Int(clamping: detail.index) : nil,
        expectedValue: set & 8 != 0 ? detail.expected_value : nil,
        foundValue: set & 16 != 0 ? detail.found_value : nil,
        field: textOf(detail.field),
        reason: textOf(detail.reason))
}

func lengthError(_ position: Int, expected: Int, found: Int, field: String) -> FluidNetworkError {
    FluidNetworkError(
        kind: .invalidInput, argumentPosition: position, expected: expected, found: found,
        index: nil, expectedValue: nil, foundValue: nil, field: field,
        reason: "the array has the wrong length")
}

func withBase<T, R>(_ array: [T], _ body: (UnsafePointer<T>) -> R) -> R {
    array.withUnsafeBufferPointer { buffer in
        body(buffer.baseAddress ?? UnsafePointer<T>(bitPattern: MemoryLayout<T>.alignment)!)
    }
}

typealias PropagateCall<T> = (
    UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<T>,
    UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<T>?,
    UnsafeMutablePointer<RmFluidnetworkErrorDetail>) -> Int32

func propagateCall<T: BinaryFloatingPoint & Sendable>(
    inputs: Int, outputs: Int, values: [T], stdDevs: [T], corr: [T]?, withGradient: Bool,
    call: PropagateCall<T>
) throws -> Propagation<T> {
    guard values.count == inputs else {
        throw lengthError(1, expected: inputs, found: values.count, field: "values")
    }
    guard stdDevs.count == inputs else {
        throw lengthError(2, expected: inputs, found: stdDevs.count, field: "stdDevs")
    }
    if let corr, corr.count != inputs * inputs {
        throw lengthError(3, expected: inputs * inputs, found: corr.count, field: "corr")
    }
    var outValues = [T](repeating: 0, count: outputs)
    var outStd = [T](repeating: 0, count: outputs)
    var notes = [Int32](repeating: 0, count: outputs)
    var grad = [T](repeating: 0, count: withGradient ? outputs * inputs : 1)
    var detail = RmFluidnetworkErrorDetail()
    let hasCorr = corr != nil
    let code: Int32 = withBase(values) { v in
        withBase(stdDevs) { s in
            withBase(corr ?? []) { c in
                outValues.withUnsafeMutableBufferPointer { ov in
                    outStd.withUnsafeMutableBufferPointer { os in
                        notes.withUnsafeMutableBufferPointer { on in
                            grad.withUnsafeMutableBufferPointer { g in
                                call(v, s, hasCorr ? c : nil, ov.baseAddress!, os.baseAddress!,
                                     on.baseAddress!, withGradient ? g.baseAddress : nil, &detail)
                            }
                        }
                    }
                }
            }
        }
    }
    try check(code, detail)
    return Propagation(
        values: outValues, stdDevs: outStd, notes: notes, gradient: withGradient ? grad : nil)
}

/// A value with its standard deviation.
public struct Measured: Sendable, Equatable {
    /// The value.
    public var value: Double
    /// The standard deviation.
    public var stdDev: Double

    /// Make a value with a standard deviation.
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note.
public struct Uncertain: Sendable, Equatable {
    /// The value.
    public let value: Double
    /// The standard deviation.
    public let stdDev: Double
    /// The note: 0 means nothing to report; read `noteText` for the others.
    public let note: Int32

    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// The text of the note.
    public var noteText: String { String(cString: rm_fluid_network_note_text(note)) }
}

/// A pair of results with their standard deviations.
public struct Uncertain2: Sendable, Equatable {
    /// The first result.
    public let first: Uncertain
    /// The second result.
    public let second: Uncertain

    init(_ c: rm_fluid_network_result2) {
        first = Uncertain(c.first)
        second = Uncertain(c.second)
    }
}

/// Three results with their standard deviations.
public struct Uncertain3: Sendable, Equatable {
    /// The first result.
    public let first: Uncertain
    /// The second result.
    public let second: Uncertain
    /// The third result.
    public let third: Uncertain

    init(_ c: rm_fluid_network_result3) {
        first = Uncertain(c.first)
        second = Uncertain(c.second)
        third = Uncertain(c.third)
    }
}

/// A tank with a round section.
public struct Tank: Sendable, Equatable {
    /// The elevation of the tank floor.
    public var elevation: Double
    /// The water level at the start.
    public var initLevel: Double
    /// The lowest water level.
    public var minLevel: Double
    /// The highest water level.
    public var maxLevel: Double
    /// The diameter of the tank.
    public var diameter: Double

    /// Make a tank.
    public init(elevation: Double, initLevel: Double, minLevel: Double, maxLevel: Double, diameter: Double) {
        self.elevation = elevation
        self.initLevel = initLevel
        self.minLevel = minLevel
        self.maxLevel = maxLevel
        self.diameter = diameter
    }

    var c: RmTank {
        RmTank(elevation: elevation, init_level: initLevel, min_level: minLevel,
           max_level: maxLevel, diameter: diameter)
    }
}

/// A value with its standard deviation.
public struct MeasuredF32: Sendable, Equatable {
    /// The value.
    public var value: Float
    /// The standard deviation.
    public var stdDev: Float

    /// Make a value with a standard deviation.
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note.
public struct UncertainF32: Sendable, Equatable {
    /// The value.
    public let value: Float
    /// The standard deviation.
    public let stdDev: Float
    /// The note: 0 means nothing to report; read `noteText` for the others.
    public let note: Int32

    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// The text of the note.
    public var noteText: String { String(cString: rm_fluid_network_note_text(note)) }
}

/// A pair of results with their standard deviations.
public struct Uncertain2F32: Sendable, Equatable {
    /// The first result.
    public let first: UncertainF32
    /// The second result.
    public let second: UncertainF32

    init(_ c: rm_fluid_network_result2_f32) {
        first = UncertainF32(c.first)
        second = UncertainF32(c.second)
    }
}

/// Three results with their standard deviations.
public struct Uncertain3F32: Sendable, Equatable {
    /// The first result.
    public let first: UncertainF32
    /// The second result.
    public let second: UncertainF32
    /// The third result.
    public let third: UncertainF32

    init(_ c: rm_fluid_network_result3_f32) {
        first = UncertainF32(c.first)
        second = UncertainF32(c.second)
        third = UncertainF32(c.third)
    }
}

/// A tank with a round section.
public struct TankF32: Sendable, Equatable {
    /// The elevation of the tank floor.
    public var elevation: Float
    /// The water level at the start.
    public var initLevel: Float
    /// The lowest water level.
    public var minLevel: Float
    /// The highest water level.
    public var maxLevel: Float
    /// The diameter of the tank.
    public var diameter: Float

    /// Make a tank.
    public init(elevation: Float, initLevel: Float, minLevel: Float, maxLevel: Float, diameter: Float) {
        self.elevation = elevation
        self.initLevel = initLevel
        self.minLevel = minLevel
        self.maxLevel = maxLevel
        self.diameter = diameter
    }

    var c: RmTank_f32 {
        RmTank_f32(elevation: elevation, init_level: initLevel, min_level: minLevel,
           max_level: maxLevel, diameter: diameter)
    }
}
