import Foundation

nonisolated public enum SpacePreset: String, CaseIterable, Sendable, Codable {
  case plum, blue, purple, pink, red, orange, yellow, green, neutral

  public var name: String {
    switch self {
    case .plum: "Plum"
    case .blue: "Blue"
    case .purple: "Purple"
    case .pink: "Pink"
    case .red: "Red"
    case .orange: "Orange"
    case .yellow: "Yellow"
    case .green: "Green"
    case .neutral: "Neutral"
    }
  }

  public var swatch: RGB {
    switch self {
    case .plum: RGB(hex: 0xC07A98)
    case .blue: RGB(hex: 0x4691C3)
    case .purple: RGB(hex: 0x7873AF)
    case .pink: RGB(hex: 0xD37B8B)
    case .red: RGB(hex: 0xC1575C)
    case .orange: RGB(hex: 0xD87249)
    case .yellow: RGB(hex: 0xE3AC38)
    case .green: RGB(hex: 0x3EB489)
    case .neutral: RGB(hex: 0x8E8E93)
    }
  }

  public var fixedTint: RGB? {
    self == .plum ? RGB(hex: 0xB25B6B) : nil
  }
}

nonisolated public struct SpaceLook: Hashable, Sendable {
  public let preset: SpacePreset?
  public let swatch: RGB
  public let tint: RGB
  public let isNeutral: Bool
  public let theme: ProfileTheme?

  static let hueSaturation = 0.36
  static let hueLightness = 0.527
  static let neutralSaturation = 0.12

  public init(preset: SpacePreset) {
    let neutral = preset == .neutral
    self.preset = preset
    swatch = preset.swatch
    tint = preset.fixedTint ?? Self.tint(forHueOf: preset.swatch, grey: neutral)
    isNeutral = neutral
    theme = nil
  }

  public init(theme: ProfileTheme, preset: SpacePreset? = nil) {
    let accent = theme.accent
    let neutral = HSL(accent).saturation < Self.neutralSaturation
    self.preset = preset
    swatch = accent
    tint = Self.tint(forHueOf: accent, grey: neutral)
    isNeutral = neutral
    self.theme = theme
  }

  public init(custom color: RGB) {
    let accent = color.clamped.snapped
    let neutral = HSL(accent).saturation < Self.neutralSaturation
    preset = nil
    swatch = accent
    tint = Self.tint(forHueOf: accent, grey: neutral)
    isNeutral = neutral
    theme = nil
  }

  public static let defaultLook = SpaceLook(preset: .plum)

  static func tint(forHueOf swatch: RGB, grey: Bool) -> RGB {
    HSL(hue: HSL(swatch).hue, saturation: grey ? 0 : hueSaturation, lightness: hueLightness).rgb.snapped
  }
}

nonisolated public enum ChosenLook {
  public static let customChoice = "custom"

  public static func resolve(color: String?, customTheme: String?, presetThemes: String?) -> SpaceLook? {
    guard let color else { return nil }
    if color == customChoice {
      return customTheme.flatMap(ProfileTheme.init(json:)).map { SpaceLook(theme: $0) } ?? .defaultLook
    }
    guard let preset = SpacePreset(rawValue: color) else { return nil }
    if let edited = presetThemes.map(ProfileTheme.presets(json:))?[preset] { return SpaceLook(theme: edited, preset: preset) }
    return SpaceLook(preset: preset)
  }
}
