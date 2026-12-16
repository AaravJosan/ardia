#if os(iOS)
import ArdiaDesign
import ArdiaShell
import SwiftUI

struct DeckChrome: View {
  let deck: DeckModel
  let geometry: DeckGeometry
  let onIncognito: () -> Void
  let onNewTab: (Bool) -> Void
  var headerOpacity: CGFloat = 1
  var barOpacity: CGFloat = 1

  @Environment(\.colorScheme) private var scheme
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var dotsShown = false
  @State private var showingMore = false

  var body: some View {
    let side = geometry.insets.sideInset(safeSide: geometry.safeSide)
    let keyboard = geometry.keyboardBottom
    let headerTop = geometry.safeTop + 26 - HitTarget.minimum / 2
    let bottom = keyboard > 0 ? keyboard + geometry.insets.gap : geometry.insets.bottom
    VStack(spacing: 0) {
      DeckHeaderRow(deck: deck, showingMore: showingMore, onIncognito: onIncognito) {
        withAnimation(Motion.snap.animation(reduceMotion: reduceMotion)) { showingMore = true }
      }
      .frame(height: HitTarget.minimum)
      .padding(.top, headerTop)
      .opacity(headerOpacity)
      Spacer(minLength: 0)
      if deck.snapshot.spaces.count > 1, deck.side == .normal {
        DeckSpaceDots(spaces: deck.snapshot.spaces, current: deck.aimedSpaceIndex ?? deck.snapshot.currentSpaceIndex, dark: scheme == .dark)
          .opacity(dotsShown ? barOpacity : 0)
          .padding(.bottom, 40 - 24 - 6)
      }
      DeckBottomBar(deck: deck, gap: geometry.insets.gap, onIncognito: onIncognito, onNewTab: onNewTab)
        .opacity(barOpacity)
        .padding(.bottom, bottom)
    }
    .padding(.horizontal, side)
    .frame(width: geometry.width, height: geometry.height, alignment: .top)
    .overlay(alignment: .topTrailing) {
      ZStack(alignment: .topTrailing) {
        if showingMore {
          Button(action: dismissMore) { Color.clear.contentShape(.rect) }
            .buttonStyle(.ardiaGlyphOnGlass)
            .keyboardShortcut(.cancelAction)
            .accessibilityHidden(true)
          DeckMoreMenu(deck: deck, dismiss: dismissMore)
            .transition(reduceMotion ? AnyTransition.opacity : .scale(scale: 0.9, anchor: .topTrailing).combined(with: .opacity))
            .padding(.horizontal, side)
            .padding(.top, headerTop)
            .padding(.bottom, bottom)
        }
      }
    }
    .onChange(of: deck.isSpacePaging) { _, paging in
      if paging {
        withAnimation(Motion.fade) { dotsShown = true }
      } else {
        withAnimation(Motion.fade.delay(0.7)) { dotsShown = false }
      }
    }
  }

  private func dismissMore() {
    withAnimation(Motion.fade) { showingMore = false }
  }
}
#endif
