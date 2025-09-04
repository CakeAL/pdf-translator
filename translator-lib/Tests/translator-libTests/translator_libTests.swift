import XCTest
@testable import translator_lib

@available(macOS 26, *)
final class TranslateTests: XCTestCase {
    func testTranslate() async throws {
        let inputText = "Hello, world!"
        let expectedOutput = "你好，世界！"
        let result = try await performTranslation(text: inputText)
        print(result)
//        XCTAssertEqual(result, expectedOutput, "翻译结果与预期不符")
    }
}
