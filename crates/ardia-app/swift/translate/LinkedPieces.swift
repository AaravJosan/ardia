import Foundation
import NaturalLanguage

enum LinkedPieces {
  static func text(_ pieces: [String]) -> AttributedString {
    var text = AttributedString()
    for (i, piece) in pieces.enumerated() {
      var run = AttributedString(piece)
      run.link = URL(string: "ac-piece:\(i)")
      text += run
    }
    return text
  }

  static func parts(of translated: AttributedString, over pieces: [String], bare: [Bool]) -> [String]? {
    var parts = Array(repeating: "", count: pieces.count)
    var tagged = Array(repeating: false, count: pieces.count)
    var last: Int?
    var lead = ""
    for run in translated.runs {
      let words = String(translated[run.range].characters)
      guard let link = run.link else {
        if let last { parts[last] += words } else { lead += words }
        continue
      }
      guard link.scheme == "ac-piece", let i = Int(link.absoluteString.dropFirst("ac-piece:".count)), parts.indices.contains(i) else { return nil }
      if last == nil {
        parts[i] += lead
        lead = ""
      }
      tagged[i] = true
      parts[i] += words
      last = i
    }
    guard last != nil else { return nil }
    for i in pieces.indices {
      if tagged[i] {
        guard !parts[i].allSatisfy(\.isWhitespace) else { return nil }
      } else {
        guard bare[i], isShort(pieces[i]) else { return nil }
      }
    }
    return parts
  }

  private static let shortWords = 3

  private static func isShort(_ text: String) -> Bool {
    let tokenizer = NLTokenizer(unit: .word)
    tokenizer.string = text
    var words = 0
    tokenizer.enumerateTokens(in: text.startIndex..<text.endIndex) { _, _ in
      words += 1
      return words <= shortWords
    }
    return words <= shortWords
  }
}
