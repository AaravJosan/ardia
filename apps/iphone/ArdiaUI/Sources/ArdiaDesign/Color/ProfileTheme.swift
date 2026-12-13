import Foundation

nonisolated public enum ThemeTexture: String, CaseIterable, Sendable, Identifiable {
  case grain, sand, denim, tweed

  public var id: String { rawValue }

  public var title: String {
    switch self {
    case .grain: String(localized: "Grain")
    case .sand: String(localized: "Sand")
    case .denim: String(localized: "Denim")
    case .tweed: String(localized: "Tweed")
    }
  }

  public var strength: Double {
    switch self {
    case .grain: 0.8
    case .sand: 0.15
    case .denim: 0.6
    case .tweed: 0.4
    }
  }
}

nonisolated public enum ThemeMode: String, CaseIterable, Sendable, Identifiable {
  case light, dark, auto

  public var id: String { rawValue }

  public var title: String {
    switch self {
    case .light: String(localized: "Light")
    case .dark: String(localized: "Dark")
    case .auto: String(localized: "Match System")
    }
  }
}

nonisolated public struct ThemeColor: Hashable, Sendable {
  public var red: Double
  public var green: Double
  public var blue: Double
  public var alpha: Double

  public init(red: Double, green: Double, blue: Double, alpha: Double = 1) {
    self.red = red
    self.green = green
    self.blue = blue
    self.alpha = alpha
  }

  public var rgb: RGB { RGB(red: red, green: green, blue: blue).clamped }
}

nonisolated public struct ThemeStop: Hashable, Sendable {
  public var color: ThemeColor
  public var x: Double
  public var y: Double

  public init(color: ThemeColor, x: Double, y: Double) {
    self.color = color
    self.x = x
    self.y = y
  }
}

