import Foundation
import Testing
@testable import ArdiaDesign

struct ProfileThemeTests {
  static let macJSON = """
    {"stops":[{"color":{"r":0.9,"g":0.2,"b":0.3,"a":1},"x":0.8,"y":0.4},{"color":{"r":0.1,"g":0.3,"b":0.9},"x":0.2,"y":0.6}],\
    "intensity":0.7,"grain":0.4,"texture":"denim","translucency":0.5,"angle":-90,"mode":"dark",\
    "dark":{"stops":[{"color":{"r":0.2,"g":0.1,"b":0.1,"a":1},"x":0.5,"y":0.5}],"intensity":2,"grain":0,"texture":"bogus","translucency":1}}
    """

  @Test func `reads the theme JSON the Mac and Expo store`() throws {
    let theme = try #require(ProfileTheme(json: Self.macJSON))
    #expect(theme.mode == .dark)
    #expect(theme.look.stops.count == 2)
    #expect(theme.look.stops[1].color.alpha == 1)
    #expect(theme.look.texture == .denim)
    #expect(theme.look.angle == 270)
    #expect(theme.dark?.intensity == 1)
    #expect(theme.dark?.texture == .grain)
  }

  @Test func `writes JSON that reads back unchanged`() throws {
    let theme = try #require(ProfileTheme(json: Self.macJSON))
    #expect(ProfileTheme(json: theme.json) == theme)
  }

  @Test func `refuses themes without a usable color`() {
    #expect(ProfileTheme(json: #"{"stops":[{"color":{"r":"x"}}]}"#) == nil)
    #expect(ProfileTheme(json: #"{"stops":[]}"#) == nil)
    #expect(ProfileTheme(json: "not json") == nil)
    #expect(ProfileTheme(json: String(repeating: " ", count: ProfileTheme.longestStored + 1)) == nil)
  }

  @Test func `keeps at most three stops`() throws {
    let stop = #"{"color":{"r":0.5,"g":0.5,"b":0.5},"x":0.5,"y":0.5}"#
    let theme = try #require(ProfileTheme(json: #"{"stops":[\#(Array(repeating: stop, count: 6).joined(separator: ","))]}"#))
    #expect(theme.look.stops.count == ThemeLook.maxStops)
  }

  @Test func `starting theme has two stops around the swatch hue`() {
    let theme = ProfileTheme.starting(from: SpacePreset.blue.swatch)
    #expect(theme.look.stops.count == 2)
    let accentHue = HSL(theme.accent).hue
    let swatchHue = HSL(SpacePreset.blue.swatch).hue
    #expect(abs(accentHue - swatchHue) < 0.1)
  }

  @Test func `adding and removing stops stays within bounds`() {
    var look = ProfileTheme.starting(from: SpacePreset.red.swatch).look
    look = look.withAddedStop().withAddedStop()
    #expect(look.stops.count == ThemeLook.maxStops)
    look = look.withoutStop(at: 0).withoutStop(at: 0).withoutStop(at: 0)
    #expect(look.stops.count == 1)
  }

  @Test func `moving a stop keeps its brightness`() {
    let look = ProfileTheme.starting(from: SpacePreset.green.swatch).look.withStopLightness(at: 0, 0.3)
    let moved = look.withStop(at: 0, x: 0.1, y: 0.5)
    #expect(abs(ThemeLook.lightness(of: moved.stops[0]) - 0.3) < 0.01)
    #expect(moved.stops[0].x == 0.1)
  }

  @Test func `angle wraps into a whole degree`() {
    let look = ProfileTheme.starting(from: SpacePreset.plum.swatch).look
    #expect(look.withAngle(-30.4).angle == 330)
    #expect(look.withAngle(721).angle == 1)
  }

  @Test func `a texture starts with some noise`() {
    let look = ProfileTheme.starting(from: SpacePreset.plum.swatch).look
    #expect(look.withTexture(.sand).grain == ThemeLook.startingNoise)
  }

  @Test func `editing a split theme edits the half that shows`() throws {
    let theme = try #require(ProfileTheme(json: Self.macJSON))
    let shown = theme.editing(appDark: false)
    #expect(shown.editsDark == true)
    let replaced = theme.replacing(shown.look.withAngle(10), editsDark: shown.editsDark)
    #expect(replaced.dark?.angle == 10)
    #expect(replaced.look == theme.look)
  }

  @Test func `preset edits round trip and drop unknown keys`() {
    let theme = ProfileTheme.starting(from: SpacePreset.orange.swatch)
    let json = ProfileTheme.presetsJSON([.orange: theme])
    #expect(ProfileTheme.presets(json: json) == [.orange: theme])
    #expect(ProfileTheme.presets(json: #"{"teal":{"stops":[]},"orange":5}"#).isEmpty)
  }
}

struct ChosenLookTests {
  @Test func `unset color follows the Mac`() {
    #expect(ChosenLook.resolve(color: nil, customTheme: nil, presetThemes: nil) == nil)
  }

  @Test func `a preset paints its own look`() {
    #expect(ChosenLook.resolve(color: "green", customTheme: nil, presetThemes: "{}") == SpaceLook(preset: .green))
  }

  @Test func `an edited preset paints its theme`() throws {
    let theme = ProfileTheme.starting(from: SpacePreset.purple.swatch).look.withAddedStop()
    let edited = ProfileTheme(look: theme)
    let look = try #require(ChosenLook.resolve(color: "purple", customTheme: nil, presetThemes: ProfileTheme.presetsJSON([.purple: edited])))
    #expect(look.theme == edited)
    #expect(look.preset == .purple)
  }

  @Test func `custom paints the saved theme and falls back to plum`() throws {
    let theme = ProfileTheme.starting(from: SpacePreset.yellow.swatch)
    let look = try #require(ChosenLook.resolve(color: "custom", customTheme: theme.json, presetThemes: nil))
    #expect(look.theme == theme)
    #expect(look.swatch == theme.accent)
    #expect(ChosenLook.resolve(color: "custom", customTheme: nil, presetThemes: nil) == .defaultLook)
  }
}
