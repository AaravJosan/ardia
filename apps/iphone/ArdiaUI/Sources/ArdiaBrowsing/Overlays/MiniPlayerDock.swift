import Observation
import SwiftUI

@Observable
final class MiniPlayerDock {
  static let shared = MiniPlayerDock()

  var bar: BrowsingBar?
}

struct BrowsingBar: Hashable {
  var presentation: BarPresentation
  var scheme: ColorScheme
  var pillWidth: CGFloat
}
