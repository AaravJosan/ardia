import ArdiaDesign
import CoreGraphics

nonisolated enum MiniPlayerState: Hashable {
  case hidden
  case card
  case beside
}

nonisolated enum MiniPlayerMotion {
  nonisolated enum Change: Hashable {
    case enter
    case exit
    case fold
    case stay
  }

  static let travel: CGFloat = 8
  static let enter = CurveToken(0.25, 0.46, 0.45, 0.94, duration: 0.18)
  static let exit = CurveToken(0.55, 0.085, 0.68, 0.53, duration: 0.15)

  static func change(from old: MiniPlayerState, to new: MiniPlayerState) -> Change {
    if old == new { return .stay }
    if old == .hidden { return .enter }
    if new == .hidden { return .exit }
    return .fold
  }
}
