import ArdiaShell

nonisolated enum MiniPlayerRules {
  static func shows(mediaTabID: String?, mediaIsPrivate: Bool, selectedID: String?, viewingPrivate: Bool, covered: Bool) -> Bool {
    guard let mediaTabID, !covered, mediaIsPrivate == viewingPrivate else { return false }
    return mediaTabID != selectedID
  }

  static func viewingPrivate(surface: Surface, selectedIsPrivate: Bool?, incognito: Bool) -> Bool {
    surface == .browsing ? selectedIsPrivate ?? incognito : incognito
  }

  static func state(surface: Surface, bar: BarPresentation?) -> MiniPlayerState {
    guard surface == .browsing, let bar else { return .card }
    switch bar {
    case .expanded: return .card
    case .folded: return .beside
    case .hidden: return .hidden
    }
  }

  static func liftsToasts(_ state: MiniPlayerState) -> Bool {
    state == .card
  }
}