nonisolated public struct ThemeLook: Hashable, Sendable {
  public static let maxStops = 3
  public static let defaultAngle = 135.0
  public static let padLightness = 0.6
  public static let startingNoise = 0.5

  public var stops: [ThemeStop]
  public var intensity: Double
  public var grain: Double
  public var texture: ThemeTexture
  public var translucency: Double
  public var angle: Double?

  public init(stops: [ThemeStop], intensity: Double, grain: Double, texture: ThemeTexture, translucency: Double, angle: Double? = nil) {
    self.stops = stops
    self.intensity = intensity
    self.grain = grain
    self.texture = texture
    self.translucency = translucency
    self.angle = angle
  }

  public var shownAngle: Double { angle ?? Self.defaultAngle }

  public var palette: [RGB] { stops.map(\.color.rgb) }

  public var accent: RGB { area(x: 0.5, y: 0.5, width: 1, height: 1).snapped }

  public var layerAlpha: Double {
    1 - translucency.unit * (1 - (0.2 + 0.55 * intensity.unit))
  }

  public var grainAlpha: Double { grain.unit * texture.strength }

  public func area(x: Double, y: Double, width: Double, height: Double) -> RGB {
    guard let first = stops.first?.color else { return RGB(red: 0, green: 0, blue: 0) }
    let second = stops.count > 1 ? stops[1].color : first
    let angle = shownAngle
    let t = (Self.along(angle, x: x, y: y, width: width, height: height, half: Self.baseHalf) / 0.75).unit
    let base = ThemeOklab.mix(first, second, t)
    guard stops.count > 2 else { return base.clamped }
    let third = stops[2].color
    let a = Self.along(angle + 45, x: x, y: y, width: width, height: height, half: Self.overlayHalf).unit * third.alpha
    return RGB(
      red: base.red + (third.red - base.red) * a,
      green: base.green + (third.green - base.green) * a,
      blue: base.blue + (third.blue - base.blue) * a
    ).clamped
  }

  public func withStop(at index: Int, x: Double, y: Double) -> ThemeLook {
    var next = self
    guard stops.indices.contains(index) else { return next }
    let stop = stops[index]
    var color = Self.padColor(x: x, y: y, lightness: Self.lightness(of: stop))
    color.alpha = stop.color.alpha
    next.stops[index] = ThemeStop(color: color, x: x, y: y)
    return next
  }

  public func withStopLightness(at index: Int, _ lightness: Double) -> ThemeLook {
    var next = self
    guard stops.indices.contains(index) else { return next }
    let stop = stops[index]
    var color = Self.padColor(x: stop.x, y: stop.y, lightness: lightness)
    color.alpha = stop.color.alpha
    next.stops[index].color = color
    return next
  }

  public func withAngle(_ degrees: Double) -> ThemeLook {
    var next = self
    let rounded = degrees.isFinite ? degrees.rounded() : Self.defaultAngle
    next.angle = (rounded.truncatingRemainder(dividingBy: 360) + 360).truncatingRemainder(dividingBy: 360)
    return next
  }

  public func withAddedStop() -> ThemeLook {
    guard stops.count < Self.maxStops else { return self }
    let last = stops.last.map { (x: $0.x, y: $0.y) } ?? (x: 0.8, y: 0.5)
    let angle = atan2(last.y - 0.5, last.x - 0.5) + 2 * .pi / 5
    let radius = max(0.3, hypot(last.x - 0.5, last.y - 0.5))
    let x = 0.5 + radius * cos(angle)
    let y = 0.5 + radius * sin(angle)
    var next = self
    next.stops.append(ThemeStop(color: Self.padColor(x: x, y: y), x: x, y: y))
    return next
  }

  public func withoutStop(at index: Int) -> ThemeLook {
    guard stops.count > 1, stops.indices.contains(index) else { return self }
    var next = self
    next.stops.remove(at: index)
    return next
  }

  public func withTexture(_ texture: ThemeTexture) -> ThemeLook {
    var next = self
    next.texture = texture
    if next.grain == 0 { next.grain = Self.startingNoise }
    return next
  }

  public static func lightness(of stop: ThemeStop) -> Double { HSL(stop.color.rgb).lightness }

  public static func padColor(x: Double, y: Double, lightness: Double = padLightness) -> ThemeColor {
    let dx = x.unit - 0.5
    let dy = y.unit - 0.5
    var hue = atan2(dy, dx) / (2 * .pi)
    if hue < 0 { hue += 1 }
    let saturation = min(1, hypot(dx, dy) / 0.5)
    let rgb = HSL(hue: hue, saturation: saturation, lightness: lightness.unit).rgb
    return ThemeColor(red: rgb.red, green: rgb.green, blue: rgb.blue)
  }

  public static func padPosition(of color: ThemeColor) -> (x: Double, y: Double) {
    let hsl = HSL(color.rgb)
    let angle = hsl.hue * 2 * .pi
    return (0.5 + 0.5 * hsl.saturation * cos(angle), 0.5 + 0.5 * hsl.saturation * sin(angle))
  }

  static func direction(_ degrees: Double) -> (dx: Double, dy: Double) {
    let radians = degrees * .pi / 180
    return (sin(radians), -cos(radians))
  }

  static func baseHalf(_ width: Double, _ height: Double, _ dx: Double, _ dy: Double) -> Double {
    hypot(width * dx, height * dy) * hypot(width, height) / (2 * max(width, height))
  }

  static func overlayHalf(_ width: Double, _ height: Double, _ dx: Double, _ dy: Double) -> Double {
    (width * abs(dx) + height * abs(dy)) / 2
  }

  static func along(
    _ degrees: Double, x: Double, y: Double, width: Double, height: Double, half: (Double, Double, Double, Double) -> Double
  ) -> Double {
    let (dx, dy) = direction(degrees)
    let span = 2 * half(width, height, dx, dy)
    guard span > 0 else { return 0.5 }
    return ((x - width / 2) * dx + (y - height / 2) * dy) / span + 0.5
  }
}

