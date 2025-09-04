// The Swift Programming Language
// https://docs.swift.org/swift-book

import Translation

func translate(text: String) async throws -> String {
    let source = Locale.Language(identifier: "en-US")
    let target = Locale.Language(identifier: "zh-CN")
    
    // 使用已安装的语言模型初始化 TranslationSession
    let session = try TranslationSession(installedSource: source, target: target)
    
    // 执行翻译
    let response = try await session.translate(text)
    return response.targetText
}


