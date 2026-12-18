import ArdiaDesign
import SwiftUI

nonisolated enum StartIconMetrics {
  static let side: CGFloat = 116
}

struct StartAppIcon: View {
  let look: SpaceLook
  let dark: Bool
  let incognito: Bool
  let open: () -> Void

  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var offset = CGSize.zero
  @State private var lifted = false
  @State private var slop: CGSize?
  @GestureState private var touching = false

  var body: some View {
    Group {
      if incognito {
        IncognitoEyes(isOpen: false, size: StartIconMetrics.side * 0.82)
          .foregroundStyle(SemanticColor.text.scheme.style)
      } else {
        WinterMarkView(look: look, dark: dark, incognito: false)
      }
    }
    .frame(width: StartIconMetrics.side, height: StartIconMetrics.side)
    .shadow(color: .black.opacity(dark || incognito ? 0.32 : 0.14), radius: 14, y: 6)
    .scaleEffect(touching && !lifted && !reduceMotion ? 0.94 : 1)
    .scaleEffect(lifted && !reduceMotion ? StartIconToy.liftScale : 1)
    .rotationEffect(.degrees(reduceMotion ? 0 : StartIconToy.tilt(for: offset)))
    .offset(offset)
    .contentShape(.rect)
    .gesture(drag)
    .onChange(of: touching) { _, touching in
      if !touching, slop != nil { release(translation: .zero, velocity: .zero) }
    }
    .accessibilityElement()
    .accessibilityLabel(incognito ? "New Incognito Tab" : "New Tab")
    .accessibilityAddTraits(.isButton)
    .accessibilityAction { open() }
  }

  private var drag: some Gesture {
    DragGesture(minimumDistance: 0)
      .updating($touching) { _, state, _ in state = true }
      .onChanged { value in
        if slop == nil, hypot(value.translation.width, value.translation.height) >= StartIconToy.minimumDrag {
          slop = value.translation
          if !reduceMotion { withAnimation(Motion.snap.animation) { lifted = true } }
        }
        guard let slop else { return }
        offset = StartIconToy.offset(for: value.translation - slop)
      }
      .onEnded { value in
        guard let slop else {
          open()
          return
        }
        release(translation: value.translation - slop, velocity: value.velocity)
      }
  }

  private func release(translation: CGSize, velocity: CGSize) {
    slop = nil
    let toy = reduceMotion ? Motion.fade : StartIconToy.release.animation(
      initialVelocity: StartIconToy.returnVelocity(offset: offset, translation: translation, velocity: velocity)
    )
    withAnimation(toy) {
      offset = .zero
      lifted = false
    }
  }
}

private struct WinterMarkView: View {
  let look: SpaceLook
  let dark: Bool
  let incognito: Bool

  var body: some View {
    let accent = SpaceInk.accent(for: look, dark: dark || incognito)
    let stops = SpaceInk.windowTintStops(for: look, dark: dark || incognito)
    let sunTop = incognito ? SemanticColor.text.color.opacity(0.92) : RGBA(accent.glyph).color
    let sunBottom = incognito ? SemanticColor.supporting.color.opacity(0.75) : RGBA(accent.fill).color
    let backTop = incognito ? SemanticColor.supporting.color.opacity(0.55) : RGBA(accent.fill).color.opacity(dark ? 0.55 : 0.65)
    let backBottom = incognito ? SemanticColor.supporting.color.opacity(0.28) : RGBA(stops.1).color.opacity(0.9)
    let frontTop = incognito ? SemanticColor.text.color.opacity(0.72) : RGBA(accent.fill).color
    let frontBottom = incognito ? SemanticColor.supporting.color.opacity(0.45) : RGBA(stops.0).color
    ZStack {
      WinterSunShape()
        .fill(LinearGradient(colors: [sunTop, sunBottom], startPoint: .top, endPoint: .bottom))
      WinterBackHillShape()
        .fill(LinearGradient(colors: [backTop, backBottom], startPoint: .top, endPoint: .bottom))
      WinterFrontHillShape()
        .fill(LinearGradient(colors: [frontTop, frontBottom], startPoint: .top, endPoint: .bottom))
    }
  }
}

