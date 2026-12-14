#if canImport(UIKit)
import ArdiaDesign
import ArdiaShell
import ArdiaWeb
import SwiftUI

public struct MiniPlayerLayer: View {
  @Environment(AppModel.self) private var model
  @Environment(\.colorScheme) private var appScheme
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.dynamicTypeSize) private var dynamicTypeSize
  @Environment(\.mediaPreferences) private var mediaPreferences

  private let session: WebSession
  private let dock = MiniPlayerDock.shared
  @State private var shownState: MiniPlayerState = .hidden

  public init(session: WebSession = .shared) {
    self.session = session
  }

  public var body: some View {
    GeometryReader { proxy in
      let surface = model.shell.surface
      let geometry = BarGeometry(
        screen: CGSize(
          width: proxy.size.width + proxy.safeAreaInsets.leading + proxy.safeAreaInsets.trailing,
          height: proxy.size.height + proxy.safeAreaInsets.top + proxy.safeAreaInsets.bottom
        ),
        safeLeading: proxy.safeAreaInsets.leading,
        safeTrailing: proxy.safeAreaInsets.trailing,
        safeBottom: proxy.safeAreaInsets.bottom,
        fontScale: surface == .browsing ? Typography.fontScale(for: dynamicTypeSize) : 1
      )
      let state = self.state
      ZStack {
        if let playing = playingTab, let media = playing.state.media, state != .hidden {
          let scheme = playing.isPrivate ? .dark : barScheme(surface: surface)
          let goTo = { if playing.id != model.selectedTab?.id { model.selectTab(id: playing.id) } else { playing.expandBar() } }
          MiniPlayer(tab: playing, media: media, geometry: geometry, fold: state == .beside ? 1 : 0, goToTab: goTo)
            .environment(\.colorScheme, scheme)
            .transition(reduceMotion ? .opacity : .opacity.combined(with: .offset(y: MiniPlayerMotion.travel)))
          if state == .beside, let bar = dock.bar {
            let beside = geometry.beside(pillWidth: bar.pillWidth)
            MiniPlayerBeside(tab: playing, media: media)
              .environment(\.colorScheme, scheme)
              .position(x: beside.midX, y: beside.midY)
              .transition(.opacity)
          }
        }
      }
      .animation(animation(from: shownState, to: state), value: state)
      .frame(width: geometry.screen.width, height: geometry.screen.height)
      .ignoresSafeArea()
    }
    .ignoresSafeArea(.keyboard)
    .onChange(of: state, initial: true) { _, state in
      shownState = state
      let lifts = MiniPlayerRules.liftsToasts(state)
      if model.isMiniPlayerShowing != lifts { model.isMiniPlayerShowing = lifts }
    }
  }

  private var playingTab: WebTab? {
    session.miniPlayerTab(model: model, enabled: mediaPreferences.miniPlayer)
  }

  private var state: MiniPlayerState {
    guard playingTab != nil else { return .hidden }
    return MiniPlayerRules.state(surface: model.shell.surface, bar: dock.bar?.presentation)
  }

  private func barScheme(surface: Surface) -> ColorScheme {
    guard surface == .browsing, let bar = dock.bar else { return appScheme }
    return bar.scheme
  }

  private func animation(from old: MiniPlayerState, to new: MiniPlayerState) -> Animation? {
    switch MiniPlayerMotion.change(from: old, to: new) {
    case .enter: MiniPlayerMotion.enter.animation
    case .exit: MiniPlayerMotion.exit.animation
    case .fold: Motion.layout.animation(reduceMotion: reduceMotion)
    case .stay: nil
    }
  }
}

extension WebSession {
  func miniPlayerTab(model: AppModel, enabled: Bool) -> WebTab? {
    guard enabled else { return nil }
    let viewingPrivate = MiniPlayerRules.viewingPrivate(surface: model.shell.surface, selectedIsPrivate: model.selectedTab?.isPrivate, incognito: model.isIncognito)
    guard let playing = mediaTab(isPrivate: viewingPrivate), playing.state.media != nil else { return nil }
    let shows = MiniPlayerRules.shows(
      mediaTabID: playing.id,
      mediaIsPrivate: playing.isPrivate,
      selectedID: model.selectedTab?.id,
      viewingPrivate: viewingPrivate,
      covered: model.shell.search != nil || model.shell.sheet != nil || model.shell.cover != nil || model.shell.isOnboarding
    )
    return shows ? playing : nil
  }
}
#endif
