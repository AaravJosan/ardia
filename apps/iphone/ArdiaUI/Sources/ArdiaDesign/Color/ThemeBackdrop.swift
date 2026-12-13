import SwiftUI

public struct ThemeBackdrop: View {
  let look: ThemeLook
  let dark: Bool

  public init(look: ThemeLook, dark: Bool) {
    self.look = look
    self.dark = dark
  }

  public var body: some View {
    let colors = look.palette.map { RGBA($0).color }
    let first = colors.first ?? .clear
    let second = colors.count > 1 ? colors[1] : first
    let base = ThemeBackdrop.points(degrees: look.shownAngle)
    let overlay = ThemeBackdrop.points(degrees: look.shownAngle + 45)
    ZStack {
      dark ? Color(white: 0.16) : Color(white: 0.92)
      LinearGradient(stops: [.init(color: first, location: 0), .init(color: second, location: 0.75)], startPoint: base.start, endPoint: base.end)
        .opacity(look.layerAlpha)
      if colors.count > 2 {
        LinearGradient(colors: [colors[2].opacity(0), colors[2]], startPoint: overlay.start, endPoint: overlay.end)
          .opacity(look.layerAlpha * look.stops[2].color.alpha)
      }
    }
    .accessibilityHidden(true)
  }

  static func points(degrees: Double) -> (start: UnitPoint, end: UnitPoint) {
    let radians = degrees * .pi / 180
    let dx = sin(radians) / 2
    let dy = -cos(radians) / 2
    return (UnitPoint(x: 0.5 - dx, y: 0.5 - dy), UnitPoint(x: 0.5 + dx, y: 0.5 + dy))
  }
}
