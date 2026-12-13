import ArdiaDesign
import Foundation
import Testing
@testable import ArdiaSettings

@Suite struct ThemeEditingTests {
  @Test func `matching the Mac locks editing`() {
    let storage = InMemorySettingsStorage()
    #expect(ThemeEditing(storage: storage, syncEnabled: true).target == nil)
    #expect(ThemeEditing(storage: storage, syncEnabled: false).target == .preset(.plum))
  }

  @Test func `saving a preset edit keeps the preset chosen`() {
    let storage = InMemorySettingsStorage([.color: .text("blue")])
    let editing = ThemeEditing(storage: storage, syncEnabled: false)
    let theme = editing.starting(.preset(.blue), current: SpaceLook(preset: .blue))
    editing.save(theme, to: .preset(.blue))
    #expect(storage.value(.color) == .text("blue"))
    #expect(editing.presetThemes[.blue] == theme)
    #expect(editing.editedPreset == .blue)
    #expect(editing.customTheme == nil)
  }

  @Test func `reset removes only that preset's edits`() {
    let storage = InMemorySettingsStorage([.color: .text("blue")])
    let editing = ThemeEditing(storage: storage, syncEnabled: false)
    editing.save(ProfileTheme.starting(from: SpacePreset.red.swatch), to: .preset(.red))
    editing.save(ProfileTheme.starting(from: SpacePreset.blue.swatch), to: .preset(.blue))
    editing.reset(.blue)
    #expect(editing.presetThemes.keys.sorted { $0.rawValue < $1.rawValue } == [.red])
    #expect(editing.editedPreset == nil)
  }

  @Test func `choosing custom keeps an existing custom theme`() {
    let saved = ProfileTheme.starting(from: SpacePreset.green.swatch)
    let storage = InMemorySettingsStorage([.color: .text("plum"), .customTheme: .text(saved.json)])
    let editing = ThemeEditing(storage: storage, syncEnabled: false)
    editing.chooseCustom(current: SpaceLook(preset: .plum))
    #expect(storage.value(.color) == .text("custom"))
    #expect(editing.customTheme == saved)
  }

  @Test func `choosing custom without a theme starts one from the current look`() {
    let storage = InMemorySettingsStorage([.color: .text("orange")])
    let editing = ThemeEditing(storage: storage, syncEnabled: false)
    editing.chooseCustom(current: SpaceLook(preset: .orange))
    #expect(editing.customTheme == ProfileTheme.starting(from: SpacePreset.orange.swatch))
    #expect(editing.target == .custom)
  }

  @Test func `stopping matching keeps the Mac's look`() {
    let storage = InMemorySettingsStorage()
    let editing = ThemeEditing(storage: storage, syncEnabled: true)
    editing.matchMac(false, current: SpaceLook(preset: .pink))
    #expect(storage.value(.color) == .text("pink"))
    editing.matchMac(true, current: SpaceLook(preset: .pink))
    #expect(storage.value(.color) == .unset)
    editing.matchMac(false, current: SpaceLook(custom: RGB(hex: 0x123456)))
    #expect(storage.value(.color) == .text("custom"))
    #expect(editing.customTheme != nil)
  }
}
