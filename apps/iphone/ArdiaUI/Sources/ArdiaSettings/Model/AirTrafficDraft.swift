import ArdiaShell
import Foundation

nonisolated public struct AirTrafficDraft: Hashable, Sendable, Identifiable {
  public var id: String
  public var enabled: Bool
  public var kind: AirTrafficCondition.Kind
  public var text: String
  public var target: AirTrafficTarget
  public let isNew: Bool

  public init(rule: AirTrafficRule) {
    id = rule.id
    enabled = rule.enabled
    kind = rule.condition.kind
    text = rule.condition.text
    target = rule.target
    isNew = false
  }

  public init(newRuleTargeting target: AirTrafficTarget, id: String = UUID().uuidString.lowercased()) {
    self.id = id
    enabled = true
    kind = .site
    text = ""
    self.target = target
    isNew = true
  }

  public var condition: AirTrafficCondition {
    let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
    return AirTrafficCondition(kind: kind, text: kind == .site ? trimmed.lowercased() : trimmed)
  }

  public var rule: AirTrafficRule {
    AirTrafficRule(id: id, enabled: enabled, condition: condition, target: target)
  }

  public var needsText: Bool {
    kind.takesText && text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
  }

  public func shownProblem(_ problem: String?) -> String? {
    needsText ? nil : problem.map(Self.sentence)
  }

  public func canSave(problem: String?) -> Bool {
    !needsText && problem == nil
  }

  public static func sentence(_ problem: String) -> String {
    let trimmed = problem.trimmingCharacters(in: .whitespacesAndNewlines)
    guard let first = trimmed.first else { return trimmed }
    let capitalized = first.uppercased() + trimmed.dropFirst()
    return capitalized.hasSuffix(".") ? capitalized : capitalized + "."
  }
}

nonisolated public enum AirTrafficCopy {
  public static func targetTitle(_ target: AirTrafficTarget, spaces: [SpaceEntry]) -> String {
    switch target {
    case .incognito: String(localized: "Incognito")
    case .space(let id): spaces.first { $0.id == id }?.name ?? String(localized: "Missing Space")
    }
  }

  public static func targetSymbol(_ target: AirTrafficTarget) -> String {
    switch target {
    case .incognito: "eyes"
    case .space: "square.stack.3d.up"
    }
  }

  public static func defaultTarget(spaces: [SpaceEntry]) -> AirTrafficTarget {
    spaces.first.map { .space(id: $0.id) } ?? .incognito
  }

  public static func countLine(_ count: Int) -> String {
    String(localized: "\(count) of \(AirTrafficStore.mostRules) rules")
  }
}
