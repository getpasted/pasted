import Foundation
import NaturalLanguage

#if compiler(>=5.9)
@_cdecl("pasted_semantic_available")
public func pastedSemanticAvailable() -> Int32 {
    if #available(macOS 14.0, *),
       let model = NLContextualEmbedding(language: .english), model.hasAvailableAssets {
        return 1
    }
    return 0
}

@available(macOS 14.0, *)
private func unitVector(_ text: String, model: NLContextualEmbedding) throws -> [Double]? {
    let result = try model.embeddingResult(for: text, language: .english)
    var sum = [Double](repeating: 0, count: model.dimension)
    result.enumerateTokenVectors(in: text.startIndex..<text.endIndex) { vector, _ in
        for i in sum.indices { sum[i] += vector[i] }
        return true
    }
    let norm = sqrt(sum.reduce(0) { $0 + $1 * $1 })
    guard norm.isFinite, norm > 0 else { return nil }
    return sum.map { $0 / norm }
}

@_cdecl("pasted_semantic_scores")
public func pastedSemanticScores(_ input: UnsafePointer<CChar>, _ output: UnsafeMutablePointer<Double>, _ count: Int) -> Int32 {
    guard #available(macOS 14.0, *),
          let model = NLContextualEmbedding(language: .english), model.hasAvailableAssets,
          let data = String(validatingUTF8: input)?.data(using: .utf8),
          let payload = try? JSONSerialization.jsonObject(with: data) as? [Any],
          payload.count == 2, let phrase = payload[0] as? String,
          let texts = payload[1] as? [String], texts.count == count else { return 0 }
    do {
        try model.load()
        defer { model.unload() }
        guard let query = try unitVector(phrase, model: model) else { return 0 }
        for (i, text) in texts.enumerated() {
            output[i] = try autoreleasepool {
                guard let vector = try unitVector(text, model: model) else { return -1.0 }
                return zip(query, vector).reduce(0.0) { $0 + $1.0 * $1.1 }
            }
        }
        return 1
    } catch {
        return 0
    }
}
#else
// Older Xcode releases lack NLContextualEmbedding in the macOS SDK.
@_cdecl("pasted_semantic_available")
public func pastedSemanticAvailable() -> Int32 { 0 }

@_cdecl("pasted_semantic_scores")
public func pastedSemanticScores(_ input: UnsafePointer<CChar>, _ output: UnsafeMutablePointer<Double>, _ count: Int) -> Int32 { 0 }
#endif
