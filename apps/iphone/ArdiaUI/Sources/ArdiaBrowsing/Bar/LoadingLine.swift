#if canImport(UIKit)
import ArdiaDesign
import ArdiaWeb
import SwiftUI
import UIKit

struct LoadingLine: View {
  static let thickness: CGFloat = 1.5

  let page: PageState
  let color: RGB
  let reduceMotion: Bool

  var body: some View {
    LoadingLineLayer(
      tabKey: page.tabID,
      isLoading: page.isLoading,
      progress: page.progress,
      generation: page.loadGeneration,
      color: color,
      reduceMotion: reduceMotion
    )
  }
}

private struct LoadingLineLayer: UIViewRepresentable {
  let tabKey: String
  let isLoading: Bool
  let progress: Double
  let generation: Int
  let color: RGB
  let reduceMotion: Bool

  func makeUIView(context: Context) -> LoadingLineView {
    LoadingLineView()
  }

  func updateUIView(_ view: LoadingLineView, context: Context) {
    view.lineColor = UIColor(red: color.red, green: color.green, blue: color.blue, alpha: 1)
    view.present(tabKey: tabKey, isLoading: isLoading, progress: progress, generation: generation, reduced: reduceMotion)
  }
}

final class LoadingLineView: UIView {
  private let plate = CALayer()
  private let glow = CAGradientLayer()
  private let rim = CALayer()
  private let frontMask = CAGradientLayer()
  private var motion = PageLoadingMotion()
  private var tabKey: String?
  private var generation = -1
  private var wasLoading = false
  private var fadeStarted = false
  private var currentFill: Double = 0
  private let timing = PageLoadingTiming.standard
  private static let advanceCurve = CAMediaTimingFunction(controlPoints: 0.23, 1, 0.32, 1)
  private static let creepCurve = CAMediaTimingFunction(controlPoints: 0.1, 0.6, 0.3, 1)
  private static let glowStops: [(NSNumber, CGFloat)] = [
    (0.0, 0.08),
    (0.07, 0.13),
    (0.45, 0.17),
    (0.65, 0.20),
    (0.78, 0.28),
    (0.87, 0.40),
    (0.94, 0.60),
    (1.0, 0.70),
  ]
  private static let capFade: [CGFloat] = [1.0, 0.78, 0.59, 0.43, 0.30, 0.19, 0.11, 0.05, 0.01, 0.0]
  private static let frontShare: CGFloat = 0.4
  private static let capWidth: CGFloat = 72
  private static let pulseWait: CFTimeInterval = 1.0
  private static let pulsePeriod: CFTimeInterval = 1.8
  private static let pulseLow: Float = 0.87

  var lineColor: UIColor = .tintColor {
    didSet { applyColors() }
  }

  override init(frame: CGRect) {
    super.init(frame: frame)
    isUserInteractionEnabled = false
    isAccessibilityElement = false
    clipsToBounds = true
    plate.opacity = 0
    glow.startPoint = CGPoint(x: 0.5, y: 0)
    glow.endPoint = CGPoint(x: 0.5, y: 1)
    glow.locations = Self.glowStops.map(\.0)
    frontMask.startPoint = CGPoint(x: 0, y: 0.5)
    frontMask.endPoint = CGPoint(x: 1, y: 0.5)
    plate.addSublayer(glow)
    plate.addSublayer(rim)
    plate.mask = frontMask
    layer.addSublayer(plate)
    applyColors()
  }

  @available(*, unavailable)
  required init?(coder: NSCoder) { nil }

  override func layoutSubviews() {
    super.layoutSubviews()
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    let width = bounds.width
    let height = bounds.height
    let cap = min(Self.capWidth, width * Self.frontShare)
    let plateWidth = width + cap
    let lineHeight = LoadingLine.thickness
    plate.bounds = CGRect(x: 0, y: 0, width: plateWidth, height: height)
    plate.anchorPoint = CGPoint(x: 0, y: 0.5)
    plate.position = CGPoint(x: travelX(for: currentFill, width: width), y: height / 2)
    glow.frame = CGRect(x: 0, y: 0, width: plateWidth, height: max(height - lineHeight, 0))
    rim.frame = CGRect(x: 0, y: max(height - lineHeight, 0), width: plateWidth, height: lineHeight)
    frontMask.frame = CGRect(x: 0, y: 0, width: plateWidth, height: height)
    updateFrontMask(bodyWidth: width, capWidth: cap)
    CATransaction.commit()
  }

  func present(tabKey: String, isLoading: Bool, progress: Double, generation: Int, reduced: Bool) {
    defer {
      wasLoading = isLoading
      self.generation = generation
    }
    if tabKey != self.tabKey {
      self.tabKey = tabKey
      if case .rest(let fill, let shown) = motion.show(loading: isLoading, progress: progress) {
        rest(fill: fill, shown: shown)
      }
      return
    }
    if isLoading, !wasLoading || generation != self.generation {
      apply(motion.began(progress: progress, reduced: reduced), reduced: reduced)
    } else if isLoading {
      if let step = motion.progressed(progress, reduced: reduced) { apply(step, reduced: reduced) }
    } else if wasLoading {
      if let step = motion.ended() { apply(step, reduced: reduced) }
    }
  }

  private func applyColors() {
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    glow.colors = Self.glowStops.map { lineColor.withAlphaComponent($0.1).cgColor }
    rim.backgroundColor = lineColor.cgColor
    CATransaction.commit()
  }

