import ArdiaDesign
import ArdiaShell
import SwiftUI

public struct StartRoot: View {
  @Environment(AppModel.self) private var model
  @Environment(\.colorScheme) private var scheme
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.haptics) private var haptics
  @Environment(\.startShelf) private var shelfSource
  @Environment(\.startPreferences) private var injectedPreferences
  @Environment(\.spaceDirectory) private var spaceDirectory
  @Environment(\.glassClarity) private var clarity
  @State private var dropTargeted = false
  @State private var shelf = StartShelfModel()
  @State private var localPreferences = StartPreferencesStore()
  @State private var autoOpenedNewTab = false

  private var syncEnabled: Bool { model.isSyncEnabled() }
  private let reopenClosedTab: (() -> Void)?

  public init(reopenClosedTab: (() -> Void)? = nil) {
    self.reopenClosedTab = reopenClosedTab
  }

  private var searching: Bool { model.shell.search != nil && !model.isSearchClosing }
  private var incognito: Bool { model.isIncognito }
  private var preferences: StartPreferencesStore { injectedPreferences ?? localPreferences }
  private var wantedSections: [StartSection] { preferences.preferences.visibleSections(incognito: incognito, searching: false) }
  private var shelfKey: StartShelfKey { StartShelfKey(sections: wantedSections, revision: model.tabs.revision, sheetOpen: model.shell.sheet != nil) }
  private var contentFade: Animation { reduceMotion ? Motion.fade : Motion.contentHide.animation }

  public var body: some View {
    GeometryReader { proxy in
      let screen = CGSize(
        width: proxy.size.width + proxy.safeAreaInsets.leading + proxy.safeAreaInsets.trailing,
        height: proxy.size.height + proxy.safeAreaInsets.top + proxy.safeAreaInsets.bottom
      )
      let insets = BarInsets(screen: screen, safeBottom: proxy.safeAreaInsets.bottom)
      let sides = insets.sideInsets(safeLeading: proxy.safeAreaInsets.leading, safeTrailing: proxy.safeAreaInsets.trailing)
      let shelves = shelf.shown(wantedSections)
      ZStack(alignment: .bottom) {
        backdrop
        Group {
          if shelves.isEmpty {
            mark
              .frame(maxWidth: .infinity, maxHeight: .infinity)
              .padding(.bottom, insets.barTopFromBottom)
          } else {
            ScrollView(.vertical) {
              VStack(spacing: Spacing.section) {
                mark
                  .frame(maxWidth: .infinity)
                  .frame(height: StartShelfLayout.markHeight(available: screen.height - insets.barTopFromBottom - proxy.safeAreaInsets.top))
                StartShelves(
                  sections: shelves,
                  items: shelf.items,
                  sideInset: max(sides.leading - proxy.safeAreaInsets.leading, Spacing.page),
                  open: openShelfItem,
                  seeAll: { model.send(.present(.library($0.librarySection))) }
                )
              }
              .padding(.top, proxy.safeAreaInsets.top)
              .padding(.bottom, insets.barTopFromBottom + Spacing.large)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize)
            .transition(.opacity)
          }
        }
        .padding(.leading, proxy.safeAreaInsets.leading)
        .padding(.trailing, proxy.safeAreaInsets.trailing)
        .animation(contentFade, value: shelves)
        .opacity(searching ? 0 : 1)
        .scaleEffect(searching && !reduceMotion ? 0.96 : 1)
        .animation(contentFade, value: searching)
        .allowsHitTesting(!searching)
        .accessibilityHidden(searching)
        if !searching, let topBar = startHeader(sides: sides, safeTop: proxy.safeAreaInsets.top) {
          topBar
            .transition(.opacity)
        }
        VStack(spacing: Spacing.small) {
          if !searching, availableSpaces.count > 1 {
            startSpaceDots
              .transition(.opacity)
          }
          StartBar(
            leading: StartLeading.choose(hasTabs: hasTabs, syncEnabled: syncEnabled),
            plusWidth: StartPlusWidth.width(span: screen.width - sides.leading - sides.trailing, control: BarInsets.control, gap: insets.gap),
            gap: insets.gap,
            incognito: incognito,
            canReopen: reopenClosedTab != nil,
            searching: searching,
            hidesPlusGlass: model.shell.search?.anchor == .startPlus,
            actions: StartBarActions(
              leading: openLeading,
              plus: { openSearch(anchor: .startPlus) },
              menu: perform,
              settings: { model.present(.settings(page: nil), from: .settings) }
            )
          )
        }
        .padding(.leading, sides.leading)
        .padding(.trailing, sides.trailing)
        .padding(.bottom, insets.bottom)
      }
      .animation(contentFade, value: incognito)
      .ignoresSafeArea()
      .dropDestination(for: URL.self, isEnabled: !searching) { urls, _ in openDropped(urls) }
      .modifier(StartDropTargeting(isTargeted: $dropTargeted))
      .accessibilityDropPoint(.center, description: "Open Link", isEnabled: !searching)
      .onAppear {
        model.toastAnchor = .barTop(fromBottom: insets.barTopFromBottom)
        maybeAutoOpenNewTab()
      }
      .onChange(of: hasTabs) { _, nowHasTabs in
        if nowHasTabs {
          autoOpenedNewTab = false
        } else {
          maybeAutoOpenNewTab()
        }
      }
    }
    .ignoresSafeArea(.keyboard)
    .background {
      Button("New Tab") { openSearch(anchor: .startPlus) }
        .keyboardShortcut("l", modifiers: .command)
        .hidden()
        .accessibilityHidden(true)
    }
    .task(id: shelfKey) {
      guard !shelfKey.sheetOpen else { return }
      await shelf.load(from: shelfSource, sections: shelfKey.sections)
    }
  }

  private var availableSpaces: [SpaceEntry] {
    guard syncEnabled, !incognito, let spaces = spaceDirectory?.spaces, spaces.count > 1 else { return [] }
    return spaces
  }

  private var spaceBinding: Binding<String> {
    Binding(
      get: { spaceDirectory?.currentSpace?.id ?? availableSpaces.first?.id ?? "" },
      set: { id in
        guard id != spaceDirectory?.currentSpace?.id else { return }
        haptics?.play(.selection)
        spaceDirectory?.selectSpace(id: id)
      }
    )
  }

  @ViewBuilder
  private var backdrop: some View {
    let spaces = availableSpaces
    if spaces.count > 1 {
      #if os(iOS)
      TabView(selection: spaceBinding) {
        ForEach(spaces) { space in
          let activeLook = model.chosenLook ?? (space.id == spaceDirectory?.currentSpace?.id ? model.spaceLook : space.look)
          SpaceGradient(look: preferences.preferences.backdrop.look(space: activeLook), incognito: false, dark: scheme == .dark)
            .ignoresSafeArea()
            .tag(space.id)
        }
      }
      .tabViewStyle(.page(indexDisplayMode: .never))
      .ignoresSafeArea()
      .allowsHitTesting(!searching)
      .accessibilityHidden(searching)
      #else
      SpaceGradient(look: preferences.preferences.backdrop.look(space: model.spaceLook), incognito: incognito, dark: scheme == .dark)
      #endif
    } else {
      SpaceGradient(look: preferences.preferences.backdrop.look(space: model.spaceLook), incognito: incognito, dark: scheme == .dark)
    }
  }

  private func startHeader(sides: (leading: CGFloat, trailing: CGFloat), safeTop: CGFloat) -> AnyView? {
    let spaces = availableSpaces
    guard spaces.count > 1, let current = spaceDirectory?.currentSpace ?? spaces.first else { return nil }
    return AnyView(
      GlassEffectContainer(spacing: GlassTokens.deckHeaderSpacing) {
        HStack(spacing: GlassTokens.deckHeaderSpacing) {
          Menu {
            Picker(String(localized: "Space"), selection: spaceBinding) {
              ForEach(spaces) { space in
                Label(space.name, systemImage: space.symbol ?? "square.stack").tag(space.id)
              }
            }
          } label: {
            HStack(spacing: Spacing.tight) {
              if let emoji = current.emoji {
                Text(emoji)
              } else if let symbol = current.symbol {
                Image(systemName: symbol)
                  .textRole(.supporting)
                  .foregroundStyle(SemanticColor.icon.scheme.style)
              }
              Text(current.name)
                .textRole(.body)
                .foregroundStyle(SemanticColor.text.scheme.style)
              Image(systemName: "chevron.down")
                .textRole(.tiny)
                .fontWeight(.semibold)
                .foregroundStyle(SemanticColor.supporting.scheme.style)
            }
            .padding(.horizontal, Spacing.page)
            .frame(height: HitTarget.minimum)
            .contentShape(.capsule)
            .clarityGlass(clarity.glass.interactive(), clarity: clarity, in: .capsule)
          }
          .menuOrder(.fixed)
          .accessibilityLabel(String(localized: "Space, \(current.name)"))
          Spacer(minLength: Spacing.tight)
          Button {
            haptics?.play(.selection)
            model.isIncognito.toggle()
          } label: {
            IncognitoEyes(isOpen: !incognito, size: 20)
              .foregroundStyle(SemanticColor.text.scheme.style)
              .frame(width: HitTarget.minimum, height: HitTarget.minimum)
              .contentShape(.circle)
          }
          .buttonStyle(.ardiaGlyphOnGlass)
          .clarityGlass(GlassTokens.glass(clarity: clarity, interactive: true, tint: nil, incognito: incognito), clarity: clarity, in: .circle)
          .incognitoGlassScheme(incognito)
          .accessibilityLabel(String(localized: "Incognito"))
        }
      }
      .padding(.leading, sides.leading)
      .padding(.trailing, sides.trailing)
      .padding(.top, safeTop + Spacing.small)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    )
  }

  private var startSpaceDots: some View {
    let spaces = availableSpaces
    let currentID = spaceDirectory?.currentSpace?.id ?? spaces.first?.id
    return HStack(spacing: Spacing.tight) {
      ForEach(spaces) { space in
        let active = space.id == currentID
        let ink = RGBA(SpaceInk.accent(for: model.chosenLook ?? space.look, dark: scheme == .dark).glyph).color
        Circle()
          .fill(ink)
          .frame(width: active ? 8 : 7, height: active ? 8 : 7)
          .opacity(active ? 1 : 0.35)
      }
    }
    .frame(height: 12)
    .accessibilityHidden(true)
  }

  private func maybeAutoOpenNewTab() {
    guard !autoOpenedNewTab,
      !hasTabs,
      model.shell.surface == .start,
      model.shell.search == nil,
      !model.shell.isPresenting,
      !model.shell.isOnboarding
    else { return }
    autoOpenedNewTab = true
    openSearch(anchor: .startPlus)
  }

  private var mark: some View {
    StartAppIcon(look: model.spaceLook, dark: scheme == .dark, incognito: incognito) { openSearch(anchor: nil) }
      .scaleEffect(dropTargeted && !reduceMotion ? StartDrop.targetScale : 1)
      .animation(Motion.snap.animation(reduceMotion: reduceMotion), value: dropTargeted)
  }

  private func openShelfItem(_ section: StartSection, _ item: StartShelfItem) {
    guard let url = try? model.core.validateExternalUrl(item.url, source: .typed), url.kind == .web else { return }
    if section == .readingList, let shelfSource {
      Task { await shelfSource.markRead(url: item.url) }
    }
    model.openPage(url, isPrivate: incognito)
  }

  private var hasTabs: Bool {
    !model.tabs.tabs.isEmpty
  }

  private func openLeading() {
    switch StartLeading.choose(hasTabs: hasTabs, syncEnabled: syncEnabled) {
    case .tabs: model.send(.openDeck)
    case .spaces: model.present(.spaces, from: .spaces)
    case .archive: model.present(.archive, from: .spaces)
    }
  }

  private func openDropped(_ urls: [URL]) {
    dropTargeted = false
    guard let link = DroppedLink.first(urls),
      let url = try? model.core.validateExternalUrl(link.absoluteString, source: .pasted), url.kind == .web
    else { return }
    haptics?.play(.commit)
    model.openPage(url, isPrivate: incognito)
  }

  private func openSearch(anchor: SearchAnchorID?) {
    guard !searching else { return }
    model.send(.openSearch(SearchSession(anchor: anchor, incognito: incognito)))
  }

  private func perform(_ item: StartPlusMenuItem) {
    switch item {
    case .newTab:
      model.isIncognito = false
      openSearch(anchor: .startPlus)
    case .newIncognitoTab:
      model.isIncognito = true
      openSearch(anchor: .startPlus)
    case .reopenClosedTab:
      reopenClosedTab?()
    }
  }
}
