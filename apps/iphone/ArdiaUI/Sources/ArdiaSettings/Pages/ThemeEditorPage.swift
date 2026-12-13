#if os(iOS)
import ArdiaDesign
import ArdiaShell
import SwiftUI

struct ThemeEditorPage: View {
  let services: any SettingsServices
  @Environment(AppModel.self) private var model: AppModel?
  @Environment(\.colorScheme) private var scheme
  @State private var draft: ThemeLook?
  @State private var selected = 0

  private struct Edit {
    let editing: ThemeEditing
    let target: ThemeTarget?
    let base: ProfileTheme
    let editsDark: Bool?
    let look: ThemeLook
    let current: SpaceLook
  }

  private func edit(dark: Bool) -> Edit {
    let editing = ThemeEditing(storage: services, syncEnabled: services.sync.isEnabled)
    let current = model?.spaceLook ?? .defaultLook
    let target = editing.target
    let base = target.map { editing.starting($0, current: current) } ?? current.theme ?? ProfileTheme.starting(from: current.swatch)
    let edited = target == nil ? (look: base.shown(appDark: dark), editsDark: Bool?.none) : base.editing(appDark: dark)
    return Edit(editing: editing, target: target, base: base, editsDark: edited.editsDark, look: draft ?? edited.look, current: current)
  }

  var body: some View {
    let dark = scheme == .dark
    let edit = edit(dark: dark)
    let look = edit.look
    let index = min(selected, max(look.stops.count - 1, 0))
    let locked = edit.target == nil
    Form {
      Section {
        ThemeBackdrop(look: look, dark: dark)
          .frame(height: 132)
          .listRowInsets(EdgeInsets())
      } header: {
        Text("Preview")
      } footer: {
        if locked { Text("Following your Mac’s theme.") }
      }
      if locked {
        Section {
          Button(String(localized: "Stop matching to edit")) { edit.editing.matchMac(false, current: edit.current) }
        }
      }
      Group {
        Section {
          ThemeColorPad(look: look, selected: index, onSelect: { selected = $0 }, onChange: { draft = $0 }, onCommit: { commit($0, edit) })
            .frame(height: 248)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 8)
          VStack(alignment: .leading, spacing: 4) {
            Text("Brightness")
            Slider(
              value: Binding(
                get: { look.stops.indices.contains(index) ? ThemeLook.lightness(of: look.stops[index]) : 0.6 },
                set: { draft = look.withStopLightness(at: index, $0) }
              ),
              in: 0...1,
              onEditingChanged: { active in if !active, let draft { commit(draft, edit) } }
            )
            .accessibilityLabel(Text("Brightness"))
          }
          HStack {
            Text("\(look.stops.count) of \(ThemeLook.maxStops) colors").foregroundStyle(.secondary)
            Spacer()
            Button {
              commit(look.withoutStop(at: index), edit)
              selected = max(0, index - 1)
            } label: {
              Image(systemName: "minus")
            }
            .buttonStyle(.bordered)
            .buttonBorderShape(.circle)
            .disabled(look.stops.count <= 1)
            .accessibilityLabel(Text("Remove Color"))
            Button {
              commit(look.withAddedStop(), edit)
              selected = look.stops.count
            } label: {
              Image(systemName: "plus")
            }
            .buttonStyle(.bordered)
            .buttonBorderShape(.circle)
            .disabled(look.stops.count >= ThemeLook.maxStops)
            .accessibilityLabel(Text("Add Color"))
          }
          VStack(alignment: .leading, spacing: 4) {
            LabeledContent(String(localized: "Direction"), value: "\(Int(look.shownAngle.rounded()))°")
            Slider(
              value: Binding(get: { look.shownAngle }, set: { draft = look.withAngle($0) }),
              in: 0...359,
              step: 1,
              onEditingChanged: { active in if !active, let draft { commit(draft, edit) } }
            )
            .accessibilityLabel(Text("Direction"))
          }
        } header: {
          Text("Colors")
        } footer: {
          if let editsDark = edit.editsDark {
            Text(editsDark ? "Separate light and dark looks. Editing keeps the dark one." : "Separate light and dark looks. Editing keeps the light one.")
          }
        }
        Section {
          effect(String(localized: "Intensity"), \.intensity, look: look, edit: edit)
          effect(String(localized: "Pass-Through Blur"), \.translucency, look: look, edit: edit)
          effect(String(localized: "Noise"), \.grain, look: look, edit: edit)
          Picker(String(localized: "Texture"), selection: Binding(get: { look.texture }, set: { commit(look.withTexture($0), edit) })) {
            ForEach(ThemeTexture.allCases) { Text($0.title).tag($0) }
          }
        } header: {
          Text("Effects")
        }
        Section {
          Picker(String(localized: "Mode"), selection: Binding(get: { edit.base.mode }, set: { mode in
            guard let target = edit.target else { return }
            var theme = edit.base
            theme.mode = mode
            edit.editing.save(theme, to: target)
          })) {
            ForEach(ThemeMode.allCases) { Text($0.title).tag($0) }
          }
        } header: {
          Text("Appearance")
        }
      }
      .disabled(locked)
      .opacity(locked ? 0.5 : 1)
    }
    .sensoryFeedback(.selection, trigger: index)
    .settingsChrome(SettingsPage.theme.title)
  }

  private func effect(_ title: String, _ field: WritableKeyPath<ThemeLook, Double>, look: ThemeLook, edit: Edit) -> some View {
    VStack(alignment: .leading, spacing: 4) {
      LabeledContent(title, value: "\(Int((look[keyPath: field] * 100).rounded()))%")
      Slider(
        value: Binding(get: { look[keyPath: field] }, set: { value in
          var next = look
          next[keyPath: field] = min(1, max(0, value))
          draft = next
        }),
        in: 0...1,
        onEditingChanged: { active in if !active, let draft { commit(draft, edit) } }
      )
      .accessibilityLabel(Text(title))
    }
  }

  private func commit(_ look: ThemeLook, _ edit: Edit) {
    draft = nil
    guard let target = edit.target else { return }
    edit.editing.save(edit.base.replacing(look, editsDark: edit.editsDark), to: target)
  }
}

