import ArdiaDesign
import Foundation

nonisolated public enum ThemeTarget: Hashable, Sendable {
  case custom
  case preset(SpacePreset)

  public var choice: String {
    switch self {
    case .custom: ChosenLook.customChoice
    case .preset(let preset): preset.rawValue
    }
  }
}

public struct ThemeEditing {
  public let storage: any SettingsStorage
  public let syncEnabled: Bool

  public init(storage: any SettingsStorage, syncEnabled: Bool) {
    self.storage = storage
    self.syncEnabled = syncEnabled
  }

  var colorChoice: String? {
    if case .text(let raw) = storage.value(.color) { return raw }
    return nil
  }

  public var customTheme: ProfileTheme? {
    if case .text(let raw) = storage.value(.customTheme) { return ProfileTheme(json: raw) }
    return nil
  }

  public var presetThemes: [SpacePreset: ProfileTheme] {
    if case .text(let raw) = storage.value(.presetThemes) { return ProfileTheme.presets(json: raw) }
    return [:]
  }

  public var isMatchingMac: Bool { syncEnabled && colorChoice == nil }

  public var isCustomChosen: Bool { colorChoice == ChosenLook.customChoice }

  public var selectedPreset: SpacePreset? {
    guard let colorChoice else { return syncEnabled ? nil : .plum }
    return SpacePreset(rawValue: colorChoice)
  }

  public var target: ThemeTarget? {
    if isMatchingMac { return nil }
    if isCustomChosen { return .custom }
    return .preset(selectedPreset ?? .plum)
  }

  public func stored(_ target: ThemeTarget) -> ProfileTheme? {
    switch target {
    case .custom: customTheme
    case .preset(let preset): presetThemes[preset]
    }
  }

  public func starting(_ target: ThemeTarget, current: SpaceLook) -> ProfileTheme {
    if let saved = stored(target) { return saved }
    switch target {
    case .custom: return current.theme ?? ProfileTheme.starting(from: current.swatch)
    case .preset(let preset): return ProfileTheme.starting(from: preset.swatch)
    }
  }

  public func save(_ theme: ProfileTheme, to target: ThemeTarget) {
    switch target {
    case .custom:
      storage.set(.customTheme, to: .text(theme.json))
    case .preset(let preset):
      var kept = presetThemes
      kept[preset] = theme
      storage.set(.presetThemes, to: .text(ProfileTheme.presetsJSON(kept)))
    }
    storage.set(.color, to: .text(target.choice))
  }

  public func chooseCustom(current: SpaceLook) {
    if isCustomChosen, customTheme != nil { return }
    if customTheme == nil {
      storage.set(.customTheme, to: .text((current.theme ?? ProfileTheme.starting(from: current.swatch)).json))
    }
    storage.set(.color, to: .text(ChosenLook.customChoice))
  }

  public func choose(_ preset: SpacePreset) {
    storage.set(.color, to: .text(preset.rawValue))
  }

  public var editedPreset: SpacePreset? {
    guard let preset = SpacePreset(rawValue: colorChoice ?? ""), presetThemes[preset] != nil else { return nil }
    return preset
  }

  public func reset(_ preset: SpacePreset) {
    var kept = presetThemes
    guard kept.removeValue(forKey: preset) != nil else { return }
    storage.set(.presetThemes, to: .text(ProfileTheme.presetsJSON(kept)))
  }

  public func matchMac(_ on: Bool, current: SpaceLook) {
    if on {
      storage.set(.color, to: .unset)
      return
    }
    if let preset = current.preset {
      storage.set(.color, to: .text(preset.rawValue))
      return
    }
    if customTheme == nil {
      storage.set(.customTheme, to: .text((current.theme ?? ProfileTheme.starting(from: current.swatch)).json))
    }
    storage.set(.color, to: .text(ChosenLook.customChoice))
  }
}
