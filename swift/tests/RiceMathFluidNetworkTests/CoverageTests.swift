import XCTest

final class CoverageTests: XCTestCase {
    func testEveryFunctionOfTheHeadersHasACallOrAReason() throws {
        let names = try cFunctionNames()
        XCTAssertFalse(names.isEmpty, "the headers gave no function name")
        let wrapper = try wrapperText()
        let reasons = try functionsWithReason()
        let missing = names.filter { !wrapper.contains("\($0)(") && reasons[$0] == nil }
        XCTAssertTrue(missing.isEmpty,
                      "no Swift call and no line in swift/not-in-this-package.tsv for: \(missing)")
    }

    func testTheListOfReasonsNamesRealFunctionsOnce() throws {
        let names = Set(try cFunctionNames())
        let wrapper = try wrapperText()
        let reasons = try functionsWithReason()
        for (name, reason) in reasons {
            XCTAssertTrue(names.contains(name), "\(name) is not in the headers")
            XCTAssertFalse(reason.isEmpty, "\(name) has no reason")
            XCTAssertFalse(wrapper.contains("\(name)("), "\(name) has a call and a reason")
        }
    }
}