struct ThemeColorPad: View {
  let look: ThemeLook
  let selected: Int
  let onSelect: (Int) -> Void
  let onChange: (ThemeLook) -> Void
  let onCommit: (ThemeLook) -> Void
  @State private var dragging: Int?

  var body: some View {
    GeometryReader { proxy in
      let side = min(proxy.size.width, proxy.size.height)
      ZStack {
        Circle().fill(AngularGradient(colors: ThemeFill.rainbowColors, center: .center))
        Circle().fill(RadialGradient(colors: [Color(white: 0.6), Color(white: 0.6).opacity(0)], center: .center, startRadius: 0, endRadius: side / 2))
        ForEach(Array(look.stops.enumerated()), id: \.offset) { index, stop in
          let isSelected = index == selected
          Circle()
            .fill(RGBA(stop.color.rgb).color)
            .frame(width: isSelected ? 32 : 24, height: isSelected ? 32 : 24)
            .overlay { Circle().strokeBorder(.white, lineWidth: isSelected ? 3 : 2) }
            .shadow(color: .black.opacity(0.25), radius: 3, y: 1)
            .position(x: stop.x * side, y: stop.y * side)
            .accessibilityElement()
            .accessibilityLabel(Text("Color \(index + 1)"))
            .accessibilityAddTraits(isSelected ? [.isSelected, .isButton] : .isButton)
            .accessibilityAction { onSelect(index) }
        }
      }
      .frame(width: side, height: side)
      .contentShape(Circle())
      .gesture(
        DragGesture(minimumDistance: 0)
          .onChanged { value in
            let index = dragging ?? nearest(to: value.startLocation, side: side) ?? selected
            if dragging == nil {
              dragging = index
              onSelect(index)
            }
            let point = Self.padPoint(value.location, side: side)
            onChange(look.withStop(at: index, x: point.x, y: point.y))
          }
          .onEnded { value in
            let index = dragging ?? selected
            dragging = nil
            let point = Self.padPoint(value.location, side: side)
            onCommit(look.withStop(at: index, x: point.x, y: point.y))
          }
      )
      .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
    .accessibilityElement(children: .contain)
    .accessibilityLabel(Text("Color Pad"))
  }

  private func nearest(to location: CGPoint, side: CGFloat) -> Int? {
    let reach = 28.0
    return look.stops.enumerated()
      .map { (index: $0.offset, distance: hypot($0.element.x * side - location.x, $0.element.y * side - location.y)) }
      .filter { $0.distance <= reach }
      .min { $0.distance < $1.distance }?
      .index
  }

  static func padPoint(_ location: CGPoint, side: CGFloat) -> (x: Double, y: Double) {
    guard side > 0 else { return (0.5, 0.5) }
    let x = min(1, max(0, location.x / side))
    let y = min(1, max(0, location.y / side))
    let dx = x - 0.5
    let dy = y - 0.5
    let radius = hypot(dx, dy)
    guard radius > 0.5 else { return (x, y) }
    return (0.5 + dx / radius * 0.5, 0.5 + dy / radius * 0.5)
  }
}
#endif
