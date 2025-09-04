// The Swift Programming Language
// https://docs.swift.org/swift-book

import Translation

//@_cdecl("square_number")
//@available(macOS 26, *)
//public func translate(text: String) -> String {
//    let semaphore = DispatchSemaphore(value: 0)
//    var result: String?
//
//    Task { @Sendable in
//        do {
//            result = try await performTranslation(text: text)
//        } catch {
//            print("Translation failed: \(error)")
//        }
//        semaphore.signal()
//    }
//
//    semaphore.wait()
//    return result ?? "Translation failed"
//}

import Foundation
import SwiftRs

@_cdecl("translate")
@available(macOS 26, *)
public func translate(text: SRString) -> SRString {
    let text = text.toString()
    // 创建管道
    let pipe = Pipe()
    let writeHandle = pipe.fileHandleForWriting
    let readHandle = pipe.fileHandleForReading

    Task.detached { @Sendable in
        do {
            let translated = try await performTranslation(text: text)
            if let data = translated.data(using: .utf8) {
                writeHandle.write(data)
            }
        } catch {
            let errorMsg = "Translation failed"
            if let data = errorMsg.data(using: .utf8) {
                writeHandle.write(data)
            }
        }
        writeHandle.closeFile()
    }

    // 同步读取管道
    let data = readHandle.readDataToEndOfFile()
    readHandle.closeFile()
    let result = String(data: data, encoding: .utf8) ?? "Translation failed"
    return SRString(result)
}



@available(macOS 26, *)
public func performTranslation(text: String) async throws -> String {
    let source = Locale.Language(identifier: "en-US")
    let target = Locale.Language(identifier: "zh-CN")
    let session = TranslationSession(installedSource: source, target: target)
    try await session.prepareTranslation()
    let response = try await session.translate(text)
    return response.targetText
}