nonisolated public struct ProfileTheme: Hashable, Sendable {
  public static let longestStored = 16 * 1024

  public var look: ThemeLook
  public var mode: ThemeMode
  public var dark: ThemeLook?

  public init(look: ThemeLook, mode: ThemeMode = .auto, dark: ThemeLook? = nil) {
    self.look = look
    self.mode = mode
    self.dark = dark
  }

  public static func starting(from swatch: RGB) -> ProfileTheme {
    let base = ThemeLook.padPosition(of: ThemeColor(red: swatch.red, green: swatch.green, blue: swatch.blue))
    let angle = atan2(base.y - 0.5, base.x - 0.5)
    let radius = max(0.3, hypot(base.x - 0.5, base.y - 0.5))
    func stop(_ offset: Double) -> ThemeStop {
      let x = 0.5 + radius * cos(angle + offset)
      let y = 0.5 + radius * sin(angle + offset)
      return ThemeStop(color: ThemeLook.padColor(x: x, y: y), x: x, y: y)
    }
    return ProfileTheme(look: ThemeLook(stops: [stop(-0.45), stop(0.45)], intensity: 0.6, grain: 0, texture: .grain, translucency: 1))
  }

  public func isDark(appDark: Bool) -> Bool {
    switch mode {
    case .auto: appDark
    case .light: false
    case .dark: true
    }
  }

  public func resolved(dark wantsDark: Bool) -> ThemeLook {
    guard wantsDark, let dark else { return look }
    return dark
  }

  public func shown(appDark: Bool) -> ThemeLook { resolved(dark: isDark(appDark: appDark)) }

  public func editing(appDark: Bool) -> (look: ThemeLook, editsDark: Bool?) {
    guard dark != nil else { return (look, nil) }
    let editsDark = isDark(appDark: appDark)
    return (resolved(dark: editsDark), editsDark)
  }

  public func replacing(_ edited: ThemeLook, editsDark: Bool?) -> ProfileTheme {
    var next = self
    if editsDark == true { next.dark = edited } else { next.look = edited }
    return next
  }

  public var accent: RGB { look.accent }
}

nonisolated extension ProfileTheme {
  public init?(json: String) {
    guard json.utf8.count <= Self.longestStored, let data = json.data(using: .utf8),
      let object = try? JSONSerialization.jsonObject(with: data)
    else { return nil }
    self.init(sanitizing: object)
  }

  public init?(sanitizing value: Any?) {
    guard let object = value as? [String: Any], let look = ThemeLook(sanitizing: object) else { return nil }
    let mode = (object["mode"] as? String).flatMap(ThemeMode.init(rawValue:)) ?? .auto
    self.init(look: look, mode: mode, dark: ThemeLook(sanitizing: object["dark"]))
  }

  public var jsonObject: [String: Any] {
    var object = look.jsonObject
    object["mode"] = mode.rawValue
    if let dark { object["dark"] = dark.jsonObject }
    return object
  }

  public var json: String {
    guard let data = try? JSONSerialization.data(withJSONObject: jsonObject, options: [.sortedKeys]),
      let text = String(data: data, encoding: .utf8)
    else { return "{}" }
    return text
  }

  public static func presets(json: String) -> [SpacePreset: ProfileTheme] {
    guard json.utf8.count <= 64 * 1024, let data = json.data(using: .utf8),
      let object = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any]
    else { return [:] }
    var kept: [SpacePreset: ProfileTheme] = [:]
    for preset in SpacePreset.allCases {
      if let theme = ProfileTheme(sanitizing: object[preset.rawValue]) { kept[preset] = theme }
    }
    return kept
  }

  public static func presetsJSON(_ presets: [SpacePreset: ProfileTheme]) -> String {
    var object: [String: Any] = [:]
    for (preset, theme) in presets { object[preset.rawValue] = theme.jsonObject }
    guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]),
      let text = String(data: data, encoding: .utf8)
    else { return "{}" }
    return text
  }
}