nonisolated private struct WinterSunShape: Shape {
  func path(in rect: CGRect) -> Path {
    let scale = min(rect.width, rect.height) / 872.34
    let ox = rect.minX + (rect.width - 872.34 * scale) / 2 - 75.83 * scale
    let oy = rect.minY + (rect.height - 872.34 * scale) / 2 - 49.66 * scale
    let radius = 148.809 * scale
    let center = CGPoint(x: ox + 512.0 * scale, y: oy + 250.809 * scale)
    return Path(ellipseIn: CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2))
  }
}

nonisolated private struct WinterBackHillShape: Shape {
  func path(in rect: CGRect) -> Path {
    let s = min(rect.width, rect.height) / 872.34
    let ox = rect.minX + (rect.width - 872.34 * s) / 2 - 75.83 * s
    let oy = rect.minY + (rect.height - 872.34 * s) / 2 - 49.66 * s
    func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: ox + x * s, y: oy + y * s) }
    var path = Path()
    path.move(to: p(102, 609.4))
    path.addCurve(to: p(106.1, 544.3), control1: p(102, 583.3), control2: p(103.9, 557.2))
    path.addCurve(to: p(188.7, 438.2), control1: p(114.9, 514.6), control2: p(139.6, 475.3))
    path.addCurve(to: p(326.1, 436.5), control1: p(232.7, 424.1), control2: p(278.8, 423.6))
    path.addCurve(to: p(481.5, 507.1), control1: p(383.5, 461.7), control2: p(440.1, 490.5))
    path.addCurve(to: p(569.8, 522.9), control1: p(509.3, 516.2), control2: p(538.1, 521.5))
    path.addLine(to: p(576.4, 530.5))
    path.addCurve(to: p(356.5, 684.1), control1: p(507.2, 587.5), control2: p(433.8, 638.8))
    path.addCurve(to: p(106.3, 778.6), control1: p(276.9, 725.3), control2: p(194.3, 760.1))
    path.addCurve(to: p(102, 609.4), control1: p(102.5, 730.6), control2: p(102, 687.0))
    path.closeSubpath()
    return path
  }
}

nonisolated private struct WinterFrontHillShape: Shape {
  func path(in rect: CGRect) -> Path {
    let s = min(rect.width, rect.height) / 872.34
    let ox = rect.minX + (rect.width - 872.34 * s) / 2 - 75.83 * s
    let oy = rect.minY + (rect.height - 872.34 * s) / 2 - 49.66 * s
    func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: ox + x * s, y: oy + y * s) }
    var path = Path()
    path.move(to: p(106.4, 779.1))
    path.addCurve(to: p(361.1, 670.1), control1: p(194.1, 749.5), control2: p(279.2, 713.3))
    path.addCurve(to: p(586.0, 508.6), control1: p(440.4, 622.6), control2: p(515.6, 568.6))
    path.addCurve(to: p(694.4, 421.3), control1: p(629.0, 468.7), control2: p(664.6, 439.3))
    path.addCurve(to: p(844.4, 427.8), control1: p(740.3, 406.2), control2: p(794.4, 407.5))
    path.addCurve(to: p(918.3, 544.2), control1: p(885.2, 463.2), control2: p(911.5, 514.3))
    path.addCurve(to: p(920.8, 744.5), control1: p(922.0, 613.2), control2: p(922.0, 687.0))
    path.addCurve(to: p(889.3, 856.5), control1: p(917.0, 783.6), control2: p(906.2, 826.1))
    path.addCurve(to: p(744.5, 920.8), control1: p(856.5, 889.3), control2: p(816.2, 909.4))
    path.addCurve(to: p(324.6, 921.9), control1: p(687.0, 922.0), control2: p(465.9, 922.0))
    path.addCurve(to: p(126.3, 843.3), control1: p(240.4, 917.0), control2: p(167.5, 889.3))
    path.addCurve(to: p(106.4, 779.1), control1: p(114.6, 816.2), control2: p(108.8, 795.1))
    path.closeSubpath()
    return path
  }
}

extension CGSize {
  fileprivate static func - (lhs: CGSize, rhs: CGSize) -> CGSize {
    CGSize(width: lhs.width - rhs.width, height: lhs.height - rhs.height)
  }
}
