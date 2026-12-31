import Foundation

/// The root of the repository, found from the path of this source file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository; a missing file is an error of the test.
func readRepositoryFile(_ path: String) throws -> String {
    try String(contentsOf: repositoryRoot.appendingPathComponent(path), encoding: .utf8)
}

/// The names of the functions that the C headers declare, read when the test runs.
func cFunctionNames() throws -> [String] {
    var names: [String] = []
    let pattern = try NSRegularExpression(pattern: #"(?:int32_t |const char \*)(rm_[a-z0-9_]+)\("#)
    for header in ["capi/include/ricemath_fluidnetwork.h",
                   "capi/include/ricemath_fluid_network_uncertain.h",
                   "capi/include/ricemath_fluidnetwork_forms.h"] {
        let text = try readRepositoryFile(header)
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
        }
    }
    return names
}

/// The names of the C functions that have a line in the list of functions with no Swift call.
func functionsWithReason() throws -> [String: String] {
    var found: [String: String] = [:]
    for line in try readRepositoryFile("swift/not-in-this-package.tsv").split(separator: "\n") {
        let parts = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
        if parts.count == 2 { found[String(parts[0])] = String(parts[1]) }
    }
    return found
}

/// The text of all wrapper source files.
func wrapperText() throws -> String {
    let dir = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathFluidNetwork")
    let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted()
    return try files.filter { $0.hasSuffix(".swift") }.map {
        try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8)
    }.joined(separator: "\n")
}