  private func updateFrontMask(bodyWidth: CGFloat, capWidth: CGFloat) {
    let span = bodyWidth + capWidth
    guard span > 0 else {
      frontMask.colors = [UIColor.white.cgColor, UIColor.clear.cgColor]
      frontMask.locations = [0, 1]
      return
    }
    let last = CGFloat(Self.capFade.count - 1)
    var colors: [CGColor] = [UIColor.white.cgColor]
    var locations: [NSNumber] = [0]
    for (index, alpha) in Self.capFade.enumerated() {
      let x = (bodyWidth + capWidth * CGFloat(index) / last) / span
      locations.append(NSNumber(value: Double(x)))
      colors.append(UIColor.white.withAlphaComponent(alpha).cgColor)
    }
    frontMask.colors = colors
    frontMask.locations = locations
  }

  private func travelX(for fill: Double, width: CGFloat) -> CGFloat {
    -width * CGFloat(1 - min(max(fill, 0), 1))
  }

  private var presentedFill: Double {
    guard bounds.width > 0 else { return currentFill }
    let x = plate.presentation()?.position.x ?? plate.position.x
    return min(max(1 + Double(x / bounds.width), 0), 1)
  }

  private func rest(fill: Double, shown: Bool) {
    plate.removeAllAnimations()
    currentFill = fill
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    plate.position = CGPoint(x: travelX(for: fill, width: bounds.width), y: bounds.height / 2)
    plate.opacity = shown ? 1 : 0
    CATransaction.commit()
    fadeStarted = false
  }

  private func apply(_ step: PageLoadingMotion.Step, reduced: Bool) {
    switch step {
    case .rest(let fill, let shown):
      rest(fill: fill, shown: shown)
    case .start(let to, let creep):
      travel(from: 0, to: to, duration: timing.start, creep: creep, reduced: reduced)
    case .resume(let to, let creep):
      let from = fadeStarted ? 0 : presentedFill
      let resumed = fadeStarted ? (to: to, creep: creep) : PageLoadingMotion.resumed(presented: from, to: to, creep: creep, reduced: reduced)
      travel(from: from, to: resumed.to, duration: timing.start, creep: resumed.creep, reduced: reduced)
    case .advance(let to, let creep):
      travel(from: presentedFill, to: max(to, presentedFill), duration: timing.advance, creep: max(creep, presentedFill), reduced: reduced)
    case .finish:
      finish()
    }
  }

  private func travel(from: Double, to: Double, duration: Double, creep: Double, reduced: Bool) {
    plate.removeAllAnimations()
    fadeStarted = false
    let width = bounds.width
    let target = reduced ? to : creep
    currentFill = target
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    plate.opacity = 1
    plate.position = CGPoint(x: travelX(for: target, width: width), y: bounds.height / 2)
    CATransaction.commit()
    guard !reduced else { return }
    let reach = CABasicAnimation(keyPath: "position.x")
    reach.fromValue = travelX(for: from, width: width)
    reach.toValue = travelX(for: to, width: width)
    reach.duration = duration
    reach.timingFunction = Self.advanceCurve
    let crawl = CABasicAnimation(keyPath: "position.x")
    crawl.fromValue = travelX(for: to, width: width)
    crawl.toValue = travelX(for: creep, width: width)
    crawl.beginTime = duration
    crawl.duration = timing.creep
    crawl.timingFunction = Self.creepCurve
    crawl.fillMode = .backwards
    let group = CAAnimationGroup()
    group.animations = [reach, crawl]
    group.duration = duration + timing.creep
    plate.add(group, forKey: "travel")
    let pulse = CABasicAnimation(keyPath: "opacity")
    pulse.fromValue = 1
    pulse.toValue = Self.pulseLow
    pulse.beginTime = CACurrentMediaTime() + Self.pulseWait
    pulse.duration = Self.pulsePeriod / 2
    pulse.autoreverses = true
    pulse.repeatCount = .infinity
    pulse.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
    plate.add(pulse, forKey: "pulse")
  }

  private func finish() {
    let from = presentedFill
    let width = bounds.width
    plate.removeAllAnimations()
    currentFill = 1
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    plate.position = CGPoint(x: travelX(for: 1, width: width), y: bounds.height / 2)
    plate.opacity = 0
    CATransaction.commit()
    let fill = CABasicAnimation(keyPath: "position.x")
    fill.fromValue = travelX(for: from, width: width)
    fill.toValue = travelX(for: 1, width: width)
    fill.duration = timing.finish
    fill.timingFunction = CAMediaTimingFunction(name: .easeOut)
    fill.fillMode = .forwards
    let fade = CABasicAnimation(keyPath: "opacity")
    fade.fromValue = 1
    fade.toValue = 0
    fade.beginTime = timing.finish + timing.hold
    fade.duration = timing.fade
    fade.fillMode = .backwards
    let group = CAAnimationGroup()
    group.animations = [fill, fade]
    group.duration = timing.finish + timing.hold + timing.fade
    CATransaction.begin()
    CATransaction.setCompletionBlock { [weak self] in
      MainActor.assumeIsolated {
        guard let self, self.motion.phase == .finishing else { return }
        self.motion.faded()
        self.rest(fill: 0, shown: false)
      }
    }
    plate.add(group, forKey: "finish")
    CATransaction.commit()
    Task { [weak self, timing] in
      try? await Task.sleep(for: .seconds(timing.finish + timing.hold))
      guard let self, self.motion.phase == .finishing else { return }
      self.fadeStarted = true
    }
  }
}
#endif