nonisolated extension ThemeLook {
  init?(sanitizing value: Any?) {
    guard let object = value as? [String: Any], let rawStops = object["stops"] as? [Any] else { return nil }
    var kept: [ThemeStop] = []
    for raw in rawStops.prefix(16) {
      if kept.count >= Self.maxStops { break }
      guard let stop = raw as? [String: Any], let color = Self.color(stop["color"]) else { continue }
      kept.append(ThemeStop(color: color, x: Self.number(stop["x"], 0.5).unit, y: Self.number(stop["y"], 0.5).unit))
    }
    guard !kept.isEmpty else { return nil }
    let angle = Self.finite(object["angle"]).map { ($0.truncatingRemainder(dividingBy: 360) + 360).truncatingRemainder(dividingBy: 360) }
    self.init(
      stops: kept,
      intensity: Self.number(object["intensity"], 0.6).unit,
      grain: Self.number(object["grain"], 0).unit,
      texture: (object["texture"] as? String).flatMap(ThemeTexture.init(rawValue:)) ?? .grain,
      translucency: Self.number(object["translucency"], 1).unit,
      angle: angle
    )
  }

  var jsonObject: [String: Any] {
    var object: [String: Any] = [
      "stops": stops.map { stop in
        [
          "color": ["r": stop.color.red, "g": stop.color.green, "b": stop.color.blue, "a": stop.color.alpha],
          "x": stop.x,
          "y": stop.y,
        ] as [String: Any]
      },
      "intensity": intensity,
      "grain": grain,
      "texture": texture.rawValue,
      "translucency": translucency,
    ]
    if let angle { object["angle"] = angle }
    return object
  }

  private static func finite(_ value: Any?) -> Double? {
    guard let number = value as? NSNumber, CFGetTypeID(number) != CFBooleanGetTypeID() else { return nil }
    let double = number.doubleValue
    return double.isFinite ? double : nil
  }

  private static func number(_ value: Any?, _ fallback: Double) -> Double { finite(value) ?? fallback }

  private static func color(_ value: Any?) -> ThemeColor? {
    guard let object = value as? [String: Any], let red = finite(object["r"]), let green = finite(object["g"]),
      let blue = finite(object["b"]), [red, green, blue].allSatisfy({ abs($0) < 4 })
    else { return nil }
    return ThemeColor(red: red, green: green, blue: blue, alpha: number(object["a"], 1).unit)
  }
}

nonisolated enum ThemeOklab {
  static func decode(_ v: Double) -> Double {
    let magnitude = abs(v)
    let linear = magnitude <= 0.04045 ? magnitude / 12.92 : pow((magnitude + 0.055) / 1.055, 2.4)
    return v < 0 ? -linear : linear
  }

  static func encode(_ v: Double) -> Double {
    let magnitude = abs(v)
    let gamma = magnitude <= 0.0031308 ? magnitude * 12.92 : 1.055 * pow(magnitude, 1 / 2.4) - 0.055
    return v < 0 ? -gamma : gamma
  }

  static func lab(_ c: ThemeColor) -> (Double, Double, Double) {
    let r = decode(c.red), g = decode(c.green), b = decode(c.blue)
    let l = cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    let m = cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    let s = cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    return (
      0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
      1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
      0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
    )
  }

  static func rgb(_ lab: (Double, Double, Double)) -> RGB {
    let (L, A, B) = lab
    let l = pow(L + 0.3963377774 * A + 0.2158037573 * B, 3)
    let m = pow(L - 0.1055613458 * A - 0.0638541728 * B, 3)
    let s = pow(L - 0.0894841775 * A - 1.291485548 * B, 3)
    return RGB(
      red: encode(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
      green: encode(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
      blue: encode(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s)
    )
  }

  static func mix(_ a: ThemeColor, _ b: ThemeColor, _ t: Double) -> RGB {
    let from = lab(a), to = lab(b)
    return rgb((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, from.2 + (to.2 - from.2) * t))
  }
}

nonisolated extension Double {
  fileprivate var unit: Double { isFinite ? Swift.min(1, Swift.max(0, self)) : 0 }
}
